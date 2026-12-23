//! Os eventos do form fraDeteccao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;
use aylis::prelude::handles::ColorRef;

// A sintonia do detector de movimento.
//
// Escolhe-se um trecho; o SERVIDOR roda o detector nele com os ajustes da tela
// (`/api/motion/probe`, o ensaio: não grava nada) e devolve o score de cada quadro
// analisado. Embaixo, a curva desses scores; tocar nela mostra o quadro daquele instante
// (a miniatura do servidor) com o veredito e a caixa do que mexeu.
//
// A barra de sensibilidade recolore a curva SEM voltar ao servidor: o score de um quadro
// é a área da maior mancha que está se mexendo (fração do quadro; ruído espalhado e o que
// pisca uma vez só dão zero) e não depende do limiar — o limiar só decide o que fazer com ele. Cena nova, mudança por célula, grade e passo mudam a própria conta: esses pedem
// analisar de novo. A regra é a do detector: acima do limiar de CENA não é movimento (luz,
// infravermelho, câmera empurrada); abaixo dele, é movimento se passar do limiar.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::generated::FraDeteccao;
use crate::generated::principal::{Ir, navegar};
use crate::{estado, nucleo, texto};

/// A barra é exponencial: a decisão acontece entre 0,1% e 2% do quadro, e num passo linear
/// essa região caberia em meia dúzia de pixels. O teto é 100%: um vulto perto da câmera
/// marca 45%, e a barra tem de poder dizer que aquilo ainda não é movimento.
const LIM_MIN: f64 = 0.0002;
const LIM_MAX: f64 = 1.0;
const PERIODOS_MIN: [i64; 6] = [1, 3, 5, 10, 15, 30];
const GRADES: [f64; 3] = [1.0, 0.5, 0.25];
const PASSOS_MS: [i64; 4] = [500, 1000, 2000, 5000];

fn limiar_do_slider(v: f64) -> f64 {
    let (a, b) = (LIM_MIN.ln(), LIM_MAX.ln());
    (a + (b - a) * ((1000.0 - v) / 1000.0)).exp()
}

fn slider_do_limiar(x: f64) -> f64 {
    let (a, b) = (LIM_MIN.ln(), LIM_MAX.ln());
    let x = x.clamp(LIM_MIN, LIM_MAX);
    (1000.0 - 1000.0 * (x.ln() - a) / (b - a)).round()
}

#[derive(Clone, Copy, PartialEq)]
enum Classe {
    Parado,
    Mexeu,
    Cena,
}

#[derive(Clone, Default)]
struct Amostra {
    ms: i64,
    score: f64,
    /// (esquerda, topo, direita, baixo) em 0..1 do quadro.
    caixa: Option<(f32, f32, f32, f32)>,
}

/// O que as duas pinturas (a curva e a caixa sobre o quadro) leem.
#[derive(Default)]
struct Curva {
    amostras: Vec<Amostra>,
    t0: i64,
    t1: i64,
    sel: Option<usize>,
    limiar: f64,
    cena: f64,
    /// O tamanho da imagem à vista (para achar onde ela fica com `contain`).
    img: (f32, f32),
    /// As zonas ignoradas da câmera (esquerda, topo, direita, baixo em 0..1 do quadro).
    zonas: Vec<(f32, f32, f32, f32)>,
    /// A zona sendo arrastada agora: (x0, y0, x1, y1) em 0..1.
    arraste: Option<(f32, f32, f32, f32)>,
}

/// Onde a imagem fica dentro de `r` com `contain`: (x, y, largura, altura). Sem imagem
/// ainda, a proporção 16:9 das câmeras.
fn area_da_imagem(r: RectF, img: (f32, f32)) -> RectF {
    let img = if img.0 > 0.0 && img.1 > 0.0 { img } else { (16.0, 9.0) };
    let k = (r.width / img.0).min(r.height / img.1);
    let (lw, lh) = (img.0 * k, img.1 * k);
    RectF { x: r.x + (r.width - lw) / 2.0, y: r.y + (r.height - lh) / 2.0, width: lw, height: lh }
}

/// As zonas no formato que a rota do ensaio aceita: `l,t,r,b;...`, ou `-` para nenhuma.
fn zonas_texto(z: &[(f32, f32, f32, f32)]) -> String {
    if z.is_empty() {
        return "-".into();
    }
    z.iter().map(|(l, t, r, b)| format!("{l:.4},{t:.4},{r:.4},{b:.4}")).collect::<Vec<_>>().join(";")
}

impl Curva {
    fn classe(&self, a: &Amostra) -> Classe {
        if a.score >= self.cena {
            Classe::Cena
        } else if a.score >= self.limiar {
            Classe::Mexeu
        } else {
            Classe::Parado
        }
    }
}

fn cor_da(c: Classe) -> Color {
    match c {
        Classe::Mexeu => Color::rgb(0x7e, 0xe2, 0xa8),
        Classe::Cena => Color::rgb(0xf2, 0xc1, 0x4e),
        Classe::Parado => Color::rgb(0x3f, 0x44, 0x47),
    }
}

fn passo_marcas(span: i64) -> i64 {
    for p in [10, 30, 60, 300, 600, 900, 1800, 3600] {
        if span / (p * 1000) <= 8 {
            return p * 1000;
        }
    }
    7_200_000
}

/// A curva: uma barrinha por quadro, em escala LOGARÍTMICA (os scores andam por ordens de
/// grandeza: o ruído fica em 0,01% e um vulto dá 45%), colorida pelo veredito de agora; as
/// duas fronteiras tracejadas (azul o limiar, âmbar a cena nova) e a posição escolhida.
fn pintar_curva(c: &mut dyn Canvas, r: RectF, g: &Curva) {
    c.fill_rect(r, 0.0, &Brush::Solid(Color::rgb(0x14, 0x14, 0x14)));
    if g.amostras.is_empty() || g.t1 <= g.t0 {
        return;
    }
    let (l, dt) = (r.width, (g.t1 - g.t0) as f32);
    let (y0, y1) = (r.y + 8.0, r.y + r.height - 18.0);
    let px = |ms: i64| r.x + l * (ms - g.t0) as f32 / dt;
    const PISO: f64 = 0.0001;
    let topo = g.amostras.iter().map(|a| a.score).fold(0.02f64, f64::max).max(g.cena) * 1.3;
    let (l0, l1) = (PISO.ln(), topo.ln());
    let py = |v: f64| y1 - (y1 - y0) * ((v.clamp(PISO, topo).ln() - l0) / (l1 - l0)) as f32;
    let larg = (l / g.amostras.len() as f32).max(1.0);
    for a in &g.amostras {
        let (x, y) = (px(a.ms), py(a.score));
        c.fill_rect(RectF { x: x - larg / 2.0, y, width: larg, height: (y1 - y).max(1.0) }, 0.0, &Brush::Solid(cor_da(g.classe(a))));
    }
    for (v, cor) in [(g.limiar, Color::rgb(0x8e, 0xd0, 0xf0)), (g.cena, Color::rgb(0xf2, 0xc1, 0x4e))] {
        let y = py(v) + 0.5;
        c.draw_line(PointF { x: r.x, y }, PointF { x: r.x + l, y }, &Stroke::new(Brush::Solid(cor), 1.0).dashed(vec![4.0, 3.0]));
    }
    let estilo = TextStyle { font: FontSpec { family: "Segoe UI".into(), size: 10.0, ..Default::default() }, color: Color::rgb(0xc2, 0xc7, 0xc9), ..Default::default() };
    let p = passo_marcas(g.t1 - g.t0);
    let mut m = (g.t0 + p - 1).div_euclid(p) * p;
    while m <= g.t1 {
        let x = px(m);
        c.fill_rect(RectF { x, y: y1, width: 1.0, height: 4.0 }, 0.0, &Brush::Solid(Color::rgb(0xc2, 0xc7, 0xc9)));
        let rot = if p < 60_000 { texto::hhmmss(m) } else { texto::hhmm(m) };
        c.draw_text(&rot, RectF { x: (x + 2.0).min(r.x + l - 50.0), y: y1 + 3.0, width: 60.0, height: 14.0 }, &estilo);
        m += p;
    }
    if let Some(a) = g.sel.and_then(|i| g.amostras.get(i)) {
        c.fill_rect(RectF { x: px(a.ms) - 1.0, y: r.y, width: 2.0, height: y1 - r.y }, 0.0, &Brush::Solid(Color::rgb(255, 255, 255)));
    }
}

/// Por cima do quadro, onde a imagem fica com `contain`: as zonas ignoradas (hachura
/// vermelha), a que está sendo arrastada e a caixa do que mudou.
fn pintar_caixa(c: &mut dyn Canvas, r: RectF, g: &Curva) {
    let a = area_da_imagem(r, g.img);
    let ret = |(l, t, rr, b): (f32, f32, f32, f32)| RectF { x: a.x + l * a.width, y: a.y + t * a.height, width: (rr - l) * a.width, height: (b - t) * a.height };
    let borda = Stroke::new(Brush::Solid(Color::rgb(0xff, 0x6b, 0x6b)), 1.5);
    for z in &g.zonas {
        c.fill_rect(ret(*z), 0.0, &Brush::Solid(Color::rgba(0xff, 0x40, 0x40, 0x55)));
        c.stroke_rect(ret(*z), 0.0, &borda);
    }
    if let Some((x0, y0, x1, y1)) = g.arraste {
        let z = (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1));
        c.fill_rect(ret(z), 0.0, &Brush::Solid(Color::rgba(0xff, 0x40, 0x40, 0x33)));
        c.stroke_rect(ret(z), 0.0, &borda.clone().dashed(vec![5.0, 3.0]));
    }
    let Some(s) = g.sel.and_then(|i| g.amostras.get(i)) else { return };
    let Some(caixa) = s.caixa else { return };
    if g.classe(s) != Classe::Mexeu || g.img.0 <= 0.0 || g.img.1 <= 0.0 {
        return;
    }
    c.stroke_rect(ret(caixa), 0.0, &Stroke::new(Brush::Solid(Color::rgb(0x7e, 0xe2, 0xa8)), 2.0));
}

/// Largura e altura de um JPEG, pelo cabeçalho do quadro (SOF0..SOF3).
fn tamanho_jpeg(b: &[u8]) -> Option<(f32, f32)> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            i += 1;
            continue;
        }
        let m = b[i + 1];
        if (0xC0..=0xC3).contains(&m) {
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as f32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as f32;
            return Some((w, h));
        }
        if m == 0xD8 || m == 0x01 || (0xD0..=0xD7).contains(&m) {
            i += 2;
            continue;
        }
        i += 2 + u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
    }
    None
}

fn indice_mais_perto<T: Copy + Into<f64>>(lista: &[T], v: f64) -> usize {
    lista.iter().enumerate().min_by(|a, b| ((*a.1).into() - v).abs().total_cmp(&((*b.1).into() - v).abs())).map_or(0, |(i, _)| i)
}

#[derive(Default)]
pub struct Data {
    camera: String,
    escopo: String,
    cameras: Vec<String>,
    /// O fim do que está gravado, por câmera: o começo padrão não cai no vazio.
    fim_gravado: HashMap<String, i64>,
    /// A emenda dos eventos (analytics.mergeGapMs): avistamentos próximos viram um evento.
    emenda_ms: i64,
    curva: Rc<RefCell<Curva>>,
    pintura: bool,
    versao: i64,
    ocupado: bool,
    geracao: u64,
    /// Marcando zonas: o toque sobre a imagem desenha em vez de passar.
    marcando: bool,
}

#[allow(non_snake_case)]
impl FraDeteccao {
    /// Abre a sintonia de `camera`; com `de`/`ate`, o trecho já vem escolhido (de um evento,
    /// do player). Nada é analisado sozinho: analisar é coisa que se pede.
    pub fn abrir(&mut self, ui: &mut Ui, camera: &str, escopo: &str, de: i64, ate: i64) {
        self.ligar_pinturas(ui);
        self.data.camera = camera.to_owned();
        self.data.escopo = escopo.to_owned();
        self.data.geracao += 1;
        self.data.ocupado = false;
        self.btnAnalisar.set_enabled(ui, true);
        {
            let mut g = self.data.curva.borrow_mut();
            *g = Curva { limiar: g.limiar, cena: g.cena, ..Default::default() };
        }
        self.limpar_quadro(ui);
        self.lblSelo.set_text(ui, "escolha o trecho e toque em Analisar");
        self.lblResumo.set_text(ui, "—");
        self.msg(ui, "", false);
        if de > 0 && ate > de {
            let min = (ate - de) as f64 / 60_000.0;
            self.segPeriodo.set_item_index(ui, indice_mais_perto(&PERIODOS_MIN.map(|m| m as f64), min) as i64);
            self.por_inicio(ui, de);
        }
        let ger = self.data.geracao;
        let tem_trecho = de > 0 && ate > de;
        let uri = nucleo::api("/api/cameras", escopo);
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao != ger {
                return;
            }
            let j = r.json_value();
            f.data.cameras.clear();
            f.data.fim_gravado.clear();
            for c in j["cameras"].as_array().cloned().unwrap_or_default() {
                let Some(n) = c["name"].as_str() else { continue };
                if let Some(fim) = c["lastMs"].as_i64() {
                    f.data.fim_gravado.insert(n.to_owned(), fim);
                }
                f.data.cameras.push(n.to_owned());
            }
            if f.data.camera.is_empty() {
                f.data.camera = f.data.cameras.first().cloned().unwrap_or_default();
            }
            let nomes = f.data.cameras.clone();
            f.cbCamera.set_items(ui, &nomes);
            if let Some(i) = nomes.iter().position(|n| *n == f.data.camera) {
                f.cbCamera.set_item_index(ui, i as i64);
            }
            if !tem_trecho {
                f.inicio_padrao(ui);
            }
        });
        self.carregar_ajustes(ui);
        self.mostrar_valores(ui);
        self.marcar(ui, false);
        self.carregar_zonas(ui);
    }

    /// As zonas ignoradas que o servidor tem para a câmera escolhida.
    fn carregar_zonas(&mut self, ui: &mut Ui) {
        {
            let mut g = self.data.curva.borrow_mut();
            g.zonas.clear();
            g.arraste = None;
        }
        self.resumo_zonas(ui);
        if self.data.camera.is_empty() {
            return;
        }
        let uri = nucleo::api(&format!("/api/motion/zones?camera={}", nucleo::enc(&self.data.camera)), &self.data.escopo);
        let (ger, cam) = (self.data.geracao, self.data.camera.clone());
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao != ger || f.data.camera != cam || r.status != 200 {
                return;
            }
            let j = r.json_value();
            let n = |z: &Value, k: &str| z[k].as_f64().unwrap_or(0.0) as f32;
            f.data.curva.borrow_mut().zonas = j["zones"].as_array().map(|a| a.iter().map(|z| (n(z, "l"), n(z, "t"), n(z, "r"), n(z, "b"))).collect()).unwrap_or_default();
            f.resumo_zonas(ui);
            f.repintar(ui);
        });
    }

    fn resumo_zonas(&mut self, ui: &mut Ui) {
        let n = self.data.curva.borrow().zonas.len();
        let t = if self.data.marcando {
            "Arraste sobre a imagem para cobrir o que não deve contar como movimento (árvore ao vento, lâmpada com insetos); toque numa zona para tirá-la.".to_owned()
        } else {
            match n {
                0 => String::new(),
                1 => "1 zona ignorada".to_owned(),
                n => format!("{n} zonas ignoradas"),
            }
        };
        self.lblZonas.set_text(ui, &t);
    }

    /// Liga ou desliga o modo de marcar zonas. Para marcar é preciso ver a câmera: sem
    /// quadro na tela, pede o do início do trecho.
    fn marcar(&mut self, ui: &mut Ui, ligar: bool) {
        self.data.marcando = ligar;
        self.btnZonas.set_text(ui, if ligar { "Pronto" } else { "Marcar zonas ignoradas" });
        self.btnLimparZonas.set_visible(ui, ligar);
        if let Some(b) = ui.control_mut(self.pnlCaixa.id) {
            b.set_hit_test(ligar);
        }
        self.data.curva.borrow_mut().arraste = None;
        self.resumo_zonas(ui);
        self.repintar(ui);
        let sem_imagem = self.data.curva.borrow().img.0 <= 0.0;
        if ligar && sem_imagem {
            if let Some(ms) = self.inicio(ui) {
                self.pedir_quadro(ui, ms, None);
            }
        }
    }

    /// Um ponto do painel em 0..1 da imagem.
    fn ponto_na_imagem(&self, ui: &Ui, p: PointF) -> (f32, f32) {
        let (w, h) = crate::tamanho(ui, self.pnlCaixa.id);
        let a = area_da_imagem(RectF { x: 0.0, y: 0.0, width: w, height: h }, self.data.curva.borrow().img);
        (((p.x - a.x) / a.width.max(1.0)).clamp(0.0, 1.0), ((p.y - a.y) / a.height.max(1.0)).clamp(0.0, 1.0))
    }

    /// As zonas mudaram: valem no próximo Analisar e só vão ao servidor no Aplicar.
    fn zonas_mudaram(&mut self, ui: &mut Ui) {
        self.resumo_zonas(ui);
        self.repintar(ui);
        self.msg(ui, "zonas alteradas: Analisar mostra o efeito; Aplicar no servidor grava", false);
    }

    fn limpar_quadro(&mut self, ui: &mut Ui) {
        if let Some(iv) = ui.get_mut::<ImageView>(self.imgQuadro.id) {
            iv.set_picture(None);
        }
    }

    fn ligar_pinturas(&mut self, ui: &mut Ui) {
        if self.data.pintura {
            return;
        }
        self.data.pintura = true;
        let g = self.data.curva.clone();
        ui.on_paint(self.pnlCurva.id, move |c, ctx, _| pintar_curva(c, ctx.rect, &g.borrow()));
        let g = self.data.curva.clone();
        ui.on_paint(self.pnlCaixa.id, move |c, ctx, _| pintar_caixa(c, ctx.rect, &g.borrow()));
        // Arrastar na curva e na imagem é gesto da tela, não rolagem.
        for id in [self.pnlCurva.id, self.pnlCaixa.id] {
            if let Some(b) = ui.control_mut(id) {
                b.set_pan_on_touch(false);
            }
        }
    }

    /// As pinturas leem o estado de fora: mexer numa propriedade avisa que mudou.
    fn repintar(&mut self, ui: &mut Ui) {
        self.data.versao += 1;
        self.pnlCurva.set_tag(ui, self.data.versao);
        self.pnlCaixa.set_tag(ui, self.data.versao);
        ui.damage(self.pnlCurva.id);
        ui.damage(self.pnlCaixa.id);
    }

    fn msg(&mut self, ui: &mut Ui, t: &str, erro: bool) {
        self.lblMsg.set_text(ui, t);
        self.lblMsg.set_color(ui, ColorRef::token(if erro { "danger" } else { "text_muted" }));
    }

    fn periodo_ms(&self, ui: &Ui) -> i64 {
        PERIODOS_MIN.get(self.segPeriodo.item_index(ui).max(0) as usize).copied().unwrap_or(3) * 60_000
    }

    fn passo_ms(&self, ui: &Ui) -> i64 {
        PASSOS_MS.get(self.segPasso.item_index(ui).max(0) as usize).copied().unwrap_or(2000)
    }

    fn grade(&self, ui: &Ui) -> f64 {
        GRADES.get(self.segGrade.item_index(ui).max(0) as usize).copied().unwrap_or(1.0)
    }

    fn por_inicio(&mut self, ui: &mut Ui, utc_ms: i64) {
        let dt = DateTime::from_unix_local(utc_ms.div_euclid(1000), 0);
        self.dtInicio.set_date_time(ui, dt);
    }

    fn inicio(&self, ui: &Ui) -> Option<i64> {
        let dt = self.dtInicio.date_time(ui)?;
        let local = dt.to_unix() * 1000;
        Some(local - vms_core::clock::local_offset_ms(local))
    }

    /// Os últimos N minutos, um minuto atrás da ponta (ela ainda está gravando) e nunca
    /// depois do fim do que existe.
    fn inicio_padrao(&mut self, ui: &mut Ui) {
        let mut ate = texto::agora_ms() - 60_000;
        if let Some(&fim) = self.data.fim_gravado.get(&self.data.camera) {
            ate = ate.min(fim);
        }
        let p = self.periodo_ms(ui);
        self.por_inicio(ui, ate - p);
    }

    /// Os ajustes que o servidor está usando AGORA: partir deles evita mexer achando que se
    /// partiu do que vale. O passo também — com o servidor em 0,5 s e a tela em 2 s, o
    /// mesmo trecho dá scores muito diferentes.
    fn carregar_ajustes(&mut self, ui: &mut Ui) {
        let uri = nucleo::api("/api/settings", &self.data.escopo);
        let ger = self.data.geracao;
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao != ger {
                return;
            }
            let j = r.json_value();
            let mut m: HashMap<String, String> = HashMap::new();
            for s in j["settings"].as_array().cloned().unwrap_or_default() {
                let v = match &s["value"] {
                    Value::String(t) => t.clone(),
                    o => o.to_string(),
                };
                m.insert(s["key"].as_str().unwrap_or("").to_owned(), v);
            }
            let num = |k: &str| m.get(k).and_then(|v| v.trim().parse::<f64>().ok());
            if let Some(v) = num("analytics.motionThreshold").filter(|v| *v > 0.0) {
                f.tbLimiar.set_value(ui, slider_do_limiar(v));
            }
            if let Some(v) = num("analytics.sceneChangeThreshold").filter(|v| *v > 0.0) {
                f.tbCena.set_value(ui, (v * 100.0).round());
            }
            if let Some(v) = num("analytics.gridScale").filter(|v| *v > 0.0 && *v <= 1.0) {
                f.segGrade.set_item_index(ui, indice_mais_perto(&GRADES, v) as i64);
            }
            if let Some(v) = num("analytics.cellDelta").filter(|v| *v > 0.0) {
                f.tbDelta.set_value(ui, v.round());
            }
            if let Some(v) = num("analytics.stepMs").filter(|v| *v > 0.0) {
                f.segPasso.set_item_index(ui, indice_mais_perto(&PASSOS_MS.map(|p| p as f64), v) as i64);
            }
            f.data.emenda_ms = num("analytics.mergeGapMs").map_or(8000, |v| v as i64);
            f.mostrar_valores(ui);
        });
    }

    /// Os números ao lado das barras, e a curva recolorida com eles.
    fn mostrar_valores(&mut self, ui: &mut Ui) {
        let lim = limiar_do_slider(self.tbLimiar.value(ui));
        let cena = self.tbCena.value(ui) / 100.0;
        self.lblSensValor.set_text(ui, &format!("{:.2}%", lim * 100.0));
        self.lblCenaValor.set_text(ui, &format!("{:.0}%", cena * 100.0));
        self.lblDeltaValor.set_text(ui, &format!("{} de 255", self.tbDelta.value(ui).round() as i64));
        {
            let mut g = self.data.curva.borrow_mut();
            g.limiar = lim;
            g.cena = cena;
        }
        self.resumo(ui);
        self.selo(ui);
        self.repintar(ui);
    }

    fn resumo(&mut self, ui: &mut Ui) {
        let g = self.data.curva.borrow();
        if g.amostras.is_empty() {
            drop(g);
            self.lblResumo.set_text(ui, "—");
            return;
        }
        let emenda = if self.data.emenda_ms > 0 { self.data.emenda_ms } else { 8000 };
        let (mut mexeu, mut cena, mut eventos, mut ultimo) = (0, 0, 0, i64::MIN / 2);
        for a in &g.amostras {
            match g.classe(a) {
                Classe::Cena => cena += 1,
                Classe::Mexeu => {
                    mexeu += 1;
                    if a.ms - ultimo > emenda {
                        eventos += 1;
                    }
                    ultimo = a.ms;
                }
                Classe::Parado => {}
            }
        }
        let total = g.amostras.len();
        drop(g);
        let mut t = if eventos == 1 { "1 evento sairia".to_owned() } else { format!("{eventos} eventos sairiam") };
        t.push_str(&format!(" deste trecho — {mexeu} de {total} quadros acima do limiar"));
        if cena > 0 {
            t.push_str(&format!(", {cena} descartados como cena nova"));
        }
        self.lblResumo.set_text(ui, &t);
    }

    /// O veredito do quadro escolhido, sobre a imagem.
    fn selo(&mut self, ui: &mut Ui) {
        let g = self.data.curva.borrow();
        let Some(a) = g.sel.and_then(|i| g.amostras.get(i)) else { return };
        let (txt, cor) = match g.classe(a) {
            Classe::Mexeu => ("MOVIMENTO", "ok"),
            Classe::Cena => ("cena nova", "warning"),
            Classe::Parado => ("parado", "text"),
        };
        let t = format!("{}  ·  {txt}  ·  {:.2}%", texto::hhmmss(a.ms), a.score * 100.0);
        drop(g);
        self.lblSelo.set_text(ui, &t);
        self.lblSelo.set_color(ui, ColorRef::token(cor));
    }

    /// Escolhe o quadro `i` e pede a imagem daquele instante.
    fn escolher(&mut self, ui: &mut Ui, i: usize) {
        let ms = {
            let mut g = self.data.curva.borrow_mut();
            let Some(a) = g.amostras.get(i) else { return };
            let ms = a.ms;
            g.sel = Some(i);
            ms
        };
        self.selo(ui);
        self.repintar(ui);
        self.pedir_quadro(ui, ms, Some(i));
    }

    /// A miniatura do servidor no instante `ms`; `sel`, o quadro da curva que a pediu (se
    /// outro foi escolhido enquanto isso, esta chega tarde e não entra).
    fn pedir_quadro(&mut self, ui: &mut Ui, ms: i64, sel: Option<usize>) {
        let uri = nucleo::api(&format!("/api/thumb?camera={}&ms={ms}", nucleo::enc(&self.data.camera)), &self.data.escopo);
        let ger = self.data.geracao;
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao != ger || f.data.curva.borrow().sel != sel {
                return;
            }
            if r.status != 200 || r.body.is_empty() {
                f.limpar_quadro(ui);
                return;
            }
            f.data.curva.borrow_mut().img = tamanho_jpeg(&r.body).unwrap_or((16.0, 9.0));
            if let Some(iv) = ui.get_mut::<ImageView>(f.imgQuadro.id) {
                iv.set_picture(Some(Image::encoded(r.body)));
            }
            f.repintar(ui);
        });
    }

    fn analisar(&mut self, ui: &mut Ui) {
        if self.data.ocupado {
            return;
        }
        if self.data.camera.is_empty() {
            self.msg(ui, "escolha uma câmera", true);
            return;
        }
        let Some(de) = self.inicio(ui) else {
            self.msg(ui, "informe o início completo: dia, hora, minuto e segundo", true);
            return;
        };
        let ate = de + self.periodo_ms(ui);
        let passo = self.passo_ms(ui);
        let (lim, cena) = {
            let g = self.data.curva.borrow();
            (g.limiar, g.cena)
        };
        let uri = nucleo::api(
            &format!(
                "/api/motion/probe?camera={}&fromMs={de}&toMs={ate}&stepMs={passo}&threshold={lim}&sceneThreshold={cena}&gridScale={}&cellDelta={}&zones={}",
                nucleo::enc(&self.data.camera),
                self.grade(ui),
                self.tbDelta.value(ui).round() as i64,
                nucleo::enc(&zonas_texto(&self.data.curva.borrow().zonas))
            ),
            &self.data.escopo,
        );
        self.data.ocupado = true;
        self.data.geracao += 1;
        let ger = self.data.geracao;
        self.btnAnalisar.set_enabled(ui, false);
        self.msg(ui, &format!("analisando {} a {} no servidor...", texto::hhmmss(de), texto::hhmmss(ate)), false);
        self.lblSelo.set_text(ui, "analisando...");
        self.lblSelo.set_color(ui, ColorRef::token("text"));
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao != ger {
                return;
            }
            f.data.ocupado = false;
            f.btnAnalisar.set_enabled(ui, true);
            let j = match nucleo::json_ou_erro(&r) {
                Ok(j) => j,
                Err((_, e)) => {
                    f.msg(ui, &e, true);
                    f.lblSelo.set_text(ui, "a análise falhou");
                    return;
                }
            };
            let amostras: Vec<Amostra> = j["samples"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|s| Amostra {
                            ms: s["ms"].as_i64().unwrap_or(0),
                            score: s["score"].as_f64().unwrap_or(0.0),
                            caixa: s.get("box").filter(|b| b.is_object()).map(|b| {
                                let n = |k: &str| b[k].as_f64().unwrap_or(0.0) as f32;
                                (n("l"), n("t"), n("r"), n("b"))
                            }),
                        })
                        .collect()
                })
                .unwrap_or_default();
            if amostras.is_empty() {
                let motivo = j["walkEnd"].as_str().filter(|m| !m.is_empty()).map(|m| format!(" ({m})")).unwrap_or_default();
                f.msg(ui, &format!("nenhum quadro analisado nesse trecho{motivo}"), true);
                f.lblSelo.set_text(ui, "sem gravação nesse trecho");
                f.data.curva.borrow_mut().amostras.clear();
                f.resumo(ui);
                f.repintar(ui);
                return;
            }
            let n = amostras.len();
            let esp = if n > 1 { (amostras[n - 1].ms - amostras[0].ms) / (n as i64 - 1) } else { passo };
            {
                let mut g = f.data.curva.borrow_mut();
                g.t0 = amostras[0].ms - esp;
                g.t1 = amostras[n - 1].ms + esp;
                g.amostras = amostras;
                g.sel = None;
            }
            f.msg(ui, &format!("{n} quadros  ·  um a cada {:.1} s  ·  {} ms no servidor", esp as f64 / 1000.0, j["elapsedMs"].as_i64().unwrap_or(0)), false);
            f.resumo(ui);
            f.escolher(ui, 0);
        });
    }

    /// Depois dos parâmetros, as zonas da câmera: na rota delas, que também avisa a análise.
    fn gravar_zonas(&mut self, ui: &mut Ui, antes: String, erro: bool) {
        let zonas: Vec<Value> = self.data.curva.borrow().zonas.iter().map(|(l, t, r, b)| json!({ "l": l, "t": t, "r": r, "b": b })).collect();
        let corpo = json!({ "camera": self.data.camera, "zones": zonas });
        let uri = nucleo::api("/api/motion/zones", &self.data.escopo);
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "POST", uri, corpo.to_string().into_bytes(), move |f, ui, r| match nucleo::json_ou_erro(&r) {
            Ok(j) => {
                let n = j["saved"].as_i64().unwrap_or(0);
                let z = match n {
                    0 => "sem zonas ignoradas".to_owned(),
                    1 => "1 zona ignorada".to_owned(),
                    n => format!("{n} zonas ignoradas"),
                };
                f.msg(ui, &format!("{antes}  ·  {z} em {}", f.data.camera), erro);
            }
            Err((_, e)) => f.msg(ui, &format!("{antes}  ·  as zonas não foram gravadas: {e}"), true),
        });
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraDeteccao {
    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        // Uma análise em curso não pinta mais nada depois de sair.
        self.data.geracao += 1;
        navegar(ui, sender.id, Ir::VoltarDaDeteccao);
    }

    pub fn cbCamera_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        let i = self.cbCamera.item_index(ui);
        if let Some(n) = (i >= 0).then(|| self.data.cameras.get(i as usize).cloned()).flatten() {
            if n != self.data.camera {
                self.data.camera = n;
                estado::com(|e| e.cam_atual = self.data.camera.clone());
                self.inicio_padrao(ui);
                // Outra câmera, outra imagem e outras zonas.
                {
                    let mut g = self.data.curva.borrow_mut();
                    g.amostras.clear();
                    g.sel = None;
                    g.img = (0.0, 0.0);
                }
                self.limpar_quadro(ui);
                self.resumo(ui);
                self.carregar_zonas(ui);
                if self.data.marcando {
                    if let Some(ms) = self.inicio(ui) {
                        self.pedir_quadro(ui, ms, None);
                    }
                }
            }
        }
    }

    pub fn btnAnalisar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.analisar(ui);
    }

    pub fn tbLimiar_change(&mut self, ui: &mut Ui, sender: crate::generated::TrackBar, value: f64) {
        let _ = (sender, value);
        self.mostrar_valores(ui);
    }

    pub fn tbCena_change(&mut self, ui: &mut Ui, sender: crate::generated::TrackBar, value: f64) {
        let _ = (sender, value);
        self.mostrar_valores(ui);
    }

    pub fn tbDelta_change(&mut self, ui: &mut Ui, sender: crate::generated::TrackBar, value: f64) {
        let _ = (sender, value);
        self.mostrar_valores(ui);
    }

    pub fn segGrade_change(&mut self, ui: &mut Ui, sender: crate::generated::SegmentedControl, value: i64) {
        let _ = (ui, sender, value);
    }

    pub fn segPasso_change(&mut self, ui: &mut Ui, sender: crate::generated::SegmentedControl, value: i64) {
        let _ = (ui, sender, value);
    }

    /// Pela rota de parâmetros, que só aceita chaves que já existem e avisa a análise: os
    /// ajustes valem na hora, sem reiniciar o servidor.
    pub fn btnAplicar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let (lim, cena) = {
            let g = self.data.curva.borrow();
            (g.limiar, g.cena)
        };
        let corpo = json!({
            "analytics.motionThreshold": format!("{lim:.6}"),
            "analytics.sceneChangeThreshold": format!("{cena:.3}"),
            "analytics.gridScale": format!("{:.3}", self.grade(ui)),
            "analytics.cellDelta": (self.tbDelta.value(ui).round() as i64).to_string(),
            "analytics.stepMs": self.passo_ms(ui).to_string(),
        });
        self.msg(ui, "gravando...", false);
        let uri = nucleo::api("/api/settings", &self.data.escopo);
        nucleo::pedir::<FraDeteccao>(ui, self.form.id, "POST", uri, corpo.to_string().into_bytes(), |f, ui, r| {
            let j = match nucleo::json_ou_erro(&r) {
                Ok(j) => j,
                Err((_, e)) => {
                    f.msg(ui, &format!("não consegui gravar: {e}"), true);
                    return;
                }
            };
            let recusadas: Vec<String> = j["unknown"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()).unwrap_or_default();
            let mut t = format!("{} parâmetros gravados", j["saved"].as_i64().unwrap_or(0));
            if let Some(n) = j["note"].as_str().filter(|n| !n.is_empty()) {
                t.push_str(&format!("  ·  {n}"));
            }
            if !recusadas.is_empty() {
                t.push_str(&format!("  ·  {} recusados: {}", recusadas.len(), recusadas.join(", ")));
            }
            f.msg(ui, &t, !recusadas.is_empty());
            f.gravar_zonas(ui, t, !recusadas.is_empty());
        });
    }

    /// Ir ao ponto tocado na curva: é assim que se vai ver o que foi aquele pico.
    pub fn pnlCurva_down(&mut self, ui: &mut Ui, sender: crate::generated::Panel, value: aylis::prelude::PointerEvent) {
        let largura = crate::tamanho(ui, sender.id).0.max(1.0);
        let i = {
            let g = self.data.curva.borrow();
            if g.amostras.is_empty() {
                return;
            }
            let ms = g.t0 + ((g.t1 - g.t0) as f64 * (value.position.x / largura).clamp(0.0, 1.0) as f64) as i64;
            g.amostras.iter().enumerate().min_by_key(|(_, a)| (a.ms - ms).abs()).map_or(0, |(i, _)| i)
        };
        self.escolher(ui, i);
    }

    /// Marcando zonas: o dedo começa um retângulo ali.
    pub fn pnlCaixa_down(&mut self, ui: &mut Ui, sender: crate::generated::Panel, value: aylis::prelude::PointerEvent) {
        let _ = sender;
        if !self.data.marcando {
            return;
        }
        let (x, y) = self.ponto_na_imagem(ui, value.position);
        self.data.curva.borrow_mut().arraste = Some((x, y, x, y));
        self.repintar(ui);
    }

    pub fn pnlCaixa_move(&mut self, ui: &mut Ui, sender: crate::generated::Panel, value: aylis::prelude::PointerEvent) {
        let _ = sender;
        if self.data.curva.borrow().arraste.is_none() {
            return;
        }
        let (x, y) = self.ponto_na_imagem(ui, value.position);
        if let Some(a) = self.data.curva.borrow_mut().arraste.as_mut() {
            (a.2, a.3) = (x, y);
        }
        self.repintar(ui);
    }

    /// Soltou: um retângulo de verdade vira zona; um toque (quase sem arrastar) tira a
    /// zona que estiver debaixo dele.
    pub fn pnlCaixa_up(&mut self, ui: &mut Ui, sender: crate::generated::Panel, value: aylis::prelude::PointerEvent) {
        let _ = sender;
        let Some((x0, y0, _, _)) = self.data.curva.borrow_mut().arraste.take() else { return };
        let (x1, y1) = self.ponto_na_imagem(ui, value.position);
        {
            let mut g = self.data.curva.borrow_mut();
            if (x1 - x0).abs() < 0.02 && (y1 - y0).abs() < 0.02 {
                if let Some(i) = g.zonas.iter().rposition(|&(l, t, r, b)| x1 >= l && x1 <= r && y1 >= t && y1 <= b) {
                    g.zonas.remove(i);
                }
            } else {
                g.zonas.push((x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)));
            }
        }
        self.zonas_mudaram(ui);
    }

    pub fn btnZonas_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let ligar = !self.data.marcando;
        self.marcar(ui, ligar);
    }

    pub fn btnLimparZonas_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.data.curva.borrow().zonas.is_empty() {
            return;
        }
        self.data.curva.borrow_mut().zonas.clear();
        self.zonas_mudaram(ui);
    }
}
