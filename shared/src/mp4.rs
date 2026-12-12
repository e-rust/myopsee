//! Um trecho gravado num MP4 comum, sem recodificar: o vídeo H.264/H.265 como veio da
//! câmera (Annex-B virando tamanho + NAL) e o som em PCM de 16 bits (o G.711 decodificado)
//! ou o AAC como está. O `moov` vai no fim: quem toca um arquivo inteiro não precisa dele
//! na frente.
//!
//! Os instantes são os de parede (ms) de cada sample; o vídeo começa no primeiro quadro
//! (um keyframe) e o som é alinhado a ele: o que vem antes some e o que falta no começo
//! vira silêncio.

use crate::g711;
use crate::h26x;
use crate::media::{AudioCodec, AudioTrackInfo, VideoCodec, VideoTrackInfo};

/// Um sample com o instante de parede.
pub struct Mp4Sample<'a> {
    pub ms: i64,
    pub keyframe: bool,
    pub data: &'a [u8],
}

/// A escala de tempo do vídeo: o ms do relógio de parede, em 90 kHz como de costume.
const VIDEO_SCALE: u32 = 90_000;

/// O MP4 do trecho. `video` precisa começar num keyframe; `audio`, opcional, entra se o
/// codec for G.711, PCM ou AAC (os outros ficam de fora, e o vídeo sai sem som).
pub fn write_mp4(vinfo: &VideoTrackInfo, video: &[Mp4Sample], ainfo: Option<&AudioTrackInfo>, audio: &[Mp4Sample]) -> Result<Vec<u8>, String> {
    if !matches!(vinfo.codec, VideoCodec::H264 | VideoCodec::H265) {
        return Err(format!("vídeo {} não vai para MP4", vinfo.codec.as_str()));
    }
    let first_key = video.iter().position(|s| s.keyframe).ok_or("o trecho não tem keyframe")?;
    let video = &video[first_key..];
    let t0 = video[0].ms;

    // Os parâmetros: os do header, senão os de dentro do primeiro keyframe.
    let mut csd = vinfo.extradata.clone();
    if csd.is_empty() {
        csd = h26x::extract_inband_csd(video[0].data, vinfo.codec);
    }
    let config = match vinfo.codec {
        VideoCodec::H264 => avcc(&csd)?,
        _ => hvcc(&csd)?,
    };
    let (w, h) = match (vinfo.width, vinfo.height) {
        (w, h) if w > 0 && h > 0 => (w, h),
        _ => h26x::dimensions(vinfo.codec, &csd).unwrap_or((0, 0)),
    };

    // mdat: o vídeo e o som intercalados por tempo, cada sample um chunk (o som, um
    // chunk por sample da câmera).
    let audio_track = ainfo.and_then(|a| AudioOut::new(a, audio, t0));
    let mut mdat: Vec<u8> = Vec::new();
    let mut v_sizes = Vec::with_capacity(video.len());
    let mut v_offsets = Vec::with_capacity(video.len());
    let mut v_keys = Vec::new();
    let mut a_chunks: Vec<(u64, u32)> = Vec::new(); // (offset relativo, samples)
    let mut ai = 0usize;
    for (i, s) in video.iter().enumerate() {
        if let Some(a) = &audio_track {
            while ai < a.chunks.len() && a.chunks[ai].0 <= s.ms {
                a_chunks.push((mdat.len() as u64, a.chunks[ai].2));
                mdat.extend_from_slice(&a.chunks[ai].1);
                ai += 1;
            }
        }
        v_offsets.push(mdat.len() as u64);
        let before = mdat.len();
        for n in h26x::nals(s.data) {
            mdat.extend_from_slice(&(n.len() as u32).to_be_bytes());
            mdat.extend_from_slice(n);
        }
        v_sizes.push((mdat.len() - before) as u32);
        if s.keyframe {
            v_keys.push(i as u32 + 1);
        }
    }
    if let Some(a) = &audio_track {
        let fim = video.last().map(|s| s.ms).unwrap_or(t0) + 1000;
        while ai < a.chunks.len() && a.chunks[ai].0 <= fim {
            a_chunks.push((mdat.len() as u64, a.chunks[ai].2));
            mdat.extend_from_slice(&a.chunks[ai].1);
            ai += 1;
        }
    }

    // Duração de cada quadro: até o próximo; o último fica com a duração típica (a de
    // antes dele pode ser um buraco).
    let mut v_durs: Vec<u32> = video.windows(2).map(|p| ms_to(p[1].ms - p[0].ms, VIDEO_SCALE)).collect();
    let tipica = {
        let mut d = v_durs.clone();
        d.sort_unstable();
        d.get(d.len() / 2).copied().unwrap_or(ms_to(40, VIDEO_SCALE)).min(VIDEO_SCALE)
    };
    v_durs.push(tipica);
    let v_total: u64 = v_durs.iter().map(|&d| d as u64).sum();

    let ftyp = { let mut b = Vec::new(); b.extend_from_slice(b"isom"); b.extend_from_slice(&0x200u32.to_be_bytes()); for m in [b"isom", b"iso2", b"mp41"] { b.extend_from_slice(m); } boxed(b"ftyp", &b) };
    let mdat_large = mdat.len() as u64 + 8 > u32::MAX as u64;
    let mdat_head = if mdat_large { 16 } else { 8 };
    let data_start = ftyp.len() as u64 + mdat_head;

    let movie_ms = v_total * 1000 / VIDEO_SCALE as u64;
    let mut traks = Vec::new();
    traks.push(trak(
        1,
        movie_ms,
        Some((w, h)),
        VIDEO_SCALE,
        v_total,
        b"vide",
        &video_entry(vinfo.codec, w, h, &config),
        &stts_runs(&v_durs),
        Some(&v_keys),
        &Sizes::Each(v_sizes),
        &chunk_table(&v_offsets.iter().map(|&o| (o + data_start, 1)).collect::<Vec<_>>()),
    ));
    if let Some(a) = &audio_track {
        let total: u64 = a_chunks.iter().map(|c| c.1 as u64).sum();
        if total > 0 {
            let chunks: Vec<(u64, u32)> = a_chunks.iter().map(|&(o, n)| (o + data_start, n)).collect();
            let (stts, sizes) = match &a.kind {
                AudioKind::Pcm => (vec![(total as u32, 1u32)], Sizes::Fixed(2 * a.channels as u32, total as u32)),
                AudioKind::Aac(sz) => (vec![(total as u32, 1024u32)], Sizes::Each(sz.clone())),
            };
            let dur: u64 = stts.iter().map(|&(n, d)| n as u64 * d as u64).sum();
            traks.push(trak(2, dur * 1000 / a.rate as u64, None, a.rate, dur, b"soun", &a.entry, &stts, None, &sizes, &chunk_table(&chunks)));
        }
    }
    let next_id = traks.len() as u32 + 1;
    let mut moov_body = mvhd(movie_ms, next_id);
    for t in traks {
        moov_body.extend_from_slice(&t);
    }

    let mut out = Vec::with_capacity(ftyp.len() + mdat.len() + moov_body.len() + 32);
    out.extend_from_slice(&ftyp);
    if mdat_large {
        out.extend_from_slice(&1u32.to_be_bytes());
        out.extend_from_slice(b"mdat");
        out.extend_from_slice(&(mdat.len() as u64 + 16).to_be_bytes());
    } else {
        out.extend_from_slice(&(mdat.len() as u32 + 8).to_be_bytes());
        out.extend_from_slice(b"mdat");
    }
    out.extend_from_slice(&mdat);
    out.extend_from_slice(&boxed(b"moov", &moov_body));
    Ok(out)
}

/// Uma duração em ms na escala da trilha. Um buraco na gravação fica como está (o quadro
/// de antes parado na tela): encurtar tiraria o vídeo do compasso do som.
fn ms_to(ms: i64, scale: u32) -> u32 {
    (ms.clamp(1, 3_600_000) as u64 * scale as u64 / 1000) as u32
}

// ------------------------------------------------------------------ o som

enum AudioKind {
    Pcm,
    /// O tamanho de cada quadro AAC.
    Aac(Vec<u32>),
}

struct AudioOut {
    /// (instante, bytes, samples) de cada chunk, em ordem.
    chunks: Vec<(i64, Vec<u8>, u32)>,
    kind: AudioKind,
    rate: u32,
    channels: u16,
    entry: Vec<u8>,
}

impl AudioOut {
    fn new(a: &AudioTrackInfo, samples: &[Mp4Sample], t0: i64) -> Option<AudioOut> {
        let rate = if a.sample_rate > 0 { a.sample_rate } else { 8000 };
        let channels = a.channels.max(1) as u16;
        match a.codec {
            AudioCodec::G711A | AudioCodec::G711U | AudioCodec::Pcm => {
                let pcm = |d: &[u8]| -> Vec<u8> {
                    match a.codec {
                        AudioCodec::G711A => d.iter().flat_map(|&b| g711::alaw_to_linear(b).to_le_bytes()).collect(),
                        AudioCodec::G711U => d.iter().flat_map(|&b| g711::ulaw_to_linear(b).to_le_bytes()).collect(),
                        _ => d[..d.len() & !1].to_vec(),
                    }
                };
                let frame = 2 * channels as usize;
                let mut chunks = Vec::new();
                // Cada pedaço vai no seu instante, com folga de 100 ms: o que vem antes do
                // vídeo ou se sobrepõe ao anterior é cortado, e os buracos (o do começo e os
                // da câmera que deixa de mandar som) viram silêncio.
                let tolerance = rate as i64 / 10;
                let mut pos: i64 = 0;
                for s in samples {
                    let mut d = pcm(s.data);
                    let at = (s.ms - t0) * rate as i64 / 1000;
                    if at < pos - tolerance || at < 0 {
                        // Sobrepõe o que já foi (ou vem antes do vídeo): o pedaço repetido
                        // sai, senão o som se atrasa a cada emenda.
                        let cut = ((pos.max(0) - at) as usize * frame).min(d.len());
                        d.drain(..cut);
                    } else if at > pos + tolerance || (pos == 0 && at > 0) {
                        let gap = at - pos;
                        chunks.push((s.ms, vec![0u8; gap as usize * frame], gap as u32));
                        pos = at;
                    }
                    let n = (d.len() / frame) as u32;
                    if n == 0 {
                        continue;
                    }
                    pos += n as i64;
                    chunks.push((s.ms.max(t0), d, n));
                }
                let entry = sound_entry(b"sowt", channels, 16, rate, &[]);
                Some(AudioOut { chunks, kind: AudioKind::Pcm, rate, channels, entry })
            }
            AudioCodec::Aac if !a.extradata.is_empty() => {
                let mut chunks = Vec::new();
                let mut sizes = Vec::new();
                for s in samples.iter().filter(|s| s.ms >= t0 && !s.data.is_empty()) {
                    sizes.push(s.data.len() as u32);
                    chunks.push((s.ms, s.data.to_vec(), 1));
                }
                let entry = sound_entry(b"mp4a", channels, 16, rate, &esds(&a.extradata));
                Some(AudioOut { chunks, kind: AudioKind::Aac(sizes), rate, channels, entry })
            }
            _ => None,
        }
    }
}

fn sound_entry(fourcc: &[u8; 4], channels: u16, bits: u16, rate: u32, extra: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; 6];
    b.extend_from_slice(&1u16.to_be_bytes()); // data_reference_index
    b.extend_from_slice(&[0u8; 8]);
    b.extend_from_slice(&channels.to_be_bytes());
    b.extend_from_slice(&bits.to_be_bytes());
    b.extend_from_slice(&[0u8; 4]);
    b.extend_from_slice(&(rate.min(65535) << 16).to_be_bytes());
    b.extend_from_slice(extra);
    boxed(fourcc, &b)
}

fn esds(asc: &[u8]) -> Vec<u8> {
    let desc = |tag: u8, body: &[u8]| -> Vec<u8> {
        let mut v = vec![tag, 0x80, 0x80, 0x80, body.len() as u8];
        v.extend_from_slice(body);
        v
    };
    let dsi = desc(0x05, asc);
    let mut dcd = vec![0x40, 0x15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    dcd.extend_from_slice(&dsi);
    let dcd = desc(0x04, &dcd);
    let mut es = vec![0, 1, 0];
    es.extend_from_slice(&dcd);
    es.extend_from_slice(&desc(0x06, &[2]));
    let mut b = vec![0u8; 4];
    b.extend_from_slice(&desc(0x03, &es));
    boxed(b"esds", &b)
}

// ------------------------------------------------------------------ o vídeo

fn avcc(csd: &[u8]) -> Result<Vec<u8>, String> {
    let mut sps = Vec::new();
    let mut pps = Vec::new();
    for n in h26x::nals(csd) {
        match h26x::h264_type(n) {
            7 => sps.push(n),
            8 => pps.push(n),
            _ => {}
        }
    }
    let first = *sps.first().ok_or("o vídeo não tem SPS")?;
    if first.len() < 4 || pps.is_empty() {
        return Err("os parâmetros do H.264 estão incompletos".into());
    }
    let mut b = vec![1, first[1], first[2], first[3], 0xFF, 0xE0 | sps.len() as u8];
    for s in &sps {
        b.extend_from_slice(&(s.len() as u16).to_be_bytes());
        b.extend_from_slice(s);
    }
    b.push(pps.len() as u8);
    for p in &pps {
        b.extend_from_slice(&(p.len() as u16).to_be_bytes());
        b.extend_from_slice(p);
    }
    Ok(boxed(b"avcC", &b))
}

fn hvcc(csd: &[u8]) -> Result<Vec<u8>, String> {
    let mut arrays: Vec<(u8, Vec<&[u8]>)> = vec![(32, Vec::new()), (33, Vec::new()), (34, Vec::new())];
    for n in h26x::nals(csd) {
        let t = h26x::h265_type(n);
        if let Some(a) = arrays.iter_mut().find(|a| a.0 == t) {
            a.1.push(n);
        }
    }
    if arrays.iter().any(|a| a.1.is_empty()) {
        return Err("os parâmetros do H.265 estão incompletos".into());
    }
    // O profile_tier_level vem logo no começo do SPS: cabeçalho (2), 1 byte de ids, e
    // então 12 bytes (espaço/tier/perfil, 4 de compatibilidade, 6 de restrições, nível).
    let sps = h26x::unescape_rbsp(arrays[1].1[0]);
    if sps.len() < 15 {
        return Err("SPS do H.265 curto demais".into());
    }
    let ptl = &sps[3..15];
    let nested = sps[2] & 1;
    let mut b = vec![1];
    b.extend_from_slice(ptl);
    b.extend_from_slice(&[0xF0, 0x00, 0xFC, 0xFD, 0xF8, 0xF8, 0, 0]);
    b.push((1 << 3) | (nested << 2) | 3);
    b.push(arrays.len() as u8);
    for (t, nals) in &arrays {
        b.push(0x80 | t);
        b.extend_from_slice(&(nals.len() as u16).to_be_bytes());
        for n in nals {
            b.extend_from_slice(&(n.len() as u16).to_be_bytes());
            b.extend_from_slice(n);
        }
    }
    Ok(boxed(b"hvcC", &b))
}

fn video_entry(codec: VideoCodec, w: u16, h: u16, config: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; 6];
    b.extend_from_slice(&1u16.to_be_bytes());
    b.extend_from_slice(&[0u8; 16]);
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&0x0048_0000u32.to_be_bytes());
    b.extend_from_slice(&0x0048_0000u32.to_be_bytes());
    b.extend_from_slice(&[0u8; 4]);
    b.extend_from_slice(&1u16.to_be_bytes());
    b.extend_from_slice(&[0u8; 32]);
    b.extend_from_slice(&0x0018u16.to_be_bytes());
    b.extend_from_slice(&0xFFFFu16.to_be_bytes());
    b.extend_from_slice(config);
    boxed(if codec == VideoCodec::H264 { b"avc1" } else { b"hvc1" }, &b)
}

// ---------------------------------------------------------------- as caixas

fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(body.len() + 8);
    b.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
    b.extend_from_slice(kind);
    b.extend_from_slice(body);
    b
}

fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(body.len() + 4);
    b.extend_from_slice(&(((version as u32) << 24) | flags).to_be_bytes());
    b.extend_from_slice(body);
    boxed(kind, &b)
}

const MATRIX: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

fn mvhd(duration_ms: u64, next_id: u32) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&[0u8; 8]);
    b.extend_from_slice(&1000u32.to_be_bytes());
    b.extend_from_slice(&(duration_ms.min(u32::MAX as u64) as u32).to_be_bytes());
    b.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    b.extend_from_slice(&0x0100u16.to_be_bytes());
    b.extend_from_slice(&[0u8; 10]);
    for m in MATRIX {
        b.extend_from_slice(&m.to_be_bytes());
    }
    b.extend_from_slice(&[0u8; 24]);
    b.extend_from_slice(&next_id.to_be_bytes());
    full(b"mvhd", 0, 0, &b)
}

enum Sizes {
    Fixed(u32, u32),
    Each(Vec<u32>),
}

/// O stco (ou co64) e o stsc de chunks (offset absoluto, samples).
fn chunk_table(chunks: &[(u64, u32)]) -> (Vec<u8>, Vec<u8>) {
    let large = chunks.last().map(|c| c.0 > u32::MAX as u64).unwrap_or(false);
    let mut co = (chunks.len() as u32).to_be_bytes().to_vec();
    for &(o, _) in chunks {
        if large {
            co.extend_from_slice(&o.to_be_bytes());
        } else {
            co.extend_from_slice(&(o as u32).to_be_bytes());
        }
    }
    let co = full(if large { b"co64" } else { b"stco" }, 0, 0, &co);
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for (i, &(_, n)) in chunks.iter().enumerate() {
        if runs.last().map(|r| r.1) != Some(n) {
            runs.push((i as u32 + 1, n));
        }
    }
    let mut sc = (runs.len() as u32).to_be_bytes().to_vec();
    for (first, n) in runs {
        sc.extend_from_slice(&first.to_be_bytes());
        sc.extend_from_slice(&n.to_be_bytes());
        sc.extend_from_slice(&1u32.to_be_bytes());
    }
    (full(b"stsc", 0, 0, &sc), co)
}

fn stts_runs(durs: &[u32]) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &d in durs {
        match runs.last_mut() {
            Some(r) if r.1 == d => r.0 += 1,
            _ => runs.push((1, d)),
        }
    }
    runs
}

#[allow(clippy::too_many_arguments)]
fn trak(id: u32, movie_ms: u64, dims: Option<(u16, u16)>, scale: u32, duration: u64, handler: &[u8; 4], entry: &[u8], stts: &[(u32, u32)], keys: Option<&[u32]>, sizes: &Sizes, chunks: &(Vec<u8>, Vec<u8>)) -> Vec<u8> {
    // tkhd
    let mut t = Vec::new();
    t.extend_from_slice(&[0u8; 8]);
    t.extend_from_slice(&id.to_be_bytes());
    t.extend_from_slice(&[0u8; 4]);
    t.extend_from_slice(&(movie_ms.min(u32::MAX as u64) as u32).to_be_bytes());
    t.extend_from_slice(&[0u8; 8]);
    t.extend_from_slice(&0u16.to_be_bytes());
    t.extend_from_slice(&0u16.to_be_bytes());
    t.extend_from_slice(&(if dims.is_none() { 0x0100u16 } else { 0 }).to_be_bytes());
    t.extend_from_slice(&[0u8; 2]);
    for m in MATRIX {
        t.extend_from_slice(&m.to_be_bytes());
    }
    let (w, h) = dims.unwrap_or((0, 0));
    t.extend_from_slice(&((w as u32) << 16).to_be_bytes());
    t.extend_from_slice(&((h as u32) << 16).to_be_bytes());
    let tkhd = full(b"tkhd", 0, 3, &t);

    // mdhd e hdlr
    let mut m = Vec::new();
    m.extend_from_slice(&[0u8; 8]);
    m.extend_from_slice(&scale.to_be_bytes());
    m.extend_from_slice(&(duration.min(u32::MAX as u64) as u32).to_be_bytes());
    m.extend_from_slice(&0x55C4u16.to_be_bytes()); // "und"
    m.extend_from_slice(&[0u8; 2]);
    let mdhd = full(b"mdhd", 0, 0, &m);
    let mut hd = vec![0u8; 4];
    hd.extend_from_slice(handler);
    hd.extend_from_slice(&[0u8; 12]);
    hd.extend_from_slice(if dims.is_some() { b"Video\0" } else { b"Sound\0" });
    let hdlr = full(b"hdlr", 0, 0, &hd);

    // stbl
    let mut sd = 1u32.to_be_bytes().to_vec();
    sd.extend_from_slice(entry);
    let mut stbl = full(b"stsd", 0, 0, &sd);
    let mut st = (stts.len() as u32).to_be_bytes().to_vec();
    for &(n, d) in stts {
        st.extend_from_slice(&n.to_be_bytes());
        st.extend_from_slice(&d.to_be_bytes());
    }
    stbl.extend_from_slice(&full(b"stts", 0, 0, &st));
    if let Some(k) = keys {
        let mut ss = (k.len() as u32).to_be_bytes().to_vec();
        for &i in k {
            ss.extend_from_slice(&i.to_be_bytes());
        }
        stbl.extend_from_slice(&full(b"stss", 0, 0, &ss));
    }
    stbl.extend_from_slice(&chunks.0);
    let mut sz = Vec::new();
    match sizes {
        Sizes::Fixed(size, count) => {
            sz.extend_from_slice(&size.to_be_bytes());
            sz.extend_from_slice(&count.to_be_bytes());
        }
        Sizes::Each(v) => {
            sz.extend_from_slice(&0u32.to_be_bytes());
            sz.extend_from_slice(&(v.len() as u32).to_be_bytes());
            for s in v {
                sz.extend_from_slice(&s.to_be_bytes());
            }
        }
    }
    stbl.extend_from_slice(&full(b"stsz", 0, 0, &sz));
    stbl.extend_from_slice(&chunks.1);
    let stbl = boxed(b"stbl", &stbl);

    let media_header = if dims.is_some() { full(b"vmhd", 0, 1, &[0u8; 8]) } else { full(b"smhd", 0, 0, &[0u8; 4]) };
    let dref = full(b"dref", 0, 0, &[&1u32.to_be_bytes()[..], &full(b"url ", 0, 1, &[])].concat());
    let dinf = boxed(b"dinf", &dref);
    let minf = boxed(b"minf", &[media_header, dinf, stbl].concat());
    let mdia = boxed(b"mdia", &[mdhd, hdlr, minf].concat());
    boxed(b"trak", &[tkhd, mdia].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As caixas de um nível: (tipo, começo do corpo, fim).
    fn caixas(b: &[u8], mut i: usize, fim: usize) -> Vec<([u8; 4], usize, usize)> {
        let mut out = Vec::new();
        while i + 8 <= fim {
            let mut size = u32::from_be_bytes(b[i..i + 4].try_into().unwrap()) as usize;
            let kind: [u8; 4] = b[i + 4..i + 8].try_into().unwrap();
            let mut head = 8;
            if size == 1 {
                size = u64::from_be_bytes(b[i + 8..i + 16].try_into().unwrap()) as usize;
                head = 16;
            }
            assert!(size >= head && i + size <= fim, "caixa {:?} fora do pai", std::str::from_utf8(&kind));
            out.push((kind, i + head, i + size));
            i += size;
        }
        assert_eq!(i, fim, "sobra no fim do pai");
        out
    }

    fn achar(b: &[u8], caminho: &[&[u8; 4]]) -> Vec<(usize, usize)> {
        let mut nivel = vec![(0usize, b.len())];
        for (k, nome) in caminho.iter().enumerate() {
            let mut prox = Vec::new();
            for (a, z) in nivel {
                for (t, ini, fim) in caixas(b, a, z) {
                    if &t == *nome {
                        // stsd e as entradas de amostra têm cabeçalhos antes dos filhos.
                        let pula = match &t {
                            b"stsd" => 8,
                            b"avc1" | b"hvc1" => 78,
                            _ => 0,
                        };
                        let _ = k;
                        prox.push((ini + pula, fim));
                    }
                }
            }
            nivel = prox;
        }
        nivel
    }

    fn u32_em(b: &[u8], i: usize) -> u32 {
        u32::from_be_bytes(b[i..i + 4].try_into().unwrap())
    }

    fn quadro(chave: bool, n: u8) -> Vec<u8> {
        let mut v = Vec::new();
        if chave {
            v.extend_from_slice(&[0, 0, 0, 1, 0x67, 0x42, 0xC0, 0x1E, 0x8C, 0x8D]);
            v.extend_from_slice(&[0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80]);
            v.extend_from_slice(&[0, 0, 0, 1, 0x65, n, n, n]);
        } else {
            v.extend_from_slice(&[0, 0, 0, 1, 0x41, n, n]);
        }
        v
    }

    #[test]
    fn h264_com_som_g711() {
        let vinfo = VideoTrackInfo { codec: VideoCodec::H264, timescale: 90000, width: 640, height: 480, extradata: Vec::new() };
        // Um P antes do primeiro keyframe some; 3 quadros a 40 ms.
        let q: Vec<Vec<u8>> = vec![quadro(false, 9), quadro(true, 1), quadro(false, 2), quadro(false, 3)];
        let video: Vec<Mp4Sample> = q.iter().enumerate().map(|(i, d)| Mp4Sample { ms: 960 + i as i64 * 40, keyframe: i == 1, data: d }).collect();
        let ainfo = AudioTrackInfo { codec: AudioCodec::G711A, sample_rate: 8000, channels: 1, ..Default::default() };
        // 20 ms (160 samples) a cada pedaço, começando 20 ms antes do vídeo.
        let pedacos: Vec<Vec<u8>> = (0..8).map(|_| vec![0xD5u8; 160]).collect();
        let audio: Vec<Mp4Sample> = pedacos.iter().enumerate().map(|(i, d)| Mp4Sample { ms: 980 + i as i64 * 20, keyframe: false, data: d }).collect();
        let mp4 = write_mp4(&vinfo, &video, Some(&ainfo), &audio).unwrap();

        let topo: Vec<[u8; 4]> = caixas(&mp4, 0, mp4.len()).iter().map(|c| c.0).collect();
        assert_eq!(topo, [*b"ftyp", *b"mdat", *b"moov"]);
        let traks = achar(&mp4, &[b"moov", b"trak"]);
        assert_eq!(traks.len(), 2);

        // O vídeo: 3 samples, o primeiro keyframe, com o avcC do SPS/PPS in-band.
        let avcc = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsd", b"avc1", b"avcC"]);
        assert_eq!(avcc.len(), 1);
        assert_eq!(&mp4[avcc[0].0..avcc[0].0 + 4], &[1, 0x42, 0xC0, 0x1E]);
        let stsz = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsz"]);
        assert_eq!(u32_em(&mp4, stsz[0].0 + 8), 3);
        let stco = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stco"]);
        // O primeiro sample do vídeo começa com o tamanho do SPS (6) e o NAL 0x67.
        let off = u32_em(&mp4, stco[0].0 + 8) as usize;
        assert_eq!(&mp4[off..off + 5], &[0, 0, 0, 6, 0x67]);
        let stss = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stss"]);
        assert_eq!((u32_em(&mp4, stss[0].0 + 4), u32_em(&mp4, stss[0].0 + 8)), (1, 1));

        // O som: começa junto do vídeo (os 20 ms de antes cortados), em PCM 16 bits.
        let a_stsz = stsz[1].0;
        assert_eq!(u32_em(&mp4, a_stsz + 4), 2, "PCM mono: 2 bytes por sample");
        assert_eq!(u32_em(&mp4, a_stsz + 8), 7 * 160, "o primeiro pedaço era todo antes do vídeo");
        let a_off = u32_em(&mp4, stco[1].0 + 8) as usize;
        let pcm = i16::from_le_bytes([mp4[a_off], mp4[a_off + 1]]);
        assert_eq!(pcm, g711::alaw_to_linear(0xD5));
    }

    #[test]
    fn som_que_comeca_depois_ganha_silencio() {
        let vinfo = VideoTrackInfo { codec: VideoCodec::H264, timescale: 90000, width: 0, height: 0, extradata: Vec::new() };
        let q = quadro(true, 1);
        let video = [Mp4Sample { ms: 1000, keyframe: true, data: &q }, Mp4Sample { ms: 1500, keyframe: false, data: &q }];
        let ainfo = AudioTrackInfo { codec: AudioCodec::G711U, sample_rate: 8000, channels: 1, ..Default::default() };
        let d = vec![0xFFu8; 80];
        let audio = [Mp4Sample { ms: 1100, keyframe: false, data: &d }];
        let mp4 = write_mp4(&vinfo, &video, Some(&ainfo), &audio).unwrap();
        let stsz = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsz"]);
        assert_eq!(u32_em(&mp4, stsz[1].0 + 8), 800 + 80, "100 ms de silêncio na frente");
    }

    #[test]
    fn buraco_no_som_vira_silencio() {
        let vinfo = VideoTrackInfo { codec: VideoCodec::H264, ..Default::default() };
        let q = quadro(true, 1);
        let video = [Mp4Sample { ms: 1000, keyframe: true, data: &q }, Mp4Sample { ms: 3000, keyframe: false, data: &q }];
        let ainfo = AudioTrackInfo { codec: AudioCodec::G711A, sample_rate: 8000, channels: 1, ..Default::default() };
        let d = vec![0xD5u8; 800];
        // 100 ms em 1000, e o próximo só em 2000: 900 ms de buraco.
        let audio = [Mp4Sample { ms: 1000, keyframe: false, data: &d }, Mp4Sample { ms: 2000, keyframe: false, data: &d }];
        let mp4 = write_mp4(&vinfo, &video, Some(&ainfo), &audio).unwrap();
        let stsz = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsz"]);
        assert_eq!(u32_em(&mp4, stsz[1].0 + 8), 800 + 7200 + 800);
    }

    #[test]
    fn buraco_no_video_mantem_o_tempo() {
        let vinfo = VideoTrackInfo { codec: VideoCodec::H264, ..Default::default() };
        let q = quadro(true, 1);
        // 18 s sem gravação entre o segundo e o terceiro quadro.
        let video = [Mp4Sample { ms: 0, keyframe: true, data: &q }, Mp4Sample { ms: 40, keyframe: false, data: &q }, Mp4Sample { ms: 18_040, keyframe: true, data: &q }];
        let mp4 = write_mp4(&vinfo, &video, None, &[]).unwrap();
        let mdhd = achar(&mp4, &[b"moov", b"trak", b"mdia", b"mdhd"]);
        let dur = u32_em(&mp4, mdhd[0].0 + 16) as u64;
        assert_eq!(dur, (40 + 18_000 + 1000) * VIDEO_SCALE as u64 / 1000, "o último fica com a típica, no máximo 1 s");
    }

    #[test]
    fn sobreposicao_no_som_e_cortada() {
        let vinfo = VideoTrackInfo { codec: VideoCodec::H264, ..Default::default() };
        let q = quadro(true, 1);
        let video = [Mp4Sample { ms: 1000, keyframe: true, data: &q }, Mp4Sample { ms: 2000, keyframe: false, data: &q }];
        let ainfo = AudioTrackInfo { codec: AudioCodec::G711A, sample_rate: 8000, channels: 1, ..Default::default() };
        let d = vec![0xD5u8; 4000];
        // 500 ms a partir de 1000, e o próximo diz começar em 1200: 300 ms repetidos.
        let audio = [Mp4Sample { ms: 1000, keyframe: false, data: &d }, Mp4Sample { ms: 1200, keyframe: false, data: &d }];
        let mp4 = write_mp4(&vinfo, &video, Some(&ainfo), &audio).unwrap();
        let stsz = achar(&mp4, &[b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsz"]);
        assert_eq!(u32_em(&mp4, stsz[1].0 + 8), 4000 + 1600, "vai até 1200 + 500 ms");
    }

    #[test]
    fn sem_keyframe_ou_codec_errado_recusa() {
        let vinfo = VideoTrackInfo { codec: VideoCodec::H264, ..Default::default() };
        let q = quadro(false, 1);
        assert!(write_mp4(&vinfo, &[Mp4Sample { ms: 1, keyframe: false, data: &q }], None, &[]).is_err());
        let mj = VideoTrackInfo { codec: VideoCodec::Mjpeg, ..Default::default() };
        assert!(write_mp4(&mj, &[], None, &[]).is_err());
    }
}
