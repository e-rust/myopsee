//! Exportar um trecho da gravação e capturar o quadro da tela.
//!
//! O trecho vem pelo mesmo `/api/media` do player, bloco a bloco, e vira um MP4 sem
//! recodificar (`vms_core::mp4`). O som de cada bloco é posto no relógio do vídeo do
//! mesmo bloco, como o player toca (na ordem em que chegou): a âncora própria do áudio de
//! algumas câmeras vem segundos fora.

use std::sync::atomic::{AtomicBool, Ordering};

use vms_core::media::{AudioTrackInfo, VideoTrackInfo};
use vms_core::mp4::{write_mp4, Mp4Sample};
use vms_core::vms::reader::VmsReader;

/// O trecho mais longo que se exporta (vai inteiro na memória antes de gravar).
pub const MAX_TRECHO_MS: i64 = 30 * 60_000;

struct Amostra {
    video: bool,
    chave: bool,
    ms: i64,
    dados: Vec<u8>,
}

/// O MP4 de `de_ms` a `ate_ms`. `progresso` recebe de 0 a 1; `parar` desiste no meio.
pub fn trecho_mp4(camera: &str, escopo: &str, de_ms: i64, ate_ms: i64, parar: &AtomicBool, progresso: &dyn Fn(f32)) -> Result<Vec<u8>, String> {
    if ate_ms <= de_ms {
        return Err("o fim precisa ser depois do início".into());
    }
    if ate_ms - de_ms > MAX_TRECHO_MS {
        return Err(format!("o trecho passa de {} minutos", MAX_TRECHO_MS / 60_000));
    }
    let mut cab: Option<(VideoTrackInfo, Option<AudioTrackInfo>)> = None;
    let mut amostras: Vec<Amostra> = Vec::new();
    let mut cursor = String::new();
    let mut ultimo_fim = i64::MIN;
    let mut parado = 0;
    loop {
        if parar.load(Ordering::SeqCst) {
            return Err("cancelado".into());
        }
        let uri = if cursor.is_empty() {
            format!("/api/media?camera={}&fromMs={de_ms}", crate::nucleo::enc(camera))
        } else {
            format!("/api/media?camera={}&cursor={}", crate::nucleo::enc(camera), crate::nucleo::enc(&cursor))
        };
        let r = crate::nucleo::chamar("GET", &crate::nucleo::api(&uri, escopo), Vec::new());
        if !(200..300).contains(&r.status) {
            if amostras.is_empty() {
                return Err(format!("o servidor não mandou o vídeo ({}: {})", r.status, r.body_text().trim()));
            }
            break;
        }
        if r.body.is_empty() {
            break;
        }
        let prox = r.header("X-Vms-Cursor").map(str::to_owned);
        let Some((h, novas)) = ler(r.body) else { return Err("um pedaço da gravação veio ilegível".into()) };
        if cab.is_none() {
            let a = h.audio_present.then(|| h.audio.clone());
            cab = Some((h.video.clone(), a));
        }
        let fim = novas.iter().map(|a| a.ms).max().unwrap_or(ultimo_fim);
        amostras.extend(novas.into_iter().filter(|a| a.ms <= ate_ms));
        progresso((((fim - de_ms) as f64 / (ate_ms - de_ms) as f64).clamp(0.0, 1.0) * 0.9) as f32);
        if fim > ate_ms {
            break;
        }
        // O fim do que está gravado: o mesmo pedaço de novo, ou nenhum cursor.
        if fim <= ultimo_fim {
            parado += 1;
            if parado >= 3 {
                break;
            }
        } else {
            parado = 0;
        }
        ultimo_fim = fim;
        match prox {
            Some(c) if !c.is_empty() => cursor = c,
            _ => break,
        }
    }
    let Some((vinfo, ainfo)) = cab else { return Err("não há gravação neste trecho".into()) };
    // Do keyframe que abre o trecho (o de antes do início, se o início cai no meio) em diante.
    let chave = amostras.iter().filter(|a| a.video && a.chave && a.ms <= de_ms).map(|a| a.ms).max();
    let desde = chave.or_else(|| amostras.iter().find(|a| a.video && a.chave).map(|a| a.ms)).ok_or("não há vídeo neste trecho")?;
    let video: Vec<Mp4Sample> = amostras.iter().filter(|a| a.video && a.ms >= desde).map(|a| Mp4Sample { ms: a.ms, keyframe: a.chave, data: &a.dados }).collect();
    let audio: Vec<Mp4Sample> = amostras.iter().filter(|a| !a.video && a.ms >= desde).map(|a| Mp4Sample { ms: a.ms, keyframe: false, data: &a.dados }).collect();
    let mp4 = write_mp4(&vinfo, &video, ainfo.as_ref(), &audio)?;
    progresso(1.0);
    Ok(mp4)
}

/// Os samples de um fragmento com o instante de parede. O áudio vai no relógio do vídeo
/// do bloco (veja o começo do arquivo).
fn ler(bytes: Vec<u8>) -> Option<(vms_core::vms::format::Header, Vec<Amostra>)> {
    let mut r = VmsReader::from_bytes(bytes);
    if !r.read_header() {
        return None;
    }
    let h = r.header().clone();
    let escalas = [if h.video.timescale > 0 { h.video.timescale } else { 1000 } as f64, {
        let a = &h.audio;
        (if a.timescale > 0 { a.timescale } else if a.sample_rate > 0 { a.sample_rate } else { 1000 }) as f64
    }];
    let mut fora = Vec::new();
    while let Some(b) = r.read_next_block() {
        let ancora = if b.video_anchor_ms != 0 { b.video_anchor_ms } else if b.audio_anchor_ms != 0 { b.audio_anchor_ms } else { b.start_unix_ms };
        let mut primeiro: [Option<i64>; 2] = [None, None];
        for s in &b.samples {
            let t = s.track_id as usize;
            if t > 1 {
                continue;
            }
            let p0 = *primeiro[t].get_or_insert(s.pts);
            let ms = ancora + (((s.pts - p0) as f64) * 1000.0 / escalas[t]).round() as i64;
            let Some(d) = b.sample_data(s) else { continue };
            fora.push(Amostra { video: t == 0, chave: s.is_video_keyframe(), ms, dados: d.to_vec() });
        }
    }
    Some((h, fora))
}

/// O quadro da tela em PNG (sem o alfa).
pub fn png(imagem: &aylis::prelude::Image) -> Result<Vec<u8>, String> {
    let (w, h, rgba) = imagem.source().to_rgba8().ok_or("o quadro não está em pixels")?;
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(&rgb).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Um nome de arquivo para a câmera e o instante: `frente_2026-12-11_14-03-05`.
pub fn nome_arquivo(camera: &str, ms: i64) -> String {
    let d = vms_core::clock::local_from_utc_ms(ms);
    let cam: String = camera.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    format!("{cam}_{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", d.year, d.month, d.day, d.hour, d.minute, d.second)
}

/// "hh:mm", "hh:mm:ss" ou "h" no dia que começa em `meia_noite`.
pub fn hora_no_dia(texto: &str, meia_noite: i64) -> Option<i64> {
    let partes: Vec<&str> = texto.trim().split(':').collect();
    if partes.is_empty() || partes.len() > 3 {
        return None;
    }
    let mut v = [0i64; 3];
    for (i, p) in partes.iter().enumerate() {
        v[i] = p.trim().parse().ok()?;
    }
    if !(0..=24).contains(&v[0]) || !(0..60).contains(&v[1]) || !(0..60).contains(&v[2]) {
        return None;
    }
    Some(meia_noite + v[0] * 3_600_000 + v[1] * 60_000 + v[2] * 1000)
}
