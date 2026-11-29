// O decodificador de vídeo do player: o FFmpeg no desktop, o MediaCodec no Android.
//
// No Android não há FFmpeg (o APK não leva as bibliotecas), e o aparelho tem o que é
// preciso: o MediaCodec chega ao decodificador de hardware E ao de software do sistema
// (`c2.android.*`), que o decodificador do navegador não alcança. Os ajustes que importam:
//
// - configurar com o tamanho REAL, lido do SPS: o MediaCodec do Android novo é estrito
//   ("Released state") e um decodificador que adivinha 1280x720 passa a ESCALAR todo
//   quadro para dentro dela (2560x1440 entra e sai 1280x720, sem erro nenhum);
// - se o aparelho recusar esse tamanho, tentar 1920x1080 e deixar o fluxo dizer o resto;
// - o tamanho VISÍVEL do SPS (com o corte: 1080 é codificado 1088 ou 1104), que é o que o
//   hardware da Qualcomm aceita no start;
// - `max-input-size` do tamanho do quadro (mínimo 2 MB), só no software: o keyframe tem de
//   caber no buffer de entrada; o hardware da Qualcomm dimensiona o dele e recusa o maior;
// - o hardware que falha antes do primeiro quadro vai direto para o SOFTWARE do sistema; e
//   da segunda falha na sessão em diante também, e isso fica lembrado para o mesmo formato;
// - quadro menor que o anunciado também é motivo para tentar o software;
// - a saída é YUV flexível NOS BUFFERS do codec, sem superfície (a superfície deixava o
//   decodificador da Qualcomm escolher um formato próprio ilegível); o arranjo (NV12, I420,
//   o NV12 alinhado da Qualcomm, o passo, a fatia e o corte) vem do formato de saída, e o
//   quadro é reduzido para no máximo 1280 no lado maior (a tela do aparelho não mostra mais).

use vms_core::media::VideoTrackInfo;

/// Um quadro pronto: BGRA e o instante de parede dele.
pub struct Quadro {
    pub bgra: Vec<u8>,
    pub largura: u32,
    pub altura: u32,
    pub ms: i64,
}

/// Por que um sample não deu quadro.
pub enum Falha {
    /// O trecho (ou o decodificador) falhou: reabrir e seguir do próximo keyframe.
    Trecho(String),
    /// O motor não serve para este fluxo (entregou menos que o anunciado): ir direto para o
    /// software, se houver.
    Motor(String),
}

impl Falha {
    pub fn texto(&self) -> &str {
        match self {
            Falha::Trecho(m) | Falha::Motor(m) => m,
        }
    }
}

pub trait Decodificador {
    /// Um sample (access unit Annex-B) e o instante de parede dele. Devolve o quadro mais
    /// novo que saiu, com o instante DELE: o MediaCodec devolve com alguns samples de
    /// atraso, e supor que saiu o que acabou de entrar adiantaria o relógio.
    fn alimentar(&mut self, dados: &[u8], ms: i64) -> Result<Option<Quadro>, Falha>;
    /// Para a tela: "(sw)" quando é o decodificador de software.
    fn software(&self) -> bool;
}

/// Abre o decodificador do formato. `software`: o de software do sistema (no desktop, o
/// FFmpeg já é software e isto não muda nada).
pub fn abrir(v: &VideoTrackInfo, software: bool) -> Result<Box<dyn Decodificador>, String> {
    plataforma::abrir(v, software || precisa_software(v))
}

/// Existe um decodificador de software para tentar quando o de hardware falha?
pub fn tem_software() -> bool {
    cfg!(target_os = "android")
}

fn chave(v: &VideoTrackInfo) -> String {
    format!("{:?}|{}x{}", v.codec, v.width, v.height)
}

fn lembrados() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
    static L: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    L.get_or_init(Default::default)
}

/// O hardware já falhou neste formato neste aparelho: as próximas aberturas começam no
/// software, sem repetir a sequência de erros (vale para o app todo, como no player.js).
pub fn marcar_software(v: &VideoTrackInfo) {
    if let Ok(mut l) = lembrados().lock() {
        l.insert(chave(v));
    }
}

fn precisa_software(v: &VideoTrackInfo) -> bool {
    lembrados().lock().is_ok_and(|l| l.contains(&chave(v)))
}

// ------------------------------------------------------------- a latência do H.264

/// O decodificador de software do Android (`c2.android.avc`) segura quadros para reordenar
/// conforme o nível do SPS, quando o SPS não diz quantos quadros saem fora de ordem: na câmera
/// Isis (Main 5.1, 1080p), 16 quadros, ~1,6 s de atraso na tela, e o `low-latency` não muda
/// isso. Câmera com `pic_order_cnt_type` 2 nunca reordena (a ordem de saída é a de
/// decodificação), e aí o SPS é reescrito dizendo `max_num_reorder_frames = 0`. Com outro
/// tipo pode haver quadro B, e o SPS fica como veio.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub mod latencia {
    const PERFIS_ALTOS: [u32; 13] = [100, 110, 122, 244, 44, 83, 86, 118, 128, 138, 139, 134, 135];

    struct Le<'a> {
        d: &'a [u8],
        p: usize,
    }

    impl Le<'_> {
        fn bit(&mut self) -> Option<u32> {
            let b = *self.d.get(self.p >> 3)?;
            self.p += 1;
            Some(((b >> (7 - ((self.p - 1) & 7))) & 1) as u32)
        }
        fn bits(&mut self, n: u32) -> Option<u32> {
            let mut a = 0u32;
            for _ in 0..n {
                a = (a << 1) | self.bit()?;
            }
            Some(a)
        }
        fn ue(&mut self) -> Option<u32> {
            let mut z = 0;
            while self.bit()? == 0 {
                z += 1;
                if z > 31 {
                    return None;
                }
            }
            Some(((1u64 << z) - 1 + self.bits(z)? as u64) as u32)
        }
        fn se(&mut self) -> Option<i32> {
            let k = self.ue()?;
            Some(if k & 1 == 1 { k.div_ceil(2) as i32 } else { -((k / 2) as i32) })
        }
    }

    #[derive(Default)]
    struct Escreve {
        d: Vec<u8>,
        n: usize,
    }

    impl Escreve {
        fn bit(&mut self, b: u32) {
            if self.n % 8 == 0 {
                self.d.push(0);
            }
            if b & 1 == 1 {
                let i = self.d.len() - 1;
                self.d[i] |= 0x80 >> (self.n % 8);
            }
            self.n += 1;
        }
        fn ue(&mut self, v: u32) {
            let x = v as u64 + 1;
            let tam = 64 - x.leading_zeros();
            for _ in 1..tam {
                self.bit(0);
            }
            for i in (0..tam).rev() {
                self.bit((x >> i) as u32);
            }
        }
    }

    fn hrd(r: &mut Le) -> Option<()> {
        let n = r.ue()?;
        if n > 31 {
            return None;
        }
        r.bits(8)?;
        for _ in 0..=n {
            r.ue()?;
            r.ue()?;
            r.bit()?;
        }
        r.bits(20)?;
        Some(())
    }

    /// O RBSP do SPS (sem o byte de cabeçalho do NAL) reescrito, ou `None` se não precisa
    /// (ou não se lê).
    fn reescrever(rbsp: &[u8]) -> Option<Vec<u8>> {
        let mut r = Le { d: rbsp, p: 0 };
        let perfil = r.bits(8)?;
        r.bits(16)?;
        r.ue()?;
        if PERFIS_ALTOS.contains(&perfil) {
            let cor = r.ue()?;
            if cor == 3 {
                r.bit()?;
            }
            r.ue()?;
            r.ue()?;
            r.bit()?;
            if r.bit()? == 1 {
                for i in 0..(if cor == 3 { 12 } else { 8 }) {
                    if r.bit()? == 1 {
                        let (mut ultimo, mut proximo) = (8i32, 8i32);
                        for _ in 0..(if i < 6 { 16 } else { 64 }) {
                            if proximo != 0 {
                                proximo = (ultimo + r.se()? + 256) % 256;
                            }
                            if proximo != 0 {
                                ultimo = proximo;
                            }
                        }
                    }
                }
            }
        }
        r.ue()?; // log2_max_frame_num_minus4
        if r.ue()? != 2 {
            return None; // pode haver quadro B
        }
        let refs = r.ue()?;
        r.bit()?;
        r.ue()?;
        r.ue()?;
        if r.bit()? == 0 {
            r.bit()?;
        }
        r.bit()?;
        if r.bit()? == 1 {
            for _ in 0..4 {
                r.ue()?;
            }
        }
        let antes_vui = r.p;
        if r.bit()? == 0 {
            return Some(montar(rbsp, antes_vui, true, refs));
        }
        if r.bit()? == 1 && r.bits(8)? == 255 {
            r.bits(32)?;
        }
        if r.bit()? == 1 {
            r.bit()?;
        }
        if r.bit()? == 1 {
            r.bits(4)?;
            if r.bit()? == 1 {
                r.bits(24)?;
            }
        }
        if r.bit()? == 1 {
            r.ue()?;
            r.ue()?;
        }
        if r.bit()? == 1 {
            r.bits(32)?;
            r.bits(32)?;
            r.bit()?;
        }
        let nal = r.bit()?;
        if nal == 1 {
            hrd(&mut r)?;
        }
        let vcl = r.bit()?;
        if vcl == 1 {
            hrd(&mut r)?;
        }
        if nal == 1 || vcl == 1 {
            r.bit()?;
        }
        r.bit()?; // pic_struct_present_flag
        let antes_restricao = r.p;
        if r.bit()? == 1 {
            r.bit()?;
            for _ in 0..4 {
                r.ue()?;
            }
            if r.ue()? == 0 {
                return None; // já diz que não reordena
            }
        }
        Some(montar(rbsp, antes_restricao, false, refs))
    }

    /// Os bits até `ate`, a VUI (se não havia) e a `bitstream_restriction` sem reordenação.
    fn montar(rbsp: &[u8], ate: usize, vui_nova: bool, refs: u32) -> Vec<u8> {
        let mut w = Escreve::default();
        let mut r = Le { d: rbsp, p: 0 };
        for _ in 0..ate {
            w.bit(r.bit().unwrap_or(0));
        }
        if vui_nova {
            w.bit(1);
            // aspecto, overscan, sinal de vídeo, local do croma, tempo, HRD NAL e VCL, pic_struct
            for _ in 0..8 {
                w.bit(0);
            }
        }
        w.bit(1); // bitstream_restriction_flag
        w.bit(1); // motion_vectors_over_pic_boundaries_flag
        w.ue(2); // max_bytes_per_pic_denom
        w.ue(1); // max_bits_per_mb_denom
        w.ue(16); // log2_max_mv_length_horizontal
        w.ue(16); // log2_max_mv_length_vertical
        w.ue(0); // max_num_reorder_frames
        w.ue(refs.max(1)); // max_dec_frame_buffering
        w.bit(1); // rbsp_stop_one_bit
        while w.n % 8 != 0 {
            w.bit(0);
        }
        w.d
    }

    fn sem_prevencao(n: &[u8]) -> Vec<u8> {
        let mut o = Vec::with_capacity(n.len());
        let mut zeros = 0;
        for &b in n {
            if zeros >= 2 && b == 3 {
                zeros = 0;
                continue;
            }
            o.push(b);
            zeros = if b == 0 { zeros + 1 } else { 0 };
        }
        o
    }

    fn com_prevencao(n: &[u8]) -> Vec<u8> {
        let mut o = Vec::with_capacity(n.len() + 4);
        let mut zeros = 0;
        for &b in n {
            if zeros >= 2 && b <= 3 {
                o.push(3);
                zeros = 0;
            }
            o.push(b);
            zeros = if b == 0 { zeros + 1 } else { 0 };
        }
        o
    }

    /// Um trecho Annex-B (o csd ou um AU) com o SPS reescrito; `None` se não tem SPS ou não
    /// precisa. Para no primeiro slice: o resto é imagem.
    pub fn sem_reordenar(d: &[u8]) -> Option<Vec<u8>> {
        let mut inicios = Vec::new();
        let mut i = 0;
        while i + 2 < d.len() {
            if d[i] == 0 && d[i + 1] == 0 && d[i + 2] == 1 {
                inicios.push(i + 3);
                let tipo = d.get(i + 3).map_or(0, |b| b & 0x1F);
                if tipo == 1 || tipo == 5 {
                    break;
                }
                i += 3;
            } else {
                i += 1;
            }
        }
        for (k, &ini) in inicios.iter().enumerate() {
            if d.get(ini).map(|b| b & 0x1F) != Some(7) {
                continue;
            }
            let prox = inicios.get(k + 1).map_or(d.len(), |&p| p - 3);
            let mut fim = prox;
            while fim > ini + 1 && d[fim - 1] == 0 {
                fim -= 1;
            }
            let novo = reescrever(&sem_prevencao(&d[ini + 1..fim]))?;
            let mut o = Vec::with_capacity(d.len() + 8);
            o.extend_from_slice(&d[..=ini]);
            o.extend(com_prevencao(&novo));
            o.extend_from_slice(&d[fim..]);
            return Some(o);
        }
        None
    }

    #[cfg(test)]
    mod testes {
        use super::sem_reordenar;

        /// O csd da câmera Isis (Main 5.1, 1920x1080 codificado 1104, POC tipo 2, VUI só com
        /// o tempo), visto no logcat do Motorola.
        const ISIS: [u8; 33] = [
            0, 0, 0, 1, 0x27, 0x4d, 0, 0x33, 0x9d, 0xa8, 0x1e, 0, 0x8b, 0xf8, 0xd8, 0x40, 0, 0, 3, 0, 0x40, 0, 0, 5, 0x21, 0, 0, 0, 1, 0x28, 0xce,
            0x3c, 0x80,
        ];

        #[test]
        fn isis_passa_a_nao_reordenar() {
            let novo = sem_reordenar(&ISIS).expect("POC tipo 2 sem restrição: reescreve");
            // O começo e o PPS ficam iguais.
            assert_eq!(&novo[..8], &ISIS[..8]);
            assert!(novo.ends_with(&[0, 0, 0, 1, 0x28, 0xce, 0x3c, 0x80]));
            // Relido, já diz que não reordena: nada a mudar (a VUI foi lida até o fim).
            assert!(sem_reordenar(&novo).is_none());
        }

        #[test]
        fn sem_vui_ganha_uma() {
            // Baseline, 640x480 (40x30 MBs), POC tipo 2, um quadro de referência, sem VUI.
            // bits: perfil 66, restrições, nível 30, sps_id 0, frame_num 0, POC 2, refs 1,
            // gaps 0, 39, 29, frame_mbs_only 1, direct_8x8 1, sem corte, sem VUI.
            let mut w = super::Escreve::default();
            for b in [66u32, 0, 30] {
                for i in (0..8).rev() {
                    w.bit(b >> i);
                }
            }
            for v in [0, 0, 2, 1] {
                w.ue(v);
            }
            w.bit(0);
            w.ue(39);
            w.ue(29);
            for b in [1, 1, 0, 0, 1] {
                w.bit(b);
            }
            while w.n % 8 != 0 {
                w.bit(0);
            }
            let mut au = vec![0, 0, 0, 1, 0x67];
            au.extend(&w.d);
            au.extend([0, 0, 0, 1, 0x65, 0x88]);
            let novo = sem_reordenar(&au).expect("reescreve");
            assert!(novo.ends_with(&[0, 0, 0, 1, 0x65, 0x88]), "o slice fica como veio");
            assert!(sem_reordenar(&novo).is_none());
        }

        #[test]
        fn poc_que_reordena_fica_como_veio() {
            // O mesmo SPS da Isis com POC tipo 0 não se mexe: pode haver quadro B.
            let mut w = super::Escreve::default();
            for b in [77u32, 0, 40] {
                for i in (0..8).rev() {
                    w.bit(b >> i);
                }
            }
            for v in [0, 0, 0, 4, 1] {
                w.ue(v);
            }
            w.bit(1);
            let au: Vec<u8> = [vec![0, 0, 1, 0x67], w.d].concat();
            assert!(sem_reordenar(&au).is_none());
        }
    }
}

// ------------------------------------------------------------------- o desktop

#[cfg(not(target_os = "android"))]
mod plataforma {
    use std::sync::Arc;

    use vms_core::ffmpeg::{Decoder, Ffmpeg, PixelFormat};
    use vms_core::media::VideoTrackInfo;

    use super::{Decodificador, Falha, Quadro};

    /// O FFmpeg: ao lado do executável (o app publicado leva as DLLs), ou, no
    /// desenvolvimento, as do servidor neste repositório.
    fn ffmpeg() -> Option<Arc<Ffmpeg>> {
        static F: std::sync::OnceLock<Option<Arc<Ffmpeg>>> = std::sync::OnceLock::new();
        F.get_or_init(|| {
            let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../server/runtime");
            Ffmpeg::load(None).or_else(|| Ffmpeg::load(Some(&dev))).map(Arc::new)
        })
        .clone()
    }

    struct Ff(Decoder);

    impl Decodificador for Ff {
        fn alimentar(&mut self, dados: &[u8], ms: i64) -> Result<Option<Quadro>, Falha> {
            Ok(self.0.feed(dados).map(|i| Quadro { largura: i.width as u32, altura: i.height as u32, bgra: i.pixels, ms }))
        }

        fn software(&self) -> bool {
            false
        }
    }

    pub fn abrir(v: &VideoTrackInfo, _software: bool) -> Result<Box<dyn Decodificador>, String> {
        let ff = ffmpeg().ok_or("sem as DLLs do FFmpeg (avcodec, avutil, swscale) ao lado do executável")?;
        let d = Decoder::open_as(ff, v.codec, &v.extradata, 8192, 8192, PixelFormat::Bgra).ok_or("o FFmpeg não abriu este codec")?;
        Ok(Box::new(Ff(d)))
    }
}

// ------------------------------------------------------------------- o Android

#[cfg(target_os = "android")]
mod plataforma {
    use std::time::{Duration, Instant};

    use ndk::media::media_codec::{DequeuedInputBufferResult, DequeuedOutputBufferInfoResult, MediaCodec, MediaCodecDirection};
    use ndk::media::media_format::MediaFormat;
    use vms_core::media::{VideoCodec, VideoTrackInfo};

    use super::{Decodificador, Falha, Quadro};

    /// Maior lado do quadro entregue à tela (basta para a tela do celular).
    const MAX_LADO: usize = 1280;
    /// Quanto esperar por um buffer de entrada livre antes de dizer que o codec emperrou.
    const ESPERA_ENTRADA: Duration = Duration::from_millis(500);

    /// Os decodificadores de software do sistema (AOSP), pelo nome.
    fn nomes_software(mime: &str) -> &'static [&'static str] {
        match mime {
            "video/avc" => &["c2.android.avc.decoder", "OMX.google.h264.decoder"],
            "video/hevc" => &["c2.android.hevc.decoder", "OMX.google.hevc.decoder"],
            _ => &[],
        }
    }

    /// Ainda sem codec: ele nasce no primeiro keyframe, quando o tamanho real (do SPS) é
    /// conhecido mesmo sem `extradata` (parameter sets dentro do vídeo).
    struct Adiado {
        v: VideoTrackInfo,
        mime: &'static str,
        software: bool,
        mc: Option<Mc>,
        /// O codec atual já entregou quadro (falha depois disso é do trecho, não do motor).
        entregou: bool,
    }

    /// `COLOR_FormatYUV420Flexible`: o pedido; o decodificador diz no formato de saída o
    /// arranjo que de fato usa.
    const COR_FLEX: i32 = 0x7F42_0888;
    /// O NV12 da Qualcomm (venus): linhas alinhadas a 128 e o plano de cor depois de uma
    /// altura alinhada a 32.
    const QCOM_NV12_32M: i32 = 0x7FA3_0C04;

    /// Um plano do quadro no buffer: onde começa, quanto anda uma linha e quanto anda um
    /// pixel (2 na cor intercalada do NV12).
    #[derive(Clone, Copy)]
    struct Plano {
        ini: usize,
        linha: usize,
        pixel: usize,
    }

    /// Como o quadro está no buffer de saída.
    #[derive(Clone, Copy)]
    struct Arranjo {
        y: Plano,
        u: Plano,
        v: Plano,
        x0: usize,
        y0: usize,
        /// O tamanho visível (o corte).
        vw: usize,
        vh: usize,
    }

    impl Arranjo {
        fn ler(f: &MediaFormat) -> Result<Arranjo, String> {
            let (Some(w), Some(h)) = (f.i32("width"), f.i32("height")) else { return Err("o formato de saída não diz o tamanho".into()) };
            let x0 = f.i32("crop-left").unwrap_or(0).clamp(0, w - 1);
            let y0 = f.i32("crop-top").unwrap_or(0).clamp(0, h - 1);
            let x1 = f.i32("crop-right").unwrap_or(w - 1).clamp(x0, w - 1);
            let y1 = f.i32("crop-bottom").unwrap_or(h - 1).clamp(y0, h - 1);
            let (y, u, v) = match f.buffer("image-data").and_then(planos_media_image) {
                Some(p) => p,
                None => planos_do_formato(f, w, h)?,
            };
            Ok(Arranjo { y, u, v, x0: x0 as usize, y0: y0 as usize, vw: (x1 - x0 + 1) as usize, vh: (y1 - y0 + 1) as usize })
        }
    }

    /// Os planos pelo `image-data` (o `MediaImage2` do Android): o mesmo que o
    /// `getOutputImage` do Java usa. É o que vale quando o decodificador diz "YUV flexível"
    /// mas entrega outro arranjo por dentro: o `c2.qti.hevc.decoder` do Motorola Edge 30 Neo
    /// (Android 14) informa `color-format` flexível e entrega o NV12 da Qualcomm; lido como
    /// I420, a cor saía lavada e roxa.
    fn planos_media_image(d: &[u8]) -> Option<(Plano, Plano, Plano)> {
        let u32_em = |i: usize| d.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
        // mType (1 = YUV), mNumPlanes, mWidth, mHeight, mBitDepth, mBitDepthAllocated, e
        // cada plano: mOffset, mColInc, mRowInc, mHorizSubsampling, mVertSubsampling.
        if u32_em(0)? != 1 || u32_em(4)? < 3 || u32_em(16)? != 8 {
            return None;
        }
        let plano = |n: usize| -> Option<Plano> {
            let b = 24 + n * 20;
            Some(Plano { ini: u32_em(b)?, pixel: u32_em(b + 4)?.max(1), linha: u32_em(b + 8)? })
        };
        Some((plano(0)?, plano(1)?, plano(2)?))
    }

    /// Sem `image-data`: o arranjo pelo `color-format`, o passo e a altura de fatia.
    fn planos_do_formato(f: &MediaFormat, w: i32, h: i32) -> Result<(Plano, Plano, Plano), String> {
        let cor = f.i32("color-format").unwrap_or(COR_FLEX);
        let semi = match cor {
            19 | 20 | COR_FLEX => false,
            21 | 39 | QCOM_NV12_32M | 0x7F00_0100 => true,
            _ => return Err(format!("formato de cor de saída 0x{cor:x}, que o app não lê")),
        };
        let (mut passo, mut fatia) = (f.i32("stride").unwrap_or(0).max(w), f.i32("slice-height").unwrap_or(0).max(h));
        let mut base = (passo * fatia) as usize;
        if cor == QCOM_NV12_32M {
            // O NV12 venus: linha alinhada a 128, altura a 32, e o plano de cor numa
            // fronteira de 4096 bytes (720 vira 736: lendo com 720, a cor sai 16 linhas antes).
            passo = (passo + 127) / 128 * 128;
            fatia = (fatia + 31) / 32 * 32;
            base = ((passo * fatia) as usize).div_ceil(4096) * 4096;
        }
        let passo = passo as usize;
        let y = Plano { ini: 0, linha: passo, pixel: 1 };
        Ok(if semi {
            (y, Plano { ini: base, linha: passo, pixel: 2 }, Plano { ini: base + 1, linha: passo, pixel: 2 })
        } else {
            let q = (passo / 2) * (fatia as usize / 2);
            (y, Plano { ini: base, linha: passo / 2, pixel: 1 }, Plano { ini: base + q, linha: passo / 2, pixel: 1 })
        })
    }

    struct Mc {
        codec: MediaCodec,
        /// O tamanho que o fluxo anuncia (do SPS).
        anunciado: (i32, i32),
        /// Origem dos pts entregues ao codec (o primeiro sample), para o número não
        /// ficar gigante.
        base_ms: i64,
        /// Lido do formato de saída no primeiro quadro e a cada mudança.
        arranjo: Option<Result<Arranjo, String>>,
        avisou_buffer: bool,
        /// Quadro colhido enquanto se esperava buffer de entrada.
        pronto: Option<Quadro>,
    }

    pub fn abrir(v: &VideoTrackInfo, software: bool) -> Result<Box<dyn Decodificador>, String> {
        let mime = match v.codec {
            VideoCodec::H264 => "video/avc",
            VideoCodec::H265 => "video/hevc",
            _ => return Err(format!("o aparelho não decodifica {:?}", v.codec)),
        };
        if software && nomes_software(mime).iter().all(|n| MediaCodec::from_codec_name(n).is_none()) {
            return Err(format!("o aparelho não tem decodificador de software para {mime}"));
        }
        Ok(Box::new(Adiado { v: v.clone(), mime, software, mc: None, entregou: false }))
    }

    impl Adiado {
        /// No software H.264, o SPS (do csd ou dentro do AU) sem reordenação, quando o fluxo
        /// garante isso: sem o atraso de ~16 quadros (ver `latencia`).
        fn ajustar(&self, d: &[u8]) -> Option<Vec<u8>> {
            (self.software && self.mime == "video/avc").then(|| super::latencia::sem_reordenar(d)).flatten()
        }

        /// O hardware que falha antes do primeiro quadro (não configurou, não começou, recusou
        /// a entrada) não vai melhorar no keyframe seguinte: é o motor, e vai-se direto para o
        /// software, sem a espera de mais um GOP com a tela parada.
        fn culpa(&self, f: Falha) -> Falha {
            match f {
                Falha::Trecho(m) if !self.software && !self.entregou => Falha::Motor(m),
                f => f,
            }
        }
    }

    impl Decodificador for Adiado {
        fn alimentar(&mut self, dados: &[u8], ms: i64) -> Result<Option<Quadro>, Falha> {
            if self.mc.is_none() {
                let h265 = self.mime == "video/hevc";
                // O tamanho: do SPS (no csd, ou no keyframe), senão o do cabeçalho.
                let (w, h) = sps::resolucao(&self.v.extradata, h265)
                    .or_else(|| sps::resolucao(dados, h265))
                    .unwrap_or((self.v.width as i32, self.v.height as i32));
                self.entregou = false;
                let csd = self.ajustar(&self.v.extradata);
                match Mc::criar(self.mime, w, h, csd.as_deref().unwrap_or(&self.v.extradata), self.software, ms) {
                    Ok(mc) => self.mc = Some(mc),
                    Err(e) => return Err(self.culpa(Falha::Trecho(e))),
                }
            }
            let novo = self.ajustar(dados);
            let dados = novo.as_deref().unwrap_or(dados);
            let mc = self.mc.as_mut().expect("acima");
            let sw = self.software;
            // Depois de um erro do codec ("Released state"), o `getInputBuffer` devolve nulo e
            // o `buffer_mut` da crate ndk entra em pânico: sem isto a thread do player morria
            // calada e a tela congelava no último quadro (visto no emulador, HEVC 1440p).
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mc.alimentar(dados, ms, sw)))
                .unwrap_or_else(|_| Err(Falha::Trecho("o decodificador parou (codec liberado depois de um erro)".into())));
            match r {
                Ok(Some(q)) => {
                    self.entregou = true;
                    Ok(Some(q))
                }
                Ok(None) => Ok(None),
                Err(f) => {
                    // Codec que errou não volta: quem chama reabre (talvez em software).
                    self.mc = None;
                    Err(self.culpa(f))
                }
            }
        }

        fn software(&self) -> bool {
            self.software
        }
    }

    impl Mc {
        fn criar(mime: &str, w: i32, h: i32, csd: &[u8], software: bool, base_ms: i64) -> Result<Mc, String> {
            let (w, h) = if w >= 16 && h >= 16 { (w, h) } else { (1920, 1080) };
            // No tamanho real; se o aparelho recusar (decodificador HEVC que não aceita
            // 1440p), 1920x1080 e o MediaCodec cresce pelo fluxo.
            match Self::configurar(mime, w, h, csd, software, base_ms) {
                Ok(mc) => Ok(mc),
                Err(e) if (w, h) != (1920, 1080) => Self::configurar(mime, 1920, 1080, csd, software, base_ms).map_err(|e2| format!("{e}; em 1920x1080: {e2}")),
                Err(e) => Err(e),
            }
        }

        fn configurar(mime: &str, w: i32, h: i32, csd: &[u8], software: bool, base_ms: i64) -> Result<Mc, String> {
            let codec = if software {
                nomes_software(mime).iter().find_map(|n| MediaCodec::from_codec_name(n))
            } else {
                MediaCodec::from_decoder_type(mime)
            }
            .ok_or_else(|| format!("sem decodificador para {mime}"))?;
            let mut f = MediaFormat::new();
            f.set_str("mime", mime);
            f.set_i32("width", w);
            f.set_i32("height", h);
            // O keyframe comprimido tem de caber no buffer de entrada. Só no software: o de
            // hardware da Qualcomm (V4L2) não conhece o parâmetro, dimensiona o buffer dele
            // pela resolução e recusa o bloco maior que o Codec2 passa a mandar ("Unsupported
            // input buffer" no primeiro sample; com 1920x1104, "Failed to set resolution" já
            // no start). Era isso o "hardware engasga acima de 720p" do Motorola Edge 30 Neo.
            // Um AU que não cabe no buffer do hardware leva ao software (em `alimentar`).
            if software {
                f.set_i32("max-input-size", (w * h).max(2 * 1024 * 1024));
            }
            // Câmera ao vivo não tem quadro B: sem isto o decodificador de software segura
            // ~18 quadros para reordenar (1,5 s de atraso a 12 fps). Quem não conhece ignora.
            f.set_i32("low-latency", 1);
            if !csd.is_empty() {
                f.set_buffer("csd-0", csd);
            }
            // A saída em buffers, em YUV flexível. Numa superfície
            // (ImageReader), o decodificador da Qualcomm trocava o YUV_420_888 pedido por um
            // formato próprio (0x7fa30c06) que não se lê, e a tela ficava em "conectando..."
            // (ASUS Zenfone 5, Snapdragon 660, Android 9).
            f.set_i32("color-format", COR_FLEX);
            codec.configure(&f, None, MediaCodecDirection::Decoder).map_err(|e| format!("configurar {mime} {w}x{h}: {e}"))?;
            codec.start().map_err(|e| format!("iniciar {mime}: {e}"))?;
            Ok(Mc { codec, anunciado: (w, h), base_ms, arranjo: None, avisou_buffer: false, pronto: None })
        }

        fn alimentar(&mut self, dados: &[u8], ms: i64, software: bool) -> Result<Option<Quadro>, Falha> {
            let erro = |o: &str, e: ndk::media_error::MediaError| Falha::Trecho(format!("{o}: {e}"));
            let t0 = Instant::now();
            loop {
                match self.codec.dequeue_input_buffer(Duration::from_millis(10)).map_err(|e| erro("entrada", e))? {
                    DequeuedInputBufferResult::Buffer(mut b) => {
                        let buf = b.buffer_mut();
                        if dados.len() > buf.len() {
                            // Copiar estouraria a memória nativa e mataria o codec. No
                            // hardware (buffer do tamanho que ele escolheu), o software, que
                            // recebe o `max-input-size`, resolve.
                            if !software {
                                let m = format!("AU de {} bytes não cabe no buffer de entrada ({})", dados.len(), buf.len());
                                self.codec.queue_input_buffer(b, 0, 0, 0, 0).map_err(|e| erro("entrada", e))?;
                                return Err(Falha::Motor(m));
                            }
                            if !self.avisou_buffer {
                                self.avisou_buffer = true;
                                eprintln!("video: AU de {} bytes não cabe no buffer ({}); descartado", dados.len(), buf.len());
                            }
                            self.codec.queue_input_buffer(b, 0, 0, 0, 0).map_err(|e| erro("entrada", e))?;
                            break;
                        }
                        for (d, s) in buf.iter_mut().zip(dados) {
                            d.write(*s);
                        }
                        // O pts é a PAREDE (relativa ao primeiro sample): ele volta com o
                        // quadro, e é assim que se sabe a que instante o quadro corresponde.
                        let pts = ((ms - self.base_ms).max(0) as u64) * 1000;
                        self.codec.queue_input_buffer(b, 0, dados.len(), pts, 0).map_err(|e| erro("entrada", e))?;
                        break;
                    }
                    DequeuedInputBufferResult::TryAgainLater => {
                        if let Some(q) = self.drenar(software)? {
                            self.pronto = Some(q);
                        }
                        if t0.elapsed() > ESPERA_ENTRADA {
                            return Err(Falha::Trecho("o decodificador parou de aceitar entrada".into()));
                        }
                    }
                }
            }
            let novo = self.drenar(software)?;
            Ok(novo.or_else(|| self.pronto.take()))
        }

        /// Tira tudo o que o codec terminou e converte só o mais novo (converter custa, e só
        /// o último vai à tela); os anteriores voltam ao codec sem conversão, para ele não
        /// ficar sem buffer esperando.
        fn drenar(&mut self, software: bool) -> Result<Option<Quadro>, Falha> {
            let erro = |e: ndk::media_error::MediaError| Falha::Trecho(format!("saída: {e}"));
            let mut ultimo = None;
            loop {
                match self.codec.dequeue_output_buffer(Duration::ZERO).map_err(erro)? {
                    DequeuedOutputBufferInfoResult::Buffer(b) => {
                        if self.arranjo.is_none() {
                            self.arranjo = Some(Arranjo::ler(&self.codec.output_format()));
                        }
                        if let Some(antes) = ultimo.replace(b) {
                            self.codec.release_output_buffer(antes, false).map_err(erro)?;
                        }
                    }
                    DequeuedOutputBufferInfoResult::TryAgainLater => break,
                    DequeuedOutputBufferInfoResult::OutputFormatChanged => self.arranjo = Some(Arranjo::ler(&self.codec.output_format())),
                    DequeuedOutputBufferInfoResult::OutputBuffersChanged => {}
                }
            }
            let Some(b) = ultimo else { return Ok(None) };
            let ms = self.base_ms + b.info().presentation_time_us() / 1000;
            let (ini, tam) = (b.info().offset().max(0) as usize, b.info().size().max(0) as usize);
            let r = match &self.arranjo {
                Some(Ok(a)) if tam > 0 => {
                    let buf = b.buffer();
                    Ok(buf.get(ini..(ini + tam).min(buf.len())).map(|dados| converter(dados, *a, ms)))
                }
                Some(Ok(_)) | None => Ok(None),
                // Um arranjo que o app não lê: o decodificador de software (I420) lê.
                Some(Err(e)) => Err(Falha::Motor(e.clone())),
            };
            self.codec.release_output_buffer(b, false).map_err(erro)?;
            let Some((q, vw, vh)) = r? else { return Ok(None) };
            // Menos que o anunciado: o decodificador de hardware reduziu para caber no que
            // ele suporta. Em software isso costuma não acontecer.
            let (aw, ah) = self.anunciado;
            if !software && (vw < aw * 9 / 10 || vh < ah * 9 / 10) && (aw, ah) != (1920, 1080) {
                return Err(Falha::Motor(format!("o quadro saiu {vw}x{vh}, menor que o anunciado {aw}x{ah}")));
            }
            Ok(Some(q))
        }
    }

    /// YUV 4:2:0 do buffer do codec (cada plano com o seu início, passo de linha e passo de
    /// pixel) para BGRA, já no tamanho da tela. Devolve também o tamanho visível, para
    /// comparar com o anunciado.
    fn converter(d: &[u8], a: Arranjo, ms: i64) -> (Quadro, i32, i32) {
        let (w, h, x0, y0) = (a.vw, a.vh, a.x0, a.y0);
        let plano = |p: Plano| d.get(p.ini..).unwrap_or(&[]);
        let (yp, up, vp) = (plano(a.y), plano(a.u), plano(a.v));
        let (yr, ur, upx, vr, vpx) = (a.y.linha, a.u.linha, a.u.pixel, a.v.linha, a.v.pixel);
        let lado = w.max(h);
        let (dw, dh) = if lado > MAX_LADO { ((w * MAX_LADO / lado).max(1), (h * MAX_LADO / lado).max(1)) } else { (w, h) };
        let sx: Vec<usize> = (0..dw).map(|x| x0 + x * w / dw).collect();
        let mut out = vec![0u8; dw * dh * 4];
        for (y, linha) in out.chunks_exact_mut(dw * 4).enumerate() {
            let fy = y0 + y * h / dh;
            let cy = fy / 2;
            for (x, px) in linha.chunks_exact_mut(4).enumerate() {
                let fx = sx[x];
                let cx = fx / 2;
                let yy = *yp.get(fy * yr + fx).unwrap_or(&16) as i32 - 16;
                let u = *up.get(cy * ur + cx * upx).unwrap_or(&128) as i32 - 128;
                let v = *vp.get(cy * vr + cx * vpx).unwrap_or(&128) as i32 - 128;
                let r = (298 * yy + 409 * v + 128) >> 8;
                let g = (298 * yy - 100 * u - 208 * v + 128) >> 8;
                let b = (298 * yy + 516 * u + 128) >> 8;
                px[0] = b.clamp(0, 255) as u8;
                px[1] = g.clamp(0, 255) as u8;
                px[2] = r.clamp(0, 255) as u8;
                px[3] = 255;
            }
        }
        (Quadro { bgra: out, largura: dw as u32, altura: dh as u32, ms }, w as i32, h as i32)
    }

    /// A resolução no SPS de um trecho Annex-B (o csd ou o keyframe).
    mod sps {
        struct Bits<'a> {
            d: &'a [u8],
            p: usize,
        }

        impl Bits<'_> {
            fn bit(&mut self) -> u32 {
                if self.p >= self.d.len() * 8 {
                    return 0;
                }
                let b = (self.d[self.p >> 3] >> (7 - (self.p & 7))) & 1;
                self.p += 1;
                b as u32
            }
            fn bits(&mut self, n: u32) -> u32 {
                (0..n).fold(0, |a, _| (a << 1) | self.bit())
            }
            fn ue(&mut self) -> u32 {
                let mut zeros = 0;
                while self.p < self.d.len() * 8 && self.bit() == 0 {
                    zeros += 1;
                }
                if zeros == 0 || zeros > 31 {
                    return 0;
                }
                (1u32 << zeros) - 1 + self.bits(zeros)
            }
            fn se(&mut self) -> i32 {
                let k = self.ue();
                if k & 1 == 1 { k.div_ceil(2) as i32 } else { -((k / 2) as i32) }
            }
        }

        /// O RBSP do primeiro SPS (sem o cabeçalho do NAL e sem os bytes de prevenção).
        fn rbsp(d: &[u8], h265: bool) -> Option<Vec<u8>> {
            let (quer, cab) = if h265 { (33, 2) } else { (7, 1) };
            let mut i = 0;
            while i + 3 < d.len() {
                if d[i] == 0 && d[i + 1] == 0 && d[i + 2] == 1 {
                    let ini = i + 3;
                    let tipo = if h265 { (d[ini] >> 1) & 0x3F } else { d[ini] & 0x1F };
                    let mut fim = d.len();
                    let mut k = ini + cab;
                    while k + 2 < d.len() {
                        if d[k] == 0 && d[k + 1] == 0 && d[k + 2] == 1 {
                            fim = k;
                            break;
                        }
                        k += 1;
                    }
                    if tipo == quer {
                        let mut out = Vec::with_capacity(fim.saturating_sub(ini + cab));
                        let mut k = ini + cab;
                        while k < fim {
                            if k + 2 < fim && d[k] == 0 && d[k + 1] == 0 && d[k + 2] == 3 {
                                out.extend([0, 0]);
                                k += 3;
                            } else {
                                out.push(d[k]);
                                k += 1;
                            }
                        }
                        return (out.len() >= 4).then_some(out);
                    }
                    i = fim;
                } else {
                    i += 1;
                }
            }
            None
        }

        pub fn resolucao(d: &[u8], h265: bool) -> Option<(i32, i32)> {
            let r = rbsp(d, h265)?;
            let mut b = Bits { d: &r, p: 0 };
            let (w, h) = if h265 {
                b.bits(4); // sps_video_parameter_set_id
                if b.bits(3) != 0 {
                    return None; // sub-layers: o profile_tier_level muda de tamanho
                }
                b.bit();
                b.p += 96; // profile_tier_level
                b.ue();
                let cor = b.ue();
                if cor == 3 {
                    b.bit();
                }
                let (w, h) = (b.ue() as i32, b.ue() as i32);
                // A janela de conformidade (o corte): 1080 é codificado 1088.
                let (cx, cy) = (if cor == 1 || cor == 2 { 2 } else { 1 }, if cor == 1 { 2 } else { 1 });
                if b.bit() == 1 {
                    let (e, d, c, f) = (b.ue() as i32, b.ue() as i32, b.ue() as i32, b.ue() as i32);
                    (w - cx * (e + d), h - cy * (c + f))
                } else {
                    (w, h)
                }
            } else {
                let perfil = b.bits(8);
                b.bits(16);
                b.ue();
                let mut cor = 1;
                if [100, 110, 122, 244, 44, 83, 86, 118, 128, 138, 139, 134, 135].contains(&perfil) {
                    cor = b.ue();
                    if cor == 3 {
                        b.bit();
                    }
                    b.ue();
                    b.ue();
                    b.bit();
                    if b.bit() == 1 {
                        return None; // matriz de escala: rara, não se lê
                    }
                }
                b.ue();
                match b.ue() {
                    0 => {
                        b.ue();
                    }
                    1 => {
                        b.bit();
                        b.se();
                        b.se();
                        let n = b.ue();
                        if n > 255 {
                            return None;
                        }
                        for _ in 0..n {
                            b.se();
                        }
                    }
                    _ => {}
                }
                b.ue();
                b.bit();
                let mbs_w = b.ue() as i32 + 1;
                let mapas_h = b.ue() as i32 + 1;
                let so_quadros = b.bit() as i32;
                let (w, h) = (mbs_w * 16, mapas_h * 16 * (2 - so_quadros));
                if so_quadros == 0 {
                    b.bit(); // mb_adaptive_frame_field_flag
                }
                b.bit(); // direct_8x8_inference_flag
                // O corte: 1080 é codificado 1088 (ou 1104, na câmera Isis); configurar com o
                // codificado fazia o hardware da Qualcomm recusar o start.
                if b.bit() == 1 {
                    let cx = if cor == 1 || cor == 2 { 2 } else { 1 };
                    let cy = (if cor == 1 { 2 } else { 1 }) * (2 - so_quadros);
                    let (e, d, c, f) = (b.ue() as i32, b.ue() as i32, b.ue() as i32, b.ue() as i32);
                    (w - cx * (e + d), h - cy * (c + f))
                } else {
                    (w, h)
                }
            };
            ((16..=8192).contains(&w) && (16..=8192).contains(&h)).then_some((w, h))
        }
    }
}
