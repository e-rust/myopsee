//! Mexeu? — sobre uma grade de 64×36 células (a média de luma de cada uma).
//!
//! Calibrado em gravações reais (chuva, infravermelho à noite, relógio na tela,
//! sombra de nuvem, carro longe, criança dormindo). O que separou movimento de
//! ruído, nesta ordem de peso:
//!
//! 1. **Fundo que se adapta devagar** (média exponencial), e não o quadro
//!    anterior: a luz do dia mudaria o quadro inteiro em 2 s. Onde há primeiro
//!    plano o fundo anda 8× mais devagar, para não aprender quem está passando.
//! 2. **Compensação de luz**: tira de cada célula a mediana das diferenças — a
//!    exposição automática e o infravermelho mexem em tudo junto.
//! 3. **Ruído por célula**: cada célula aprende quanto oscila (σ) e só conta
//!    como mexida acima de `max(cell_delta, 5σ)`. Chuva, folha ao vento, o
//!    chiado do infravermelho e o relógio da câmera sobem o próprio σ.
//! 4. **Manchas, não células**: só grupos ligados (8-vizinhança) de 3 células
//!    ou mais. O score é a ÁREA DA MAIOR mancha: dez pingos de chuva
//!    espalhados não somam um vulto.
//! 5. **Persistência no lugar**: a mancha tem de encostar no que mexeu no
//!    quadro anterior. Ruído pisca num lugar e some; quem anda continua ali do
//!    lado.
//!
//! 6. **Zonas ignoradas**, marcadas por câmera no app: árvore ao vento, a
//!    lâmpada onde os insetos voam, a rua do vizinho. Dentro delas nada conta
//!    como mexido (o fundo e o ruído continuam aprendendo ali).
//!
//! E ainda: quadro que muda quase INTEIRO é cena nova (luz, IR, câmera movida):
//! refaz o fundo e não gera evento; salto no tempo zera a referência (a
//! retomada da gravação não é movimento).

use super::{EventBox, MotionDetector, MotionResult};
use crate::ffmpeg::RgbImage;

pub const GRID_W: usize = 64;
pub const GRID_H: usize = 36;
const GRID_MIN_W: usize = 8;
const GRID_MIN_H: usize = 5;
/// Quanto o fundo anda a cada análise (~10%); 8× menos onde há primeiro plano.
const BG_ALPHA: f32 = 26.0 / 256.0;
const BG_ALPHA_FRENTE: f32 = BG_ALPHA / 8.0;
/// Diferença de luma mínima para uma célula contar como mexida (o piso; o ruído
/// da célula pode subir o dela).
pub const CELL_DELTA: i32 = 14;
/// Quantos σ da própria célula a diferença tem de passar.
const K_SIGMA: f32 = 5.0;
/// σ de partida e quão depressa ele aprende (~30 s a 2 quadros/s).
const SIGMA_INICIAL: f32 = 3.0;
const SIGMA_ALPHA: f32 = 1.0 / 64.0;
/// Aquecimento: nos primeiros quadros (~20 s a 2 quadros/s) o σ ainda não sabe
/// quanto cada célula oscila. Ele aprende depressa (média simples) e nada
/// conta como movimento — visto no servidor: ligar soltava uma rajada de
/// eventos falsos no primeiro minuto.
pub const AQUECIMENTO: u32 = 40;
/// Menor mancha que conta (células ligadas).
const MANCHA_MIN: usize = 3;

pub struct FrameDiffMotionDetector {
    threshold: f32,
    scene: f32,
    cell_delta: f32,
    gw: usize,
    gh: usize,
    /// Fundo, em luma.
    bg: Vec<f32>,
    /// Oscilação típica de cada célula.
    sigma: Vec<f32>,
    cur: Vec<f32>,
    /// O que mexeu (nas manchas que valeram) no quadro anterior.
    antes: Vec<bool>,
    /// As zonas ignoradas (0..1 do quadro) e, na grade atual, as células dentro delas.
    zonas: Vec<EventBox>,
    ignorada: Vec<bool>,
    has_bg: bool,
    /// Quadros que o σ já viu desde que começou (para o aquecimento).
    aprendidos: u32,
    last_ms: i64,
    max_gap_ms: i64,
}

/// Uma mancha: células e o retângulo, em células (r e b exclusivos).
#[derive(Clone, Copy)]
struct Mancha {
    n: usize,
    l: usize,
    t: usize,
    r: usize,
    b: usize,
    /// Encosta no que mexeu no quadro anterior.
    viva: bool,
}

impl FrameDiffMotionDetector {
    pub fn new(threshold: f32, scene: f32, max_gap_ms: i64, grid_scale: f32, cell_delta: i32) -> Self {
        let mut d = Self {
            threshold: 0.0,
            scene: 0.0,
            cell_delta: 0.0,
            gw: GRID_W,
            gh: GRID_H,
            bg: Vec::new(),
            sigma: Vec::new(),
            cur: Vec::new(),
            antes: Vec::new(),
            zonas: Vec::new(),
            ignorada: Vec::new(),
            has_bg: false,
            aprendidos: 0,
            last_ms: 0,
            max_gap_ms: if max_gap_ms <= 0 { 15_000 } else { max_gap_ms },
        };
        d.set_params(threshold, scene, grid_scale, cell_delta);
        d
    }

    fn set_params(&mut self, threshold: f32, scene: f32, grid_scale: f32, cell_delta: i32) {
        self.threshold = if threshold <= 0.0 { 0.002 } else { threshold };
        self.scene = if scene <= self.threshold { 0.8 } else { scene };
        self.cell_delta = if cell_delta <= 0 || cell_delta > 255 { CELL_DELTA } else { cell_delta } as f32;
        let (mut w, mut h) = (GRID_W, GRID_H);
        if grid_scale > 0.0 && grid_scale < 1.0 {
            w = (GRID_W as f32 * grid_scale).round() as usize;
            h = (GRID_H as f32 * grid_scale).round() as usize;
        }
        let (w, h) = (w.max(GRID_MIN_W), h.max(GRID_MIN_H));
        if (w, h) != (self.gw, self.gh) || self.cur.len() != w * h {
            self.gw = w;
            self.gh = h;
            let n = w * h;
            self.bg = vec![0.0; n];
            self.sigma = vec![SIGMA_INICIAL; n];
            self.cur = vec![0.0; n];
            self.antes = vec![false; n];
            self.has_bg = false;
            self.aprendidos = 0;
            self.marcar_zonas();
        }
    }

    /// Uma célula é ignorada se o centro dela cai numa zona.
    fn marcar_zonas(&mut self) {
        let (w, h) = (self.gw, self.gh);
        self.ignorada = (0..w * h)
            .map(|i| {
                let (cx, cy) = (((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32);
                self.zonas.iter().any(|z| cx >= z.l && cx < z.r && cy >= z.t && cy < z.b)
            })
            .collect();
    }

    fn cells(&self) -> usize {
        self.gw * self.gh
    }

    /// Média de caixa da luma (BT.601 em ponto fixo) por célula.
    fn downsample(&mut self, img: &RgbImage) {
        let n = self.cells();
        let mut somas = vec![0u32; n];
        let mut contas = vec![0u32; n];
        let (w, h) = (img.width, img.height);
        let p = &img.pixels;
        for y in 0..h {
            let gy = (y * self.gh / h).min(self.gh - 1);
            let base = gy * self.gw;
            let row = y * w * 3;
            for x in 0..w {
                let gx = (x * self.gw / w).min(self.gw - 1);
                let i = row + x * 3;
                let luma = (77 * p[i] as u32 + 150 * p[i + 1] as u32 + 29 * p[i + 2] as u32) >> 8;
                somas[base + gx] += luma;
                contas[base + gx] += 1;
            }
        }
        for c in 0..n {
            self.cur[c] = if contas[c] > 0 { somas[c] as f32 / contas[c] as f32 } else { 0.0 };
        }
    }

    fn seed_background(&mut self) {
        self.bg.copy_from_slice(&self.cur);
        self.antes.fill(false);
        self.has_bg = true;
    }

    /// Manchas 8-conexas de `fg` com `MANCHA_MIN` células ou mais.
    fn manchas(&self, fg: &[bool]) -> Vec<Mancha> {
        let (w, h) = (self.gw, self.gh);
        let mut visto = vec![false; fg.len()];
        let mut pilha = Vec::new();
        let mut out = Vec::new();
        for i0 in 0..fg.len() {
            if !fg[i0] || visto[i0] {
                continue;
            }
            visto[i0] = true;
            pilha.push(i0);
            let mut m = Mancha { n: 0, l: w, t: h, r: 0, b: 0, viva: false };
            while let Some(i) = pilha.pop() {
                let (x, y) = (i % w, i / w);
                m.n += 1;
                m.l = m.l.min(x);
                m.r = m.r.max(x + 1);
                m.t = m.t.min(y);
                m.b = m.b.max(y + 1);
                // Encosta (com uma célula de folga) no que mexeu antes?
                if !m.viva {
                    'viz: for yy in y.saturating_sub(1)..(y + 2).min(h) {
                        for xx in x.saturating_sub(1)..(x + 2).min(w) {
                            if self.antes[yy * w + xx] {
                                m.viva = true;
                                break 'viz;
                            }
                        }
                    }
                }
                for yy in y.saturating_sub(1)..(y + 2).min(h) {
                    for xx in x.saturating_sub(1)..(x + 2).min(w) {
                        let j = yy * w + xx;
                        if fg[j] && !visto[j] {
                            visto[j] = true;
                            pilha.push(j);
                        }
                    }
                }
            }
            if m.n >= MANCHA_MIN {
                out.push(m);
            }
        }
        out
    }
}

/// Mediana (destrói a ordem de `v`).
fn mediana(v: &mut [f32]) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let meio = v.len() / 2;
    *v.select_nth_unstable_by(meio, |a, b| a.total_cmp(b)).1
}

impl MotionDetector for FrameDiffMotionDetector {
    fn feed(&mut self, ms: i64, img: &RgbImage) -> MotionResult {
        let mut r = MotionResult::default();
        if !img.is_valid() {
            return r;
        }
        let saltou = self.last_ms > 0 && (ms - self.last_ms).abs() > self.max_gap_ms;
        self.last_ms = ms;
        self.downsample(img);
        if !self.has_bg || saltou {
            self.seed_background();
            return r;
        }
        let n = self.cells();
        let mut dif: Vec<f32> = (0..n).map(|i| self.cur[i] - self.bg[i]).collect();
        let limite = |s: f32| self.cell_delta.max(K_SIGMA * s);
        // Cena nova se mudou quase tudo, antes OU depois de tirar a luz: o salto
        // inteiro (o infravermelho acendendo) também pede fundo novo de uma vez.
        let bruta = (0..n).filter(|&i| dif[i].abs() >= limite(self.sigma[i])).count() as f32 / n as f32;
        let mut tmp = dif.clone();
        let luz = mediana(&mut tmp);
        for d in &mut dif {
            *d = (*d - luz).abs();
        }
        let fg: Vec<bool> = (0..n).map(|i| !self.ignorada[i] && dif[i] >= limite(self.sigma[i])).collect();
        let fracao = fg.iter().filter(|&&f| f).count() as f32 / n as f32;
        if fracao.max(bruta) >= self.scene {
            r.score = fracao.max(bruta);
            r.scene_changed = true;
            self.seed_background();
            return r;
        }
        let manchas = self.manchas(&fg);
        // O fundo anda (devagar sob o primeiro plano); o ruído aprende de todas
        // as células, com o salto de cada quadro limitado a 2σ+2: o relógio da
        // câmera sobe o σ dele em um minuto, quem passa uma vez quase não mexe.
        let alfa_sigma = (1.0 / (self.aprendidos as f32 + 2.0)).max(SIGMA_ALPHA);
        let aquecendo = self.aprendidos < AQUECIMENTO;
        self.aprendidos = self.aprendidos.saturating_add(1);
        for i in 0..n {
            let a = if fg[i] { BG_ALPHA_FRENTE } else { BG_ALPHA };
            self.bg[i] += (self.cur[i] - self.bg[i]) * a;
            let s = self.sigma[i];
            self.sigma[i] += (dif[i].min(2.0 * s + 2.0) - s) * alfa_sigma;
        }
        // O que vale de referência para o próximo quadro: as manchas de agora.
        self.antes.fill(false);
        for m in &manchas {
            for y in m.t..m.b {
                for x in m.l..m.r {
                    let i = y * self.gw + x;
                    self.antes[i] = fg[i];
                }
            }
        }
        let vivas: Vec<Mancha> = manchas.into_iter().filter(|m| m.viva).collect();
        let maior = vivas.iter().map(|m| m.n).max().unwrap_or(0);
        r.score = maior as f32 / n as f32;
        if aquecendo || vivas.is_empty() || r.score < self.threshold {
            return r;
        }
        r.moved = true;
        // A caixa: as manchas vivas que pesam (meio limiar ou mais), não a poeira em volta.
        let peso = (self.threshold * n as f32 / 2.0).ceil() as usize;
        let mut caixa: Option<(usize, usize, usize, usize)> = None;
        for m in vivas.iter().filter(|m| m.n >= peso.min(maior)) {
            caixa = Some(match caixa {
                None => (m.l, m.t, m.r, m.b),
                Some((l, t, rr, b)) => (l.min(m.l), t.min(m.t), rr.max(m.r), b.max(m.b)),
            });
        }
        if let Some((l, t, rr, b)) = caixa {
            r.bbox = EventBox::new(l as f32 / self.gw as f32, t as f32 / self.gh as f32, rr as f32 / self.gw as f32, b as f32 / self.gh as f32);
        }
        r
    }

    fn reset(&mut self) {
        // O σ fica: é da câmera, não do momento.
        self.has_bg = false;
        self.last_ms = 0;
    }

    fn ajustar(&mut self, threshold: f32, scene: f32, grid_scale: f32, cell_delta: i32) {
        // Grade nova cobre outra área: set_params descarta fundo e σ.
        self.set_params(threshold, scene, grid_scale, cell_delta);
    }

    fn ignorar(&mut self, zonas: &[EventBox]) {
        let zonas: Vec<EventBox> = zonas.iter().map(EventBox::clamped).filter(|z| !z.is_empty()).collect();
        if zonas != self.zonas {
            self.zonas = zonas;
            self.marcar_zonas();
        }
    }

    fn ultima_grade(&self) -> Option<(Vec<u8>, usize, usize)> {
        self.has_bg.then(|| (self.cur.iter().map(|&v| v.round().clamp(0.0, 255.0) as u8).collect(), self.gw, self.gh))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn quadro(w: usize, h: usize, cinza: u8, caixa: Option<(usize, usize, usize, usize, u8)>) -> RgbImage {
        let mut p = vec![cinza; w * h * 3];
        if let Some((x0, y0, x1, y1, v)) = caixa {
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * w + x) * 3;
                    p[i..i + 3].fill(v);
                }
            }
        }
        RgbImage { width: w, height: h, pixels: p }
    }

    /// Passa o aquecimento com um quadro parado (termina em 1500 ms).
    pub fn aquecer(d: &mut FrameDiffMotionDetector, fim: i64, cinza: u8) {
        for k in 0..=AQUECIMENTO as i64 {
            assert!(!d.feed(fim - (AQUECIMENTO as i64 - k) * 10, &quadro(128, 72, cinza, None)).moved);
        }
    }

    #[test]
    fn movimento_cena_nova_e_salto() {
        let mut d = FrameDiffMotionDetector::new(0.002, 0.85, 10_000, 1.0, 0);
        assert!(!d.feed(1000, &quadro(128, 72, 100, None)).moved, "primeiro vira fundo");
        aquecer(&mut d, 1500, 100);
        // Aparece: o primeiro quadro ainda não basta (não encosta em nada de antes)...
        let r = d.feed(2000, &quadro(128, 72, 100, Some((0, 0, 16, 8, 250))));
        assert!(!r.moved, "um quadro só pode ser ruído");
        // ...e anda para o lado: agora sim, e a caixa é a do vulto.
        let r = d.feed(2500, &quadro(128, 72, 100, Some((2, 0, 18, 8, 250))));
        assert!(r.moved);
        assert_eq!(r.bbox, EventBox::new(1.0 / 64.0, 0.0, 9.0 / 64.0, 4.0 / 36.0), "onde ele está agora");
        let r = d.feed(3000, &quadro(128, 72, 250, None));
        assert!(r.scene_changed && !r.moved, "tudo mudou");
        // Salto de mais de 10 s: referência nova, nada de movimento.
        let r = d.feed(60_000, &quadro(128, 72, 10, Some((0, 0, 64, 36, 200))));
        assert!(!r.moved && !r.scene_changed);
        let (g, w, h) = d.ultima_grade().unwrap();
        assert_eq!((g.len(), w, h), (64 * 36, 64, 36));
        d.ajustar(0.002, 0.85, 0.5, 0);
        assert!(d.ultima_grade().is_none(), "grade nova descarta o fundo");
    }

    /// Recém-ligado sobre uma imagem que chia: o aquecimento aprende o chiado
    /// antes de deixar alguma coisa contar como movimento.
    #[test]
    fn ligar_sobre_imagem_que_chia_nao_dispara() {
        let mut d = FrameDiffMotionDetector::new(0.002, 0.85, 10_000, 1.0, 0);
        let mut ms = 1000;
        for k in 0..200usize {
            // Um canto de 6×4 células que pisca forte, de um jeito diferente a cada quadro.
            let v = [40u8, 220, 90, 180, 10, 250][k % 6];
            assert!(!d.feed(ms, &quadro(128, 72, 100, Some((0, 0, 12, 8, v)))).moved, "quadro {k}");
            ms += 500;
        }
    }

    /// A exposição automática clareia tudo: não é movimento.
    #[test]
    fn luz_que_muda_tudo_junto_nao_e_movimento() {
        let mut d = FrameDiffMotionDetector::new(0.002, 0.85, 10_000, 1.0, 0);
        let mut ms = 1000;
        for cinza in [100u8, 100, 120, 140, 160, 160] {
            assert!(!d.feed(ms, &quadro(128, 72, cinza, None)).moved, "cinza {cinza}");
            ms += 500;
        }
    }

    /// Pingos (células soltas, cada quadro num lugar) não somam um vulto.
    #[test]
    fn pingos_espalhados_nao_sao_movimento() {
        let mut d = FrameDiffMotionDetector::new(0.002, 0.85, 10_000, 1.0, 0);
        d.feed(1000, &quadro(128, 72, 100, None));
        let mut ms = 1500;
        for k in 0..40usize {
            let mut img = quadro(128, 72, 100, None);
            // 30 pingos de uma célula (2×2 px), espalhados de outro jeito a cada quadro.
            for p in 0..30usize {
                let (cx, cy) = ((p * 13 + k * 7) % 64, (p * 5 + k * 11) % 36);
                for y in cy * 2..cy * 2 + 2 {
                    for x in cx * 2..cx * 2 + 2 {
                        let i = (y * 128 + x) * 3;
                        img.pixels[i..i + 3].fill(220);
                    }
                }
            }
            assert!(!d.feed(ms, &img).moved, "quadro {k}");
            ms += 500;
        }
    }

    /// Dentro de uma zona ignorada nada dispara; o mesmo vulto fora dela, sim.
    #[test]
    fn zona_ignorada_nao_dispara() {
        let mut d = FrameDiffMotionDetector::new(0.002, 0.85, 10_000, 1.0, 0);
        // O canto de cima à esquerda (8×4 células) fica de fora.
        d.ignorar(&[EventBox::new(0.0, 0.0, 0.125, 0.12)]);
        d.feed(1000, &quadro(128, 72, 100, None));
        aquecer(&mut d, 1500, 100);
        for (k, x) in [0usize, 2, 4, 6].into_iter().enumerate() {
            let r = d.feed(2000 + k as i64 * 500, &quadro(128, 72, 100, Some((x, 0, x + 8, 8, 250))));
            assert!(!r.moved, "dentro da zona, passo {k}");
        }
        // Grade nova: as zonas continuam valendo nas células novas.
        d.ajustar(0.002, 0.85, 0.5, 0);
        d.feed(5000, &quadro(128, 72, 100, None));
        aquecer(&mut d, 5500, 100);
        let mut viu = false;
        for (k, x) in [40usize, 44, 48].into_iter().enumerate() {
            viu |= d.feed(6000 + k as i64 * 500, &quadro(128, 72, 100, Some((x, 40, x + 16, 56, 250)))).moved;
        }
        assert!(viu, "fora da zona continua pegando");
        assert!(d.ignorada.iter().filter(|&&b| b).count() > 0);
    }

    #[test]
    fn zonas_em_texto_ida_e_volta() {
        let z = EventBox::parse_lista("0.5,0,1.2,0.25; lixo ;0.3,0.3,0.3,0.4;0,0,0.1,0.1");
        assert_eq!(z, vec![EventBox::new(0.5, 0.0, 1.0, 0.25), EventBox::new(0.0, 0.0, 0.1, 0.1)]);
        assert_eq!(EventBox::parse_lista(&EventBox::texto_lista(&z)), z);
        assert!(EventBox::parse_lista("-").is_empty());
    }

    /// O relógio da câmera troca o dígito a cada segundo, sempre no mesmo canto:
    /// depois de aprender o σ daquelas células, não dispara mais.
    #[test]
    fn relogio_na_tela_para_de_disparar() {
        let mut d = FrameDiffMotionDetector::new(0.002, 0.85, 10_000, 1.0, 0);
        let mut ms = 1000;
        let mut disparos_no_fim = 0;
        for k in 0..400 {
            // Um "dígito" de 4×2 células que alterna entre dois desenhos.
            let v = if k % 2 == 0 { 250 } else { 30 };
            let r = d.feed(ms, &quadro(128, 72, 100, Some((100, 2, 108, 6, v))));
            if k >= 300 && r.moved {
                disparos_no_fim += 1;
            }
            ms += 500;
        }
        assert_eq!(disparos_no_fim, 0);
    }
}
