//! A webcam do computador do servidor como câmera: `webcam://<nome>`.
//!
//! O Media Foundation do Windows captura (e converte YUY2/MJPEG para NV12) e o
//! codificador H.264 do próprio Windows comprime; daí em diante é igual a uma
//! câmera de rede: gravação, ao vivo, miniaturas e análise. Webcam antiga que
//! o Media Foundation não abre (driver sem o servidor de quadros do Windows)
//! vai pelo DirectShow, como nos navegadores.
//!
//! O som vem de um microfone à parte (para o Windows, o da webcam é outro
//! aparelho) e vai em G.711 A-law a 8 kHz, o que o app toca. Os dois usam o
//! mesmo relógio: o instante em que a sessão começou.
//!
//! Endereço: `webcam://Nome da webcam?w=1280&h=720&fps=15&kbps=1500&mic=...`.
//! O nome é o que `/api/webcams` lista (ou o número dela na lista,
//! `webcam://0`); vazio é a primeira. Os parâmetros são opcionais: a resolução
//! vira a mais próxima que a webcam oferece, o `kbps` sai da resolução e dos
//! quadros por segundo, e `mic` escolhe o microfone (nome, pedaço ou número;
//! `-` = sem som). Sem `mic`, o que tem o nome da webcam, senão o primeiro.
//! `api=ds` vai direto pelo DirectShow.

use std::sync::Arc;

use vms_core::camera::CameraConfig;
use vms_core::clock::Clock;
use vms_core::error::{Error, Result};
use vms_core::log::SharedLogger;
use vms_core::session::{SessionRun, SourceKnown};
use vms_core::sink::SharedSink;
use vms_core::stop::StopToken;
use vms_core::supervisor::{DefaultFactory, SessionFactory};

pub const ESQUEMA: &str = "webcam://";

pub fn is_webcam(url: &str) -> bool {
    url.trim().get(..ESQUEMA.len()).is_some_and(|s| s.eq_ignore_ascii_case(ESQUEMA))
}

/// O que o endereço pede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedido {
    /// Nome (ou parte dele, ou o número na lista); vazio = a primeira.
    pub dispositivo: String,
    pub largura: u32,
    pub altura: u32,
    pub fps: u32,
    pub kbps: u32,
    /// None = automático; Some("-") = sem som.
    pub mic: Option<String>,
    /// Direto pelo DirectShow, sem tentar o Media Foundation.
    pub directshow: bool,
}

impl Pedido {
    pub fn da_url(url: &str) -> Pedido {
        let resto = url.trim().get(ESQUEMA.len()..).unwrap_or("");
        let (nome, query) = resto.split_once('?').unwrap_or((resto, ""));
        let mut p = Pedido { dispositivo: decodificar(nome.trim_matches('/')).trim().to_owned(), largura: 1280, altura: 720, fps: 15, kbps: 0, mic: None, directshow: false };
        for par in query.split('&') {
            let (k, v) = par.split_once('=').unwrap_or((par, ""));
            let n = v.trim().parse::<u32>().unwrap_or(0);
            match k.trim().to_ascii_lowercase().as_str() {
                "w" | "largura" if n > 0 => p.largura = n.clamp(160, 3840),
                "h" | "altura" if n > 0 => p.altura = n.clamp(120, 2160),
                "fps" if n > 0 => p.fps = n.clamp(1, 60),
                "kbps" if n > 0 => p.kbps = n.clamp(100, 20_000),
                "mic" | "microfone" => p.mic = Some(decodificar(v).trim().to_owned()),
                "api" => p.directshow = matches!(v.trim().to_ascii_lowercase().as_str(), "ds" | "directshow" | "dshow"),
                _ => {}
            }
        }
        p
    }

    /// O pedido, ou o que sai da resolução: 1280x720 a 15 quadros = 1500 kbps.
    pub fn kbps_para(&self, w: u32, h: u32, fps: u32) -> u32 {
        if self.kbps > 0 {
            return self.kbps;
        }
        ((w as u64 * h as u64 * fps as u64 / 9216) as u32).clamp(300, 8000)
    }
}

/// `%20` e `+` viram espaço: o nome da webcam costuma ter espaços.
fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Qual da lista o pedido escolhe: o número, o nome inteiro, um pedaço dele.
pub fn escolher(nomes: &[String], pedido: &str) -> Option<usize> {
    if nomes.is_empty() {
        return None;
    }
    let p = pedido.trim();
    if p.is_empty() {
        return Some(0);
    }
    if let Ok(i) = p.parse::<usize>() {
        return (i < nomes.len()).then_some(i);
    }
    let pl = p.to_lowercase();
    nomes.iter().position(|n| n.trim().to_lowercase() == pl).or_else(|| nomes.iter().position(|n| n.to_lowercase().contains(&pl)))
}

/// O microfone: o pedido; sem pedido, o que tem o nome da webcam (ou ela o
/// dele), senão o primeiro. `-` ou nenhum microfone: sem som.
pub fn escolher_mic(mics: &[String], pedido: Option<&str>, webcam: &str) -> Option<usize> {
    match pedido.map(str::trim) {
        Some("-") => None,
        Some(p) if !p.is_empty() => escolher(mics, p),
        _ => {
            let w = webcam.to_lowercase();
            mics.iter().position(|m| {
                let m = m.to_lowercase();
                !w.is_empty() && (m.contains(&w) || w.contains(m.trim()))
            })
            .or_else(|| (!mics.is_empty()).then_some(0))
        }
    }
}

/// PCM 16 bits intercalado → mono a 8 kHz: média dos canais e de cada janela
/// de entrada que cabe numa amostra de saída (o filtro que evita o chiado).
pub struct Reamostrador {
    taxa: u32,
    canais: usize,
    /// Posição na entrada da próxima amostra de saída, em amostras de entrada.
    pos: f64,
    soma: f64,
    n: u32,
    lidas: u64,
}

impl Reamostrador {
    pub fn new(taxa: u32, canais: u16) -> Self {
        Self { taxa: taxa.max(1), canais: canais.max(1) as usize, pos: 0.0, soma: 0.0, n: 0, lidas: 0 }
    }

    pub fn alimentar(&mut self, pcm: &[u8], saida: &mut Vec<i16>) {
        let passo = self.taxa as f64 / 8000.0;
        for quadro in pcm.chunks_exact(2 * self.canais) {
            let mut m = 0i32;
            for c in quadro.chunks_exact(2) {
                m += i16::from_le_bytes([c[0], c[1]]) as i32;
            }
            self.soma += m as f64 / self.canais as f64;
            self.n += 1;
            self.lidas += 1;
            if self.lidas as f64 >= self.pos + passo {
                saida.push((self.soma / self.n as f64).round().clamp(-32768.0, 32767.0) as i16);
                self.soma = 0.0;
                self.n = 0;
                self.pos += passo;
            }
        }
    }
}

/// Como vêm os quadros do DirectShow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bruto {
    Nv12,
    Yuy2,
    I420,
    /// BGR de 24 bits; o DIB comum guarda a imagem de baixo para cima.
    Bgr24 { de_baixo: bool },
}

/// Um quadro `sw`x`sh` para NV12 com largura e altura pares (as do H.264).
/// Falso se os dados não têm o tamanho do formato.
pub fn para_nv12(f: Bruto, d: &[u8], sw: usize, sh: usize, saida: &mut Vec<u8>) -> bool {
    let (w, h) = (sw & !1, sh & !1);
    if w == 0 || h == 0 {
        return false;
    }
    saida.clear();
    saida.resize(w * h * 3 / 2, 0);
    let (y, uv) = saida.split_at_mut(w * h);
    match f {
        Bruto::Nv12 => {
            // Linhas de `s` bytes: a do Y e a do UV são da mesma largura.
            let s = d.len() * 2 / (sh * 3).max(1);
            if s < sw || d.len() < s * sh + s * (sh / 2) {
                return false;
            }
            for r in 0..h {
                y[r * w..r * w + w].copy_from_slice(&d[r * s..r * s + w]);
            }
            let base = s * sh;
            for r in 0..h / 2 {
                uv[r * w..r * w + w].copy_from_slice(&d[base + r * s..base + r * s + w]);
            }
        }
        Bruto::I420 => {
            let (cw, ch) = (sw.div_ceil(2), sh.div_ceil(2));
            if d.len() < sw * sh + 2 * cw * ch {
                return false;
            }
            for r in 0..h {
                y[r * w..r * w + w].copy_from_slice(&d[r * sw..r * sw + w]);
            }
            let (pu, pv) = (sw * sh, sw * sh + cw * ch);
            for r in 0..h / 2 {
                for k in 0..w / 2 {
                    uv[r * w + 2 * k] = d[pu + r * cw + k];
                    uv[r * w + 2 * k + 1] = d[pv + r * cw + k];
                }
            }
        }
        Bruto::Yuy2 => {
            let s = d.len() / sh;
            if s < sw * 2 {
                return false;
            }
            for r in 0..h {
                let l = &d[r * s..];
                for x in 0..w {
                    y[r * w + x] = l[2 * x];
                }
            }
            // Y0 U Y1 V: o U e o V de cada par de colunas, na média de duas linhas.
            for r in 0..h / 2 {
                let (a, b) = (&d[2 * r * s..], &d[(2 * r + 1) * s..]);
                for k in 0..w / 2 {
                    uv[r * w + 2 * k] = ((a[4 * k + 1] as u16 + b[4 * k + 1] as u16 + 1) / 2) as u8;
                    uv[r * w + 2 * k + 1] = ((a[4 * k + 3] as u16 + b[4 * k + 3] as u16 + 1) / 2) as u8;
                }
            }
        }
        Bruto::Bgr24 { de_baixo } => {
            let s = (sw * 3 + 3) & !3;
            if d.len() < s * sh {
                return false;
            }
            let linha = |r: usize| if de_baixo { &d[(sh - 1 - r) * s..] } else { &d[r * s..] };
            // BT.601 de faixa limitada, o que o H.264 espera.
            for r in 0..h {
                let l = linha(r);
                for x in 0..w {
                    let (b, g, rr) = (l[3 * x] as i32, l[3 * x + 1] as i32, l[3 * x + 2] as i32);
                    y[r * w + x] = (((66 * rr + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
                }
            }
            for r in 0..h / 2 {
                let (a, c) = (linha(2 * r), linha(2 * r + 1));
                for k in 0..w / 2 {
                    let (mut b, mut g, mut rr) = (0i32, 0i32, 0i32);
                    for l in [a, c] {
                        for x in [2 * k, 2 * k + 1] {
                            b += l[3 * x] as i32;
                            g += l[3 * x + 1] as i32;
                            rr += l[3 * x + 2] as i32;
                        }
                    }
                    let (b, g, rr) = ((b + 2) / 4, (g + 2) / 4, (rr + 2) / 4);
                    uv[r * w + 2 * k] = (((-38 * rr - 74 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
                    uv[r * w + 2 * k + 1] = (((112 * rr - 94 * g - 18 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
                }
            }
        }
    }
    true
}

/// A fábrica do servidor: a webcam aqui, o resto (RTSP, DVRIP) com a padrão.
pub struct ServerFactory {
    pub padrao: DefaultFactory,
}

impl SessionFactory for ServerFactory {
    fn create(&self, cfg: &CameraConfig, stop: &StopToken, on_source: SourceKnown) -> Box<dyn SessionRun> {
        if is_webcam(&cfg.url) {
            Box::new(WebcamSession::new(cfg.clone(), self.padrao.log.clone(), self.padrao.clock.clone(), stop.clone(), self.padrao.sink.clone()))
        } else {
            self.padrao.create(cfg, stop, on_source)
        }
    }
}

pub struct WebcamSession {
    cfg: CameraConfig,
    log: SharedLogger,
    #[allow(dead_code)]
    clock: Arc<dyn Clock>,
    stop: StopToken,
    sink: Option<SharedSink>,
    tag: String,
    streamed: bool,
}

impl WebcamSession {
    pub fn new(cfg: CameraConfig, log: SharedLogger, clock: Arc<dyn Clock>, stop: StopToken, sink: Option<SharedSink>) -> Self {
        let tag = format!("webcam.{}", cfg.name);
        Self { cfg, log, clock, stop, sink, tag, streamed: false }
    }
}

impl SessionRun for WebcamSession {
    fn run(&mut self) -> Result<()> {
        let r = self.capturar();
        if let Some(s) = &self.sink {
            s.on_stream_stopped();
        }
        r
    }
    fn streamed_ok(&self) -> bool {
        self.streamed
    }
}

#[cfg(not(windows))]
impl WebcamSession {
    fn capturar(&mut self) -> Result<()> {
        Err(Error::Config("webcam so no servidor para Windows".into()))
    }
}

#[cfg(not(windows))]
pub fn listar() -> Vec<String> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn listar_mics() -> Vec<String> {
    Vec::new()
}

#[cfg(windows)]
pub use win::{listar, listar_mics};

#[cfg(windows)]
mod win {
    use super::*;
    use vms_core::h26x;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;
    use vms_core::media::{AudioCodec, Sample, VideoCodec};
    use windows::core::{Interface, GUID, PWSTR};
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED};

    fn erro(onde: &str, e: windows::core::Error) -> Error {
        Error::Io(format!("{onde}: {} (0x{:08x})", e.message(), e.code().0 as u32))
    }

    /// COM e Media Foundation ligados nesta thread enquanto viver.
    struct Mf(bool);

    impl Mf {
        fn iniciar() -> Result<Mf> {
            // SAFETY: inicialização por thread, desfeita no Drop.
            unsafe {
                let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
                MFStartup(MF_VERSION, MFSTARTUP_FULL).map_err(|e| erro("MFStartup", e))?;
                Ok(Mf(com))
            }
        }
    }

    impl Drop for Mf {
        fn drop(&mut self) {
            // SAFETY: par do iniciar().
            unsafe {
                let _ = MFShutdown();
                if self.0 {
                    CoUninitialize();
                }
            }
        }
    }

    /// Copia e libera o vetor de IMFActivate que o MF aloca.
    unsafe fn ativacoes(arr: *mut Option<IMFActivate>, n: u32) -> Vec<IMFActivate> {
        let mut v = Vec::new();
        if arr.is_null() {
            return v;
        }
        for i in 0..n as usize {
            if let Some(a) = (*arr.add(i)).take() {
                v.push(a);
            }
        }
        CoTaskMemFree(Some(arr as *const _));
        v
    }

    unsafe fn dispositivos() -> Result<Vec<(String, IMFActivate)>> {
        aparelhos(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)
    }

    unsafe fn aparelhos(tipo: &GUID) -> Result<Vec<(String, IMFActivate)>> {
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 1).map_err(|e| erro("MFCreateAttributes", e))?;
        let attrs = attrs.ok_or_else(|| Error::Io("MFCreateAttributes".into()))?;
        attrs.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, tipo).map_err(|e| erro("SetGUID", e))?;
        let mut arr: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut n = 0u32;
        MFEnumDeviceSources(&attrs, &mut arr, &mut n).map_err(|e| erro("MFEnumDeviceSources", e))?;
        Ok(ativacoes(arr, n).into_iter().map(|a| (nome_de(&a), a)).collect())
    }

    unsafe fn nome_de(a: &IMFActivate) -> String {
        let mut p = PWSTR::null();
        let mut len = 0u32;
        if a.GetAllocatedString(&MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME, &mut p, &mut len).is_err() || p.is_null() {
            return String::from("webcam");
        }
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }

    /// Os nomes das webcams deste computador, na ordem do Windows.
    pub fn listar() -> Vec<String> {
        let Ok(_mf) = Mf::iniciar() else { return Vec::new() };
        // SAFETY: COM/MF iniciados acima.
        unsafe {
            let mut v: Vec<String> = dispositivos().map(|v| v.into_iter().map(|(n, _)| n).collect()).unwrap_or_default();
            // As antigas que só o DirectShow vê também servem.
            for (n, _) in ds::aparelhos().unwrap_or_default() {
                if !v.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
                    v.push(n);
                }
            }
            v
        }
    }

    /// Os microfones deste computador, na ordem do Windows.
    pub fn listar_mics() -> Vec<String> {
        let Ok(_mf) = Mf::iniciar() else { return Vec::new() };
        // SAFETY: COM/MF iniciados acima.
        unsafe { aparelhos(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID).map(|v| v.into_iter().map(|(n, _)| n).collect()).unwrap_or_default() }
    }

    fn par(v: u64) -> (u32, u32) {
        ((v >> 32) as u32, v as u32)
    }

    fn junta(a: u32, b: u32) -> u64 {
        ((a as u64) << 32) | b as u64
    }

    /// Um formato que a webcam oferece.
    struct Formato {
        tipo: IMFMediaType,
        w: u32,
        h: u32,
        fps: f64,
        sub: GUID,
    }

    unsafe fn formatos(r: &IMFSourceReader, stream: u32) -> Vec<Formato> {
        let mut v = Vec::new();
        for i in 0.. {
            let Ok(t) = r.GetNativeMediaType(stream, i) else { break };
            let (w, h) = par(t.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or(0));
            let (num, den) = par(t.GetUINT64(&MF_MT_FRAME_RATE).unwrap_or(0));
            let sub = t.GetGUID(&MF_MT_SUBTYPE).unwrap_or_default();
            if w > 0 && h > 0 && sub != MFVideoFormat_H264 {
                v.push(Formato { tipo: t, w, h, fps: if den > 0 { num as f64 / den as f64 } else { 0.0 }, sub });
            }
        }
        v
    }

    /// O mais perto do tamanho pedido; empate, o que alcança os quadros por
    /// segundo, depois o que não precisa descomprimir.
    fn melhor(fs: &[Formato], p: &Pedido) -> Option<usize> {
        let custo = |f: &Formato| {
            let tam = (f.w as i64 - p.largura as i64).abs() + (f.h as i64 - p.altura as i64).abs();
            let falta_fps = if f.fps + 0.5 >= p.fps as f64 { 0 } else { 1 };
            let sub = if f.sub == MFVideoFormat_NV12 {
                0
            } else if f.sub == MFVideoFormat_YUY2 {
                1
            } else if f.sub == MFVideoFormat_MJPG {
                2
            } else {
                3
            };
            (tam, falta_fps, sub, (f.fps * 10.0) as i64)
        };
        (0..fs.len()).min_by_key(|&i| custo(&fs[i]))
    }

    fn sub_nome(g: &GUID) -> &'static str {
        if *g == MFVideoFormat_NV12 {
            "NV12"
        } else if *g == MFVideoFormat_YUY2 {
            "YUY2"
        } else if *g == MFVideoFormat_MJPG {
            "MJPEG"
        } else {
            "outro"
        }
    }

    /// Um VARIANT de 24 bytes só com o que o ICodecAPI precisa: VT_UI4 e VT_BOOL.
    #[repr(C)]
    struct Variante {
        vt: u16,
        r: [u16; 3],
        val: u64,
        pad: u64,
    }

    unsafe fn codec_api(mft: &IMFTransform, api: &GUID, vt: u16, val: u64) -> bool {
        let Ok(c) = mft.cast::<ICodecAPI>() else { return false };
        let v = Variante { vt, r: [0; 3], val, pad: 0 };
        c.SetValue(api, &v as *const Variante as *const _).is_ok()
    }

    const VT_UI4: u16 = 19;
    const VT_BOOL: u16 = 11;

    unsafe fn tipo_video(sub: &GUID, w: u32, h: u32, fps: u32) -> Result<IMFMediaType> {
        let t = MFCreateMediaType().map_err(|e| erro("MFCreateMediaType", e))?;
        let ok = (|| -> windows::core::Result<()> {
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            t.SetGUID(&MF_MT_SUBTYPE, sub)?;
            t.SetUINT64(&MF_MT_FRAME_SIZE, junta(w, h))?;
            t.SetUINT64(&MF_MT_FRAME_RATE, junta(fps, 1))?;
            t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, junta(1, 1))?;
            t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            Ok(())
        })();
        ok.map_err(|e| erro("tipo de video", e))?;
        Ok(t)
    }

    /// O codificador H.264 do Windows (síncrono: o de hardware é assíncrono).
    unsafe fn codificador(w: u32, h: u32, fps: u32, kbps: u32) -> Result<IMFTransform> {
        let ent = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: MFVideoFormat_NV12 };
        let sai = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: MFVideoFormat_H264 };
        let mut arr: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut n = 0u32;
        MFTEnumEx(MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER, Some(&ent), Some(&sai), &mut arr, &mut n).map_err(|e| erro("MFTEnumEx", e))?;
        let lista = ativacoes(arr, n);
        let act = lista.first().ok_or_else(|| Error::Config("o Windows nao tem codificador H.264 (edicao N sem o Media Feature Pack?)".into()))?;
        let mft: IMFTransform = act.ActivateObject().map_err(|e| erro("codificador H.264", e))?;
        // Um quadro-chave a cada 2 s (a gravação e o ao vivo começam nele),
        // sem quadros B (o .vms guarda um só tempo por quadro).
        codec_api(&mft, &CODECAPI_AVEncMPVGOPSize, VT_UI4, (fps * 2) as u64);
        codec_api(&mft, &CODECAPI_AVEncMPVDefaultBPictureCount, VT_UI4, 0);
        codec_api(&mft, &CODECAPI_AVLowLatencyMode, VT_BOOL, 0xFFFF);
        let saida = tipo_video(&MFVideoFormat_H264, w, h, fps)?;
        saida.SetUINT32(&MF_MT_AVG_BITRATE, kbps * 1000).map_err(|e| erro("bitrate", e))?;
        saida.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Base.0 as u32).map_err(|e| erro("perfil", e))?;
        mft.SetOutputType(0, &saida, 0).map_err(|e| erro("tipo de saida do H.264", e))?;
        let entrada = tipo_video(&MFVideoFormat_NV12, w, h, fps)?;
        mft.SetInputType(0, &entrada, 0).map_err(|e| erro("tipo de entrada do H.264", e))?;
        codec_api(&mft, &CODECAPI_AVEncMPVGOPSize, VT_UI4, (fps * 2) as u64);
        mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0).map_err(|e| erro("inicio do H.264", e))?;
        mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0).map_err(|e| erro("inicio do H.264", e))?;
        Ok(mft)
    }

    unsafe fn bytes_da_amostra(s: &IMFSample) -> windows::core::Result<Vec<u8>> {
        let b = s.ConvertToContiguousBuffer()?;
        let mut p: *mut u8 = std::ptr::null_mut();
        let mut len = 0u32;
        b.Lock(&mut p, None, Some(&mut len))?;
        let v = std::slice::from_raw_parts(p, len as usize).to_vec();
        let _ = b.Unlock();
        Ok(v)
    }

    /// Estado da entrega ao sink.
    struct Saida {
        w: u16,
        h: u16,
        anunciado: bool,
        csd: Vec<u8>,
        t0: Option<i64>,
        /// O começo da sessão e o do vídeo nele, em 90 kHz.
        inicio: Instant,
        base90: i64,
        quadros: u64,
        bytes: u64,
    }

    /// De onde vêm os quadros, já em NV12.
    enum Fonte {
        Mf { leitor: IMFSourceReader, stream: u32 },
        Ds { g: ds::Grafo, nv12: Vec<u8> },
    }

    impl Fonte {
        /// O próximo quadro e o tempo dele (100 ns); None = nada por ora.
        unsafe fn ler(&mut self, nome: &str) -> Result<Option<(i64, IMFSample)>> {
            match self {
                Fonte::Mf { leitor, stream } => {
                    let mut flags = 0u32;
                    let mut ts = 0i64;
                    let mut amostra: Option<IMFSample> = None;
                    leitor.ReadSample(*stream, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut amostra)).map_err(|e| erro("leitura da webcam", e))?;
                    if flags & (MF_SOURCE_READERF_ERROR.0 as u32 | MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                        return Err(Error::Io(format!("\"{nome}\" parou de mandar video (desconectada?)")));
                    }
                    Ok(amostra.map(|a| (ts, a)))
                }
                Fonte::Ds { g, nv12 } => {
                    let Some((t, dados)) = g.receber(std::time::Duration::from_millis(500)).map_err(|_| Error::Io(format!("\"{nome}\" parou de mandar video (desconectada?)")))? else {
                        return Ok(None);
                    };
                    if !para_nv12(g.bruto, &dados, g.w as usize, g.h as usize, nv12) {
                        return Ok(None);
                    }
                    let b = MFCreateMemoryBuffer(nv12.len() as u32).map_err(|e| erro("MFCreateMemoryBuffer", e))?;
                    let mut p: *mut u8 = std::ptr::null_mut();
                    b.Lock(&mut p, None, None).map_err(|e| erro("Lock", e))?;
                    std::ptr::copy_nonoverlapping(nv12.as_ptr(), p, nv12.len());
                    let _ = b.Unlock();
                    b.SetCurrentLength(nv12.len() as u32).map_err(|e| erro("SetCurrentLength", e))?;
                    let a = MFCreateSample().map_err(|e| erro("MFCreateSample", e))?;
                    a.AddBuffer(&b).map_err(|e| erro("AddBuffer", e))?;
                    Ok(Some(((t * 10_000_000.0) as i64, a)))
                }
            }
        }
    }

    /// A webcam pelo Media Foundation, já entregando NV12.
    unsafe fn abrir_mf(pedido: &Pedido) -> Result<(Fonte, String, u32, u32, f64, &'static str)> {
        let lista = dispositivos()?;
        let nomes: Vec<String> = lista.iter().map(|(n, _)| n.clone()).collect();
        let Some(i) = escolher(&nomes, &pedido.dispositivo) else {
            return Err(Error::Config(if nomes.is_empty() {
                "nenhuma webcam neste computador".into()
            } else {
                format!("webcam \"{}\" nao encontrada; ha: {}", pedido.dispositivo, nomes.join(", "))
            }));
        };
        let (nome, act) = &lista[i];
        let fonte: IMFMediaSource = act.ActivateObject().map_err(|e| erro(&format!("abrir \"{nome}\" (em uso por outro programa? camera bloqueada na privacidade do Windows?)"), e))?;
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 2).map_err(|e| erro("MFCreateAttributes", e))?;
        let attrs = attrs.ok_or_else(|| Error::Io("MFCreateAttributes".into()))?;
        // O leitor põe o conversor (YUY2/MJPEG -> NV12) sozinho.
        let _ = attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1);
        let leitor = MFCreateSourceReaderFromMediaSource(&fonte, &attrs).map_err(|e| erro("leitor da webcam", e))?;
        let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        let fs = formatos(&leitor, stream);
        let f = melhor(&fs, pedido).map(|i| &fs[i]).ok_or_else(|| Error::Protocol(format!("\"{nome}\" nao oferece formato de video")))?;
        leitor.SetCurrentMediaType(stream, None, &f.tipo).map_err(|e| erro("formato da webcam", e))?;
        let nv12 = tipo_video(&MFVideoFormat_NV12, f.w & !1, f.h & !1, f.fps.round().max(1.0) as u32)?;
        leitor.SetCurrentMediaType(stream, None, &nv12).map_err(|e| erro("conversao para NV12", e))?;
        let _ = leitor.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
        let _ = leitor.SetStreamSelection(stream, true);
        Ok((Fonte::Mf { leitor, stream }, nome.clone(), f.w, f.h, f.fps, sub_nome(&f.sub)))
    }

    impl WebcamSession {
        pub(super) fn capturar(&mut self) -> Result<()> {
            let _mf = Mf::iniciar()?;
            // SAFETY: COM/MF desta thread iniciados acima; os objetos COM
            // morrem antes do Mf (ordem das variáveis locais).
            unsafe { self.capturar_mf() }
        }

        unsafe fn capturar_mf(&mut self) -> Result<()> {
            let pedido = Pedido::da_url(&self.cfg.url);
            // Primeiro o Media Foundation; se ele não abrir a webcam, o DirectShow.
            let falha_mf = if pedido.directshow {
                None
            } else {
                match abrir_mf(&pedido) {
                    Ok((fonte, nome, w, h, fps_fonte, formato)) => return self.codificar(fonte, &pedido, &nome, w, h, fps_fonte, formato),
                    Err(e) => Some(e),
                }
            };
            match ds::abrir(&pedido) {
                Ok((g, nome)) => {
                    if let Some(e) = &falha_mf {
                        self.log.info(&self.tag, &format!("o Media Foundation nao abriu a webcam ({e}); indo pelo DirectShow"));
                    }
                    let (w, h, fps, formato) = (g.w, g.h, g.fps, g.formato);
                    self.codificar(Fonte::Ds { g, nv12: Vec::new() }, &pedido, &nome, w, h, fps, formato)
                }
                Err(e) => Err(match falha_mf {
                    Some(m) => Error::Io(format!("{m}; pelo DirectShow: {e}")),
                    None => e,
                }),
            }
        }

        #[allow(clippy::too_many_arguments)]
        unsafe fn codificar(&mut self, mut fonte: Fonte, pedido: &Pedido, nome: &str, w_fonte: u32, h_fonte: u32, fps_fonte: f64, formato: &str) -> Result<()> {
            // Largura e altura pares: o NV12 e o H.264 pedem.
            let (w, h) = (w_fonte & !1, h_fonte & !1);
            let fps = pedido.fps.min(fps_fonte.round().max(1.0) as u32).max(1);
            let kbps = pedido.kbps_para(w, h, fps);
            let mft = codificador(w, h, fps, kbps)?;
            let info = mft.GetOutputStreamInfo(0).map_err(|e| erro("GetOutputStreamInfo", e))?;
            let fornece = info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0;
            let tam_saida = info.cbSize.max(w * h * 3 / 2).max(1 << 16);
            self.log.info(&self.tag, &format!("\"{nome}\": {w}x{h} {formato} a {fps_fonte:.0} q/s da webcam, gravando {fps} q/s em H.264 a {kbps} kbps"));
            let inicio = Instant::now();
            let mic = self.abrir_microfone(pedido, nome, inicio);
            let r = self.laco(&mut fonte, &mft, nome, fps, w, h, fornece, tam_saida, inicio);
            drop(fonte);
            if let Some(m) = mic {
                m.parar();
            }
            r
        }

        #[allow(clippy::too_many_arguments)]
        unsafe fn laco(&mut self, fonte: &mut Fonte, mft: &IMFTransform, nome: &str, fps: u32, w: u32, h: u32, fornece: bool, tam_saida: u32, inicio: Instant) -> Result<()> {
            let intervalo = 10_000_000 / fps as i64; // 100 ns
            let mut proximo: Option<i64> = None;
            let mut saida = Saida { w: w as u16, h: h as u16, anunciado: false, csd: Vec::new(), t0: None, inicio, base90: 0, quadros: 0, bytes: 0 };
            let mut ultimo_log = std::time::Instant::now();
            let mut sem_quadro = std::time::Instant::now();
            while !self.stop.is_stopped() {
                let Some((ts, a)) = fonte.ler(nome)? else {
                    if sem_quadro.elapsed().as_secs() >= 10 {
                        return Err(Error::Timeout(format!("\"{nome}\" sem quadros ha 10 s")));
                    }
                    continue;
                };
                sem_quadro = std::time::Instant::now();
                // A webcam manda mais quadros do que o pedido: pula os de sobra.
                let due = *proximo.get_or_insert(ts);
                if ts + intervalo / 4 < due {
                    continue;
                }
                proximo = Some(due.max(ts - intervalo) + intervalo);
                let _ = a.SetSampleTime(ts);
                let _ = a.SetSampleDuration(intervalo);
                match mft.ProcessInput(0, &a, 0) {
                    Ok(()) => {}
                    Err(e) if e.code() == MF_E_NOTACCEPTING => {
                        self.esvaziar(mft, fornece, tam_saida, &mut saida)?;
                        mft.ProcessInput(0, &a, 0).map_err(|e| erro("codificacao", e))?;
                    }
                    Err(e) => return Err(erro("codificacao", e)),
                }
                self.esvaziar(mft, fornece, tam_saida, &mut saida)?;
                if ultimo_log.elapsed().as_secs() >= 60 {
                    let s = ultimo_log.elapsed().as_secs_f64();
                    self.log.debug(&self.tag, &format!("{:.1} q/s, {} kbps", saida.quadros as f64 / s, (saida.bytes as f64 * 8.0 / s / 1000.0) as u64));
                    saida.quadros = 0;
                    saida.bytes = 0;
                    ultimo_log = std::time::Instant::now();
                }
            }
            let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            Err(Error::Stopped)
        }

        /// Tira do codificador tudo o que ele tiver pronto.
        unsafe fn esvaziar(&mut self, mft: &IMFTransform, fornece: bool, tam: u32, s: &mut Saida) -> Result<()> {
            loop {
                let amostra = if fornece {
                    None
                } else {
                    let a = MFCreateSample().map_err(|e| erro("MFCreateSample", e))?;
                    let b = MFCreateMemoryBuffer(tam).map_err(|e| erro("MFCreateMemoryBuffer", e))?;
                    a.AddBuffer(&b).map_err(|e| erro("AddBuffer", e))?;
                    Some(a)
                };
                let mut buf = [MFT_OUTPUT_DATA_BUFFER { dwStreamID: 0, pSample: std::mem::ManuallyDrop::new(amostra), dwStatus: 0, pEvents: std::mem::ManuallyDrop::new(None) }];
                let mut status = 0u32;
                let r = mft.ProcessOutput(0, &mut buf, &mut status);
                let amostra = std::mem::ManuallyDrop::take(&mut buf[0].pSample);
                drop(std::mem::ManuallyDrop::take(&mut buf[0].pEvents));
                match r {
                    Ok(()) => {
                        if let Some(a) = amostra {
                            let t = a.GetSampleTime().unwrap_or(0);
                            let dados = bytes_da_amostra(&a).map_err(|e| erro("saida do H.264", e))?;
                            self.entregar(mft, dados, t, s);
                        }
                    }
                    Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                    Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                        let t = mft.GetOutputAvailableType(0, 0).map_err(|e| erro("novo tipo do H.264", e))?;
                        mft.SetOutputType(0, &t, 0).map_err(|e| erro("novo tipo do H.264", e))?;
                    }
                    Err(e) => return Err(erro("saida do H.264", e)),
                }
            }
        }

        unsafe fn entregar(&mut self, mft: &IMFTransform, mut au: Vec<u8>, t100ns: i64, s: &mut Saida) {
            if au.is_empty() {
                return;
            }
            let chave = h26x::is_keyframe(VideoCodec::H264, &au);
            if chave {
                let csd = h26x::extract_inband_csd(&au, VideoCodec::H264);
                if !csd.is_empty() {
                    s.csd = csd;
                } else {
                    // SPS/PPS fora da banda: no tipo de saída; vão na frente de
                    // cada quadro-chave, que é onde a gravação e o ao vivo procuram.
                    if s.csd.is_empty() {
                        s.csd = cabecalho(mft);
                    }
                    let mut v = s.csd.clone();
                    v.extend_from_slice(&au);
                    au = v;
                }
            }
            if !s.anunciado {
                if !chave || s.csd.is_empty() {
                    return;
                }
                s.anunciado = true;
                self.streamed = true;
                let (w, h) = h26x::dimensions(VideoCodec::H264, &s.csd).unwrap_or((s.w, s.h));
                if let Some(k) = &self.sink {
                    k.on_video_format(VideoCodec::H264, w, h, &s.csd);
                }
            }
            if s.t0.is_none() {
                s.t0 = Some(t100ns);
                s.base90 = s.inicio.elapsed().as_millis() as i64 * 90;
            }
            let t0 = s.t0.unwrap_or(t100ns);
            s.quadros += 1;
            s.bytes += au.len() as u64;
            let amostra = Sample::video(s.base90 + (t100ns - t0).max(0) * 9 / 1000, chave, au);
            if let Some(k) = &self.sink {
                k.on_sample(&amostra);
            }
        }
    }

    /// A thread do microfone; `parar` espera ela sair.
    struct Microfone {
        fim: Arc<AtomicBool>,
        thread: std::thread::JoinHandle<()>,
    }

    impl Microfone {
        fn parar(self) {
            self.fim.store(true, Ordering::SeqCst);
            let _ = self.thread.join();
        }
    }

    impl WebcamSession {
        /// Abre o microfone numa thread própria. Falhando, segue só com o vídeo.
        fn abrir_microfone(&self, pedido: &Pedido, webcam: &str, inicio: Instant) -> Option<Microfone> {
            if !self.cfg.record_audio || pedido.mic.as_deref().map(str::trim) == Some("-") {
                return None;
            }
            let fim = Arc::new(AtomicBool::new(false));
            let (f, stop, sink, log, tag) = (fim.clone(), self.stop.clone(), self.sink.clone(), self.log.clone(), self.tag.clone());
            let (pmic, webcam) = (pedido.mic.clone(), webcam.to_owned());
            let thread = std::thread::Builder::new()
                .name(format!("mic.{}", self.cfg.name))
                .spawn(move || {
                    let r = Mf::iniciar().and_then(|_mf| unsafe { capturar_som(pmic.as_deref(), &webcam, inicio, &f, &stop, sink.as_ref(), &log, &tag) });
                    if let Err(e) = r {
                        log.warn(&tag, &format!("sem som: {e}"));
                    }
                })
                .ok()?;
            Some(Microfone { fim, thread })
        }
    }

    const LOG_SOM_S: u64 = 60;

    #[allow(clippy::too_many_arguments)]
    unsafe fn capturar_som(pedido: Option<&str>, webcam: &str, inicio: Instant, fim: &AtomicBool, stop: &StopToken, sink: Option<&SharedSink>, log: &SharedLogger, tag: &str) -> Result<()> {
        let lista = aparelhos(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID)?;
        let nomes: Vec<String> = lista.iter().map(|(n, _)| n.clone()).collect();
        let Some(i) = escolher_mic(&nomes, pedido, webcam) else {
            return Err(Error::Config(if nomes.is_empty() { "nenhum microfone neste computador".into() } else { format!("microfone \"{}\" nao encontrado; ha: {}", pedido.unwrap_or(""), nomes.join(", ")) }));
        };
        let (nome, act) = &lista[i];
        let fonte: IMFMediaSource = act.ActivateObject().map_err(|e| erro(&format!("abrir o microfone \"{nome}\""), e))?;
        let leitor = MFCreateSourceReaderFromMediaSource(&fonte, None).map_err(|e| erro("leitor do microfone", e))?;
        let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        let nativo = leitor.GetNativeMediaType(stream, 0).map_err(|e| erro("formato do microfone", e))?;
        let taxa = nativo.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(48_000);
        let canais = nativo.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(1).max(1);
        // PCM 16 bits na taxa do aparelho: a conversão para 8 kHz é nossa.
        let t = MFCreateMediaType().map_err(|e| erro("MFCreateMediaType", e))?;
        (|| -> windows::core::Result<()> {
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
            t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, taxa)?;
            t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, canais)?;
            t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            t.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2 * canais)?;
            t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 2 * canais * taxa)?;
            Ok(())
        })()
        .map_err(|e| erro("tipo PCM", e))?;
        leitor.SetCurrentMediaType(stream, None, &t).map_err(|e| erro("PCM do microfone", e))?;
        let atual = leitor.GetCurrentMediaType(stream).map_err(|e| erro("formato do microfone", e))?;
        let taxa = atual.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(taxa);
        let canais = atual.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(canais);
        log.info(tag, &format!("som: \"{nome}\" ({taxa} Hz, {canais} canal(is)) em G.711 A-law a 8 kHz"));
        if let Some(k) = sink {
            k.on_audio_format(AudioCodec::G711A, 8000, 1, &[]);
        }
        let mut rs = Reamostrador::new(taxa, canais as u16);
        let mut pcm8 = Vec::new();
        let mut pts: Option<i64> = None;
        let mut pendente: Vec<u8> = Vec::new();
        let (mut pico, mut ultimo_log) = (0u16, Instant::now());
        while !fim.load(Ordering::SeqCst) && !stop.is_stopped() {
            let mut flags = 0u32;
            let mut amostra: Option<IMFSample> = None;
            leitor.ReadSample(stream, 0, None, Some(&mut flags), None, Some(&mut amostra)).map_err(|e| erro("leitura do microfone", e))?;
            if flags & (MF_SOURCE_READERF_ERROR.0 as u32 | MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                return Err(Error::Io(format!("o microfone \"{nome}\" parou")));
            }
            let Some(a) = amostra else { continue };
            let dados = bytes_da_amostra(&a).map_err(|e| erro("dados do microfone", e))?;
            for c in dados.chunks_exact(2) {
                pico = pico.max(i16::from_le_bytes([c[0], c[1]]).unsigned_abs());
            }
            if ultimo_log.elapsed().as_secs() >= LOG_SOM_S {
                log.debug(tag, &format!("pico do som no ultimo periodo: {pico} de 32767"));
                pico = 0;
                ultimo_log = Instant::now();
            }
            pcm8.clear();
            rs.alimentar(&dados, &mut pcm8);
            // A primeira amostra vale o instante em que chegou, no relógio da sessão.
            let p = pts.get_or_insert_with(|| inicio.elapsed().as_millis() as i64 * 8);
            pendente.extend(pcm8.iter().map(|&x| vms_core::g711::linear_to_alaw(x)));
            // 20 ms por pacote, como as câmeras.
            while pendente.len() >= 160 {
                let pacote: Vec<u8> = pendente.drain(..160).collect();
                let s = Sample::audio(*p, pacote);
                *p += 160;
                if let Some(k) = sink {
                    k.on_sample(&s);
                }
            }
        }
        Ok(())
    }

    /// A webcam pelo DirectShow: o caminho antigo, que os drivers de antes do
    /// servidor de quadros do Windows (como o da LifeCam VX-3000) ainda atendem.
    /// Fonte → Sample Grabber (copia cada quadro para nós) → renderizador nulo.
    #[allow(non_snake_case)]
    pub(super) mod ds {
        use super::*;
        use std::ffi::c_void;
        use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
        use std::time::Duration;
        use windows::core::{implement, interface, w, IUnknown, IUnknown_Vtbl, BOOL, HRESULT};
        use windows::Win32::Foundation::S_OK;
        use windows::Win32::Media::DirectShow::*;
        use windows::Win32::System::Com::StructuredStorage::IPropertyBag;
        use windows::Win32::System::Com::{CoCreateInstance, IEnumMoniker, IMoniker, CLSCTX_INPROC_SERVER};
        use windows::Win32::System::Variant::{VariantClear, VARIANT, VT_BSTR};

        const CLSID_SAMPLE_GRABBER: GUID = GUID::from_u128(0xc1f400a0_3f08_11d3_9f0b_006008039e37);
        const CLSID_NULL_RENDERER: GUID = GUID::from_u128(0xc1f400a4_3f08_11d3_9f0b_006008039e37);

        // O Sample Grabber (qedit.h) saiu do SDK, mas o qedit.dll segue no Windows.
        #[interface("6B652FFF-11FE-4fce-92AD-0266B5D7C78F")]
        unsafe trait ISampleGrabber: IUnknown {
            fn SetOneShot(&self, um: BOOL) -> HRESULT;
            fn SetMediaType(&self, tipo: *const AM_MEDIA_TYPE) -> HRESULT;
            fn GetConnectedMediaType(&self, tipo: *mut AM_MEDIA_TYPE) -> HRESULT;
            fn SetBufferSamples(&self, guardar: BOOL) -> HRESULT;
            fn GetCurrentBuffer(&self, tam: *mut i32, buf: *mut i32) -> HRESULT;
            fn GetCurrentSample(&self, amostra: *mut *mut c_void) -> HRESULT;
            fn SetCallback(&self, cb: *mut c_void, qual: i32) -> HRESULT;
        }

        #[interface("0579154A-2B53-4994-B0D0-E773148EFF85")]
        unsafe trait ISampleGrabberCB: IUnknown {
            fn SampleCB(&self, t: f64, amostra: *mut c_void) -> HRESULT;
            fn BufferCB(&self, t: f64, buf: *mut u8, tam: i32) -> HRESULT;
        }

        /// Recebe os quadros na thread do DirectShow e passa adiante; com a
        /// fila cheia, o quadro fica para trás (o codificador não espera).
        #[implement(ISampleGrabberCB)]
        struct Retorno {
            tx: SyncSender<(f64, Vec<u8>)>,
        }

        impl ISampleGrabberCB_Impl for Retorno_Impl {
            unsafe fn SampleCB(&self, _t: f64, _amostra: *mut c_void) -> HRESULT {
                S_OK
            }
            unsafe fn BufferCB(&self, t: f64, buf: *mut u8, tam: i32) -> HRESULT {
                if !buf.is_null() && tam > 0 {
                    let v = std::slice::from_raw_parts(buf, tam as usize).to_vec();
                    let _ = self.tx.try_send((t, v));
                }
                S_OK
            }
        }

        fn com(onde: &str, h: HRESULT) -> Result<()> {
            h.ok().map_err(|e| erro(onde, e))
        }

        unsafe fn livrar_formato(t: &mut AM_MEDIA_TYPE) {
            if !t.pbFormat.is_null() {
                CoTaskMemFree(Some(t.pbFormat as *const _));
                t.pbFormat = std::ptr::null_mut();
                t.cbFormat = 0;
            }
            drop(std::mem::ManuallyDrop::take(&mut t.pUnk));
        }

        unsafe fn livrar(t: *mut AM_MEDIA_TYPE) {
            if !t.is_null() {
                livrar_formato(&mut *t);
                CoTaskMemFree(Some(t as *const _));
            }
        }

        /// Largura, altura (com o sinal: positiva no RGB é de baixo para cima)
        /// e quadros por segundo de um tipo com VIDEOINFOHEADER.
        unsafe fn video_info(t: &AM_MEDIA_TYPE) -> Option<(i32, i32, f64)> {
            if t.formattype != FORMAT_VideoInfo || t.pbFormat.is_null() || (t.cbFormat as usize) < std::mem::size_of::<VIDEOINFOHEADER>() {
                return None;
            }
            let v = &*(t.pbFormat as *const VIDEOINFOHEADER);
            let fps = if v.AvgTimePerFrame > 0 { 10_000_000.0 / v.AvgTimePerFrame as f64 } else { 0.0 };
            Some((v.bmiHeader.biWidth, v.bmiHeader.biHeight, fps))
        }

        fn bruto(sub: &GUID, altura: i32) -> Option<Bruto> {
            if *sub == MEDIASUBTYPE_NV12 {
                Some(Bruto::Nv12)
            } else if *sub == MEDIASUBTYPE_YUY2 {
                Some(Bruto::Yuy2)
            } else if *sub == MEDIASUBTYPE_I420 || *sub == MEDIASUBTYPE_IYUV {
                Some(Bruto::I420)
            } else if *sub == MEDIASUBTYPE_RGB24 {
                Some(Bruto::Bgr24 { de_baixo: altura > 0 })
            } else {
                None
            }
        }

        fn nome_sub(sub: &GUID) -> &'static str {
            if *sub == MEDIASUBTYPE_NV12 {
                "NV12"
            } else if *sub == MEDIASUBTYPE_YUY2 {
                "YUY2"
            } else if *sub == MEDIASUBTYPE_I420 || *sub == MEDIASUBTYPE_IYUV {
                "I420"
            } else if *sub == MEDIASUBTYPE_MJPG {
                "MJPEG"
            } else if *sub == MEDIASUBTYPE_RGB24 {
                "RGB24"
            } else {
                "outro"
            }
        }

        /// As webcams que o DirectShow vê, com o nome que o Windows dá.
        pub(in super::super) unsafe fn aparelhos() -> Result<Vec<(String, IMoniker)>> {
            let de: ICreateDevEnum = CoCreateInstance(&CLSID_SystemDeviceEnum, None, CLSCTX_INPROC_SERVER).map_err(|e| erro("SystemDeviceEnum", e))?;
            let mut en: Option<IEnumMoniker> = None;
            // S_FALSE e nada: nenhuma webcam.
            de.CreateClassEnumerator(&CLSID_VideoInputDeviceCategory, &mut en, 0).map_err(|e| erro("CreateClassEnumerator", e))?;
            let Some(en) = en else { return Ok(Vec::new()) };
            let mut v = Vec::new();
            loop {
                let mut m = [None];
                let mut n = 0u32;
                if en.Next(&mut m, Some(&mut n)) != S_OK || n == 0 {
                    break;
                }
                let Some(m) = m[0].take() else { break };
                v.push((nome(&m).unwrap_or_else(|| "webcam".into()), m));
            }
            Ok(v)
        }

        unsafe fn nome(m: &IMoniker) -> Option<String> {
            let bag: IPropertyBag = m.BindToStorage(None, None).ok()?;
            let mut v = VARIANT::default();
            bag.Read(w!("FriendlyName"), &mut v, None).ok()?;
            let s = (v.Anonymous.Anonymous.vt == VT_BSTR).then(|| v.Anonymous.Anonymous.Anonymous.bstrVal.to_string());
            let _ = VariantClear(&mut v);
            s
        }

        /// O grafo rodando; parado e desfeito no Drop.
        pub(in super::super) struct Grafo {
            controle: IMediaControl,
            grab: ISampleGrabber,
            _cb: ISampleGrabberCB,
            _g: IGraphBuilder,
            rx: Receiver<(f64, Vec<u8>)>,
            pub w: u32,
            pub h: u32,
            pub fps: f64,
            pub bruto: Bruto,
            pub formato: &'static str,
        }

        impl Grafo {
            /// O próximo quadro (tempo em segundos e os bytes); Err = o grafo parou.
            pub fn receber(&self, espera: Duration) -> std::result::Result<Option<(f64, Vec<u8>)>, ()> {
                match self.rx.recv_timeout(espera) {
                    Ok(q) => Ok(Some(q)),
                    Err(RecvTimeoutError::Timeout) => Ok(None),
                    Err(RecvTimeoutError::Disconnected) => Err(()),
                }
            }
        }

        impl Drop for Grafo {
            fn drop(&mut self) {
                // SAFETY: objetos COM vivos; o retorno sai antes do grafo ser solto.
                unsafe {
                    let _ = self.controle.Stop();
                    let _ = self.grab.SetCallback(std::ptr::null_mut(), 1);
                }
            }
        }

        /// Abre a webcam do pedido: o formato mais perto do pedido e, se o
        /// Sample Grabber não aceitar o dela, RGB24 (o Windows converte).
        pub(in super::super) unsafe fn abrir(pedido: &Pedido) -> Result<(Grafo, String)> {
            let lista = aparelhos()?;
            let nomes: Vec<String> = lista.iter().map(|(n, _)| n.clone()).collect();
            let Some(i) = escolher(&nomes, &pedido.dispositivo) else {
                return Err(Error::Config(if nomes.is_empty() { "nenhuma webcam no DirectShow".into() } else { format!("webcam \"{}\" nao encontrada; ha: {}", pedido.dispositivo, nomes.join(", ")) }));
            };
            let (nome, m) = &lista[i];
            let g = match montar(m, pedido, false) {
                Ok(g) => g,
                Err(_) => montar(m, pedido, true)?,
            };
            Ok((g, nome.clone()))
        }

        unsafe fn montar(m: &IMoniker, pedido: &Pedido, rgb: bool) -> Result<Grafo> {
            let fonte: IBaseFilter = m.BindToObject(None, None).map_err(|e| erro("abrir a webcam (em uso por outro programa?)", e))?;
            let g: IGraphBuilder = CoCreateInstance(&CLSID_FilterGraph, None, CLSCTX_INPROC_SERVER).map_err(|e| erro("FilterGraph", e))?;
            let cgb: ICaptureGraphBuilder2 = CoCreateInstance(&CLSID_CaptureGraphBuilder2, None, CLSCTX_INPROC_SERVER).map_err(|e| erro("CaptureGraphBuilder2", e))?;
            cgb.SetFiltergraph(&g).map_err(|e| erro("SetFiltergraph", e))?;
            g.AddFilter(&fonte, w!("webcam")).map_err(|e| erro("AddFilter", e))?;

            // O formato da webcam: o mais perto do tamanho pedido, como no MF.
            let mut sub_fonte = GUID::zeroed();
            let mut fps_fonte = 0.0;
            let mut p: *mut c_void = std::ptr::null_mut();
            if cgb.FindInterface(Some(&PIN_CATEGORY_CAPTURE), Some(&MEDIATYPE_Video), &fonte, &IAMStreamConfig::IID, &mut p).is_ok() && !p.is_null() {
                let cfg = IAMStreamConfig::from_raw(p);
                let (mut n, mut tam) = (0i32, 0i32);
                if cfg.GetNumberOfCapabilities(&mut n, &mut tam).is_ok() {
                    let mut caps = vec![0u8; tam.max(0) as usize + 256];
                    let mut tipos: Vec<*mut AM_MEDIA_TYPE> = Vec::new();
                    let mut melhor: Option<(usize, (i64, i32, i32, i64))> = None;
                    for i in 0..n {
                        let mut t: *mut AM_MEDIA_TYPE = std::ptr::null_mut();
                        if cfg.GetStreamCaps(i, &mut t, caps.as_mut_ptr()).is_err() || t.is_null() {
                            continue;
                        }
                        tipos.push(t);
                        let Some((w, h, fps)) = video_info(&*t) else { continue };
                        let tam = (w.abs() as i64 - pedido.largura as i64).abs() + (h.abs() as i64 - pedido.altura as i64).abs();
                        let falta = if fps + 0.5 >= pedido.fps as f64 { 0 } else { 1 };
                        let pref = if bruto(&(*t).subtype, h).is_some() { 0 } else { 1 };
                        let custo = (tam, falta, pref, (fps * 10.0) as i64);
                        if melhor.is_none_or(|(_, c)| custo < c) {
                            melhor = Some((tipos.len() - 1, custo));
                        }
                    }
                    if let Some((i, _)) = melhor {
                        let t = tipos[i];
                        sub_fonte = (*t).subtype;
                        fps_fonte = video_info(&*t).map(|x| x.2).unwrap_or(0.0);
                        let _ = cfg.SetFormat(t);
                    }
                    for t in tipos {
                        livrar(t);
                    }
                }
            }

            let gf: IBaseFilter = CoCreateInstance(&CLSID_SAMPLE_GRABBER, None, CLSCTX_INPROC_SERVER).map_err(|e| erro("Sample Grabber (qedit.dll)", e))?;
            let grab: ISampleGrabber = gf.cast().map_err(|e| erro("ISampleGrabber", e))?;
            let sub = if !rgb && bruto(&sub_fonte, -1).is_some() && sub_fonte != MEDIASUBTYPE_RGB24 { sub_fonte } else { MEDIASUBTYPE_RGB24 };
            let tipo = AM_MEDIA_TYPE { majortype: MEDIATYPE_Video, subtype: sub, formattype: FORMAT_VideoInfo, ..Default::default() };
            com("tipo do Sample Grabber", grab.SetMediaType(&tipo))?;
            g.AddFilter(&gf, w!("grabber")).map_err(|e| erro("AddFilter", e))?;
            let nulo: IBaseFilter = CoCreateInstance(&CLSID_NULL_RENDERER, None, CLSCTX_INPROC_SERVER).map_err(|e| erro("Null Renderer", e))?;
            g.AddFilter(&nulo, w!("nulo")).map_err(|e| erro("AddFilter", e))?;
            cgb.RenderStream(Some(&PIN_CATEGORY_CAPTURE), &MEDIATYPE_Video, &fonte, &gf, &nulo).map_err(|e| erro(&format!("ligar a webcam em {}", nome_sub(&sub)), e))?;

            let mut ligado = AM_MEDIA_TYPE::default();
            com("tipo ligado", grab.GetConnectedMediaType(&mut ligado))?;
            let info = video_info(&ligado);
            let sub_ligado = ligado.subtype;
            livrar_formato(&mut ligado);
            let (w, h, fps) = info.ok_or_else(|| Error::Protocol("a webcam nao disse o tamanho do quadro".into()))?;
            let bruto = bruto(&sub_ligado, h).ok_or_else(|| Error::Protocol(format!("formato {} sem conversao", nome_sub(&sub_ligado))))?;
            let fps = if fps > 0.0 { fps } else if fps_fonte > 0.0 { fps_fonte } else { 30.0 };

            let _ = grab.SetOneShot(false.into());
            let _ = grab.SetBufferSamples(false.into());
            let (tx, rx) = sync_channel(3);
            let cb: ISampleGrabberCB = Retorno { tx }.into();
            com("SetCallback", grab.SetCallback(cb.as_raw(), 1))?;
            let controle: IMediaControl = g.cast().map_err(|e| erro("IMediaControl", e))?;
            controle.Run().map_err(|e| erro("iniciar a webcam", e))?;
            let formato = if sub_fonte == sub_ligado || sub_fonte == GUID::zeroed() { nome_sub(&sub_ligado) } else { nome_sub(&sub_fonte) };
            Ok(Grafo { controle, grab, _cb: cb, _g: g, rx, w: w.unsigned_abs(), h: h.unsigned_abs(), fps, bruto, formato })
        }
    }

    unsafe fn cabecalho(mft: &IMFTransform) -> Vec<u8> {
        let Ok(t) = mft.GetOutputCurrentType(0) else { return Vec::new() };
        let Ok(n) = t.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER) else { return Vec::new() };
        let mut v = vec![0u8; n as usize];
        if t.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut v, None).is_err() {
            return Vec::new();
        }
        v
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endereco() {
        let p = Pedido::da_url("webcam://Lenovo%20Performance RGB Camera?w=640&h=480&fps=10");
        assert_eq!(p, Pedido { dispositivo: "Lenovo Performance RGB Camera".into(), largura: 640, altura: 480, fps: 10, kbps: 0, mic: None, directshow: false });
        assert!(Pedido::da_url("webcam://0?api=ds").directshow && !Pedido::da_url("webcam://0?api=mf").directshow);
        assert_eq!(p.kbps_para(1280, 720, 15), 1500);
        assert_eq!(Pedido::da_url("WEBCAM://").dispositivo, "");
        assert_eq!(Pedido::da_url("webcam://1?kbps=900").kbps_para(1920, 1080, 30), 900);
        assert!(is_webcam(" Webcam://x") && !is_webcam("rtsp://webcam://"));
    }

    #[test]
    fn escolha() {
        let n = vec!["Lenovo Performance RGB Camera".to_owned(), "Lenovo Performance IR Camera".to_owned()];
        assert_eq!(escolher(&n, ""), Some(0));
        assert_eq!(escolher(&n, "1"), Some(1));
        assert_eq!(escolher(&n, "2"), None);
        assert_eq!(escolher(&n, "ir camera"), Some(1));
        assert_eq!(escolher(&n, "lenovo performance rgb camera"), Some(0));
        assert_eq!(escolher(&n, "logitech"), None);
        assert_eq!(escolher(&[], ""), None);
    }

    #[test]
    fn microfone() {
        let m = vec!["Microfone (Realtek Audio)".to_owned(), "Microfone (C920 HD Pro Webcam)".to_owned()];
        assert_eq!(escolher_mic(&m, None, "C920 HD Pro Webcam"), Some(1));
        assert_eq!(escolher_mic(&m, None, "Lenovo Performance RGB Camera"), Some(0));
        assert_eq!(escolher_mic(&m, Some("-"), "C920"), None);
        assert_eq!(escolher_mic(&m, Some("realtek"), "C920 HD Pro Webcam"), Some(0));
        assert_eq!(escolher_mic(&[], None, "x"), None);
        assert_eq!(Pedido::da_url("webcam://0?mic=Realtek%20Audio").mic.as_deref(), Some("Realtek Audio"));
    }

    #[test]
    fn conversao_nv12() {
        // 4x2: cinza médio em todos os formatos dá Y 128 e UV 128.
        let mut out = Vec::new();
        assert!(para_nv12(Bruto::Yuy2, &[128u8; 16], 4, 2, &mut out));
        assert_eq!(out, vec![128u8; 12]);
        assert!(para_nv12(Bruto::I420, &[128u8; 12], 4, 2, &mut out));
        assert_eq!(out, vec![128u8; 12]);
        assert!(para_nv12(Bruto::Nv12, &[7u8; 12], 4, 2, &mut out));
        assert_eq!(out, vec![7u8; 12]);
        // BGR branco e preto, de baixo para cima: a linha de cima é a última.
        let mut bgr = vec![0u8; 12 * 2];
        bgr[12..].fill(255);
        assert!(para_nv12(Bruto::Bgr24 { de_baixo: true }, &bgr, 4, 2, &mut out));
        assert_eq!(&out[..4], &[235; 4]);
        assert_eq!(&out[4..8], &[16; 4]);
        assert!(out[8..].iter().all(|&c| c == 128));
        // YUY2 com U e V diferentes, ímpar na largura: corta para par.
        let yuy2 = [10, 20, 11, 30, 12, 20, 13, 30, 99, 99, 10, 40, 11, 50, 12, 40, 13, 50, 99, 99];
        assert!(para_nv12(Bruto::Yuy2, &yuy2, 5, 2, &mut out));
        assert_eq!(out, vec![10, 11, 12, 13, 10, 11, 12, 13, 30, 40, 30, 40]);
        assert!(!para_nv12(Bruto::I420, &[0u8; 5], 4, 2, &mut out));
    }

    #[test]
    fn reamostragem() {
        // 48 kHz estéreo, 30 ms de um tom constante: 240 amostras a 8 kHz.
        let mut pcm = Vec::new();
        for _ in 0..1440 {
            pcm.extend_from_slice(&1000i16.to_le_bytes());
            pcm.extend_from_slice(&3000i16.to_le_bytes());
        }
        let mut r = Reamostrador::new(48_000, 2);
        let mut out = Vec::new();
        r.alimentar(&pcm[..1000], &mut out);
        r.alimentar(&pcm[1000..], &mut out);
        assert_eq!(out.len(), 240);
        assert!(out.iter().all(|&x| x == 2000));
        // 44,1 kHz mono: 441 → 80.
        let mut r = Reamostrador::new(44_100, 1);
        let mut out = Vec::new();
        r.alimentar(&vec![0u8; 882], &mut out);
        assert_eq!(out.len(), 80);
    }

    /// Com uma webcam de verdade: `cargo test -- --ignored webcam_real`.
    #[test]
    #[ignore]
    fn webcam_real() {
        com_webcam("webcam://?w=640&h=480&fps=10");
    }

    /// O mesmo, pelo DirectShow: `cargo test -- --ignored webcam_directshow`.
    #[test]
    #[ignore]
    fn webcam_directshow() {
        com_webcam("webcam://?w=640&h=480&fps=10&api=ds");
    }

    fn com_webcam(url: &str) {
        let nomes = listar();
        println!("webcams: {nomes:?}");
        assert!(!nomes.is_empty());
        let sink = Arc::new(vms_core::sink::RecordingSink::default());
        let cfg = CameraConfig { name: "teste".into(), url: url.into(), ..Default::default() };
        let stop = StopToken::new();
        let st = stop.clone();
        let sk: SharedSink = sink.clone();
        let th = std::thread::spawn(move || {
            let mut s = WebcamSession::new(cfg, std::sync::Arc::new(vms_core::log::ConsoleLogger), Arc::new(vms_core::clock::SystemClock), st, Some(sk));
            s.run()
        });
        let t0 = std::time::Instant::now();
        while sink.samples.lock().unwrap().iter().filter(|s| s.kind == vms_core::media::TrackKind::Video).count() < 30 && t0.elapsed().as_secs() < 15 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        stop.stop();
        let r = th.join().unwrap();
        let ev = sink.events.lock().unwrap().clone();
        let am = sink.samples.lock().unwrap();
        println!("eventos {ev:?}, {} quadros, fim {r:?}", am.len());
        assert!(ev.iter().any(|e| e.starts_with("video H264 640x480")), "{ev:?}");
        let v: Vec<_> = am.iter().filter(|s| s.kind == vms_core::media::TrackKind::Video).collect();
        assert!(v[0].is_keyframe());
        assert!(v.len() >= 30);
        let chaves = v.iter().filter(|s| s.is_keyframe()).count();
        assert!(chaves >= 1 && chaves < v.len());
        assert!(v.windows(2).all(|w| w[1].pts > w[0].pts));
        // Som, se o computador tem microfone: 160 bytes a cada 20 ms, colado no vídeo.
        if !listar_mics().is_empty() {
            assert!(ev.iter().any(|e| e == "audio G711A 8000 1"), "{ev:?}");
            let a: Vec<_> = am.iter().filter(|s| s.kind == vms_core::media::TrackKind::Audio).collect();
            let seg_audio = a.len() as f64 * 0.02;
            let seg_video = (v.last().unwrap().pts - v[0].pts) as f64 / 90_000.0;
            println!("audio {} pacotes ({seg_audio:.2} s; 1o em {:.3} s), video {seg_video:.2} s (1o em {:.3} s)", a.len(), a[0].pts as f64 / 8000.0, v[0].pts as f64 / 90_000.0);
            assert!(a.iter().all(|s| s.data.len() == 160));
            // Microfone ligado tem ao menos ruído: não é tudo o mesmo byte.
            let mut valores: Vec<u8> = a.iter().flat_map(|s| s.data.iter().copied()).collect();
            valores.sort_unstable();
            valores.dedup();
            let pico = a.iter().flat_map(|s| s.data.iter()).map(|&x| vms_core::g711::alaw_to_linear(x).unsigned_abs()).max().unwrap_or(0);
            println!("{} valores A-law diferentes, pico {pico}", valores.len());
            assert!(valores.len() > 4);
            assert!((seg_audio - seg_video).abs() < 1.0);
        }
    }
}
