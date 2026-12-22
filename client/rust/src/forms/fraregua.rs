//! Os eventos do form fraRegua: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// A régua do dia: faixas gravadas em azul, buracos em cinza, os eventos (amarelo) e as
// interações — PTZ e fala — (lilás) em cima, e a posição atual. A janela de tempo não é o
// dia inteiro: abre na última hora, e a roda, o arrasto e o duplo clique mudam ela.

use std::cell::RefCell;
use std::rc::Rc;

use crate::estado::Dia;
use crate::generated::principal::{Ir, navegar};
use crate::generated::{FraPlayer, FraRegua};
use crate::texto;

const JANELA_INICIAL_MS: i64 = 3_600_000;
const JANELA_MINIMA_MS: i64 = 10_000;
/// Quanto perto do indicador o ponteiro precisa cair para arrastar ELE.
const PEGA_PX: f32 = 16.0;

/// O que a pintura lê.
#[derive(Default)]
struct Regua {
    dia: Option<Dia>,
    t0: i64,
    t1: i64,
    /// A régua segue o indicador — ou não, quando quem comanda a janela é o usuário.
    seguindo: bool,
    segmentos: Vec<(i64, i64)>,
    eventos: Vec<(i64, i64)>,
    interacoes: Vec<(i64, i64)>,
    pos: i64,
}

impl Regua {
    /// Não deixa a janela sair do dia nem encolher demais.
    fn limitar(&mut self) {
        let Some(d) = &self.dia else { return };
        let total = d.fim_ms - d.inicio_ms;
        let span = total.min(JANELA_MINIMA_MS.max(self.t1 - self.t0));
        let (mut t0, mut t1) = (self.t0, self.t0 + span);
        if t1 > d.fim_ms {
            t1 = d.fim_ms;
            t0 = t1 - span;
        }
        if t0 < d.inicio_ms {
            t0 = d.inicio_ms;
            t1 = t0 + span;
        }
        self.t0 = t0;
        self.t1 = t1;
    }

    fn ms_no_x(&self, x: f32, largura: f32) -> i64 {
        self.t0 + ((self.t1 - self.t0) as f64 * (x / largura.max(1.0)) as f64) as i64
    }

    fn x_de(&self, ms: i64, largura: f32) -> f32 {
        largura * (ms - self.t0) as f32 / (self.t1 - self.t0).max(1) as f32
    }

    /// Amplia mantendo parado o instante sob o ponteiro.
    fn zoom(&mut self, fator: f64, fixo: i64) {
        let Some(d) = &self.dia else { return };
        self.seguindo = false;
        let span0 = (self.t1 - self.t0).max(1);
        let f = (fixo - self.t0) as f64 / span0 as f64;
        let span = ((d.fim_ms - d.inicio_ms) as f64).min((JANELA_MINIMA_MS as f64).max(span0 as f64 * fator)) as i64;
        self.t0 = fixo - (f * span as f64) as i64;
        self.t1 = self.t0 + span;
        self.limitar();
    }

    /// A posição saiu da janela: ela acompanha, se ninguém estiver comandando.
    fn seguir(&mut self) {
        if self.dia.is_none() || self.pos == 0 {
            return;
        }
        if self.pos >= self.t0 && self.pos <= self.t1 {
            self.seguindo = true;
            return;
        }
        if !self.seguindo {
            return;
        }
        let span = self.t1 - self.t0;
        self.t0 = self.pos - span * 3 / 4;
        self.t1 = self.t0 + span;
        self.limitar();
    }
}

/// De quanto em quanto marcar a hora, para caberem umas poucas marcas legíveis.
fn passo(span: i64) -> i64 {
    for p in [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 10800, 21600, 43200] {
        if span / (p * 1000) <= 8 {
            return p * 1000;
        }
    }
    86_400_000
}

fn pintar(c: &mut dyn Canvas, r: RectF, g: &Regua) {
    let Some(dia) = &g.dia else { return };
    let (l, t0, dt) = (r.width, g.t0, (g.t1 - g.t0).max(1));
    let x = |ms: i64| r.x + l * (ms - t0) as f32 / dt as f32;
    let faixa = |c: &mut dyn Canvas, a: f32, b: f32, y: f32, h: f32, minimo: f32, cor: Color| {
        let a2 = a.max(r.x);
        let b2 = b.min(r.x + l);
        if b2 < r.x - 2.0 || a2 > r.x + l + 2.0 {
            return;
        }
        c.fill_rect(RectF { x: a2, y: r.y + y, width: (b2 - a2).max(minimo), height: h }, 0.0, &Brush::Solid(cor));
    };
    faixa(c, r.x, r.x + l, 16.0, 16.0, 0.0, Color::rgb(0x33, 0x33, 0x33));
    for &(a, b) in &g.segmentos {
        faixa(c, x(a), x(b), 16.0, 16.0, 1.0, Color::rgb(0x8e, 0xd0, 0xf0));
    }
    // Eventos: um tracinho por avistamento, na faixa de cima.
    for &(a, b) in &g.eventos {
        faixa(c, x(a), x(b.max(a)), 6.0, 6.0, 2.0, Color::rgb(0xf2, 0xc1, 0x4e));
    }
    // Interações (PTZ e fala): na faixa fina acima dos eventos.
    for &(a, b) in &g.interacoes {
        faixa(c, x(a), x(b.max(a)), 1.0, 4.0, 2.0, Color::rgb(0xd4, 0xa4, 0xf5));
    }
    // Marcas de hora, alinhadas à meia-noite local para cair em número redondo.
    let p = passo(dt);
    let estilo = TextStyle { font: FontSpec { family: "Segoe UI".into(), size: 10.0, ..Default::default() }, color: Color::rgb(0xc2, 0xc7, 0xc9), ..Default::default() };
    let mut m = dia.inicio_ms + ((t0 - dia.inicio_ms) as f64 / p as f64).ceil() as i64 * p;
    // Onde o último rótulo escrito termina: o seguinte que não couber depois dele fica só
    // com o tracinho (o da ponta direita, empurrado para dentro da régua, caía em cima do
    // anterior: "03:5004:00" embaralhado).
    let mut fim_anterior = f32::MIN;
    while m <= g.t1 {
        let px = x(m);
        c.fill_rect(RectF { x: px, y: r.y + 34.0, width: 1.0, height: 4.0 }, 0.0, &Brush::Solid(Color::rgb(0xc2, 0xc7, 0xc9)));
        let rotulo = if p < 60_000 { texto::hhmmss(m) } else { texto::hhmm(m) };
        // Largura aproximada do texto de 10 px (dígitos e ":" têm ~6 px).
        let largura = rotulo.chars().count() as f32 * 6.0;
        let tx = (px + 2.0).min(r.x + l - largura);
        if tx >= fim_anterior + 6.0 {
            c.draw_text(&rotulo, RectF { x: tx, y: r.y + 38.0, width: largura + 20.0, height: 14.0 }, &estilo);
            fim_anterior = tx + largura;
        }
        m += p;
    }
    if g.pos >= g.t0 && g.pos <= g.t1 {
        c.fill_rect(RectF { x: x(g.pos) - 1.0, y: r.y + 12.0, width: 2.0, height: 24.0 }, 0.0, &Brush::Solid(Color::rgb(255, 255, 255)));
    }
}

#[derive(Default)]
pub struct Data {
    regua: Rc<RefCell<Regua>>,
    pintura: bool,
    /// O gesto em curso: deslocar a janela, ou puxar o indicador.
    apertado: bool,
    puxando: bool,
    x0: f32,
    t0_ini: i64,
    andou: f32,
    versao: i64,
}

impl FraRegua {
    fn largura(&self, ui: &Ui) -> f32 {
        crate::tamanho(ui, self.pnlRegua.id).0.max(1.0)
    }

    fn repintar(&mut self, ui: &mut Ui) {
        if !self.data.pintura {
            self.data.pintura = true;
            let g = self.data.regua.clone();
            ui.on_paint(self.pnlRegua.id, move |c, ctx, _base| pintar(c, ctx.rect, &g.borrow()));
            // No toque, o arrasto do dedo viraria rolagem (roda com `touch`) e não chegaria
            // como down/move/up: desligado, o dedo desloca a janela e puxa o indicador
            // como o mouse.
            if let Some(b) = ui.control_mut(self.pnlRegua.id) {
                b.set_pan_on_touch(false);
            }
        }
        // A pintura lê o estado de fora: mexer numa propriedade avisa que mudou.
        self.data.versao += 1;
        self.pnlRegua.set_tag(ui, self.data.versao);
        ui.damage(self.pnlRegua.id);
    }

    /// Abre o dia: a janela nasce em volta do instante pedido, ou na última hora gravada.
    pub fn abrir(&mut self, ui: &mut Ui, dia: Dia, ms: Option<i64>) {
        {
            let mut g = self.data.regua.borrow_mut();
            let agora = texto::agora_ms();
            if let Some(ms) = ms {
                g.t0 = dia.inicio_ms.max(ms - JANELA_INICIAL_MS / 2);
                g.t1 = dia.fim_ms.min(g.t0 + JANELA_INICIAL_MS);
            } else {
                let mut fim = dia.fim_ms.min(agora);
                if fim <= dia.inicio_ms {
                    fim = dia.fim_ms;
                }
                g.t0 = dia.inicio_ms.max(fim - JANELA_INICIAL_MS);
                g.t1 = fim;
            }
            g.dia = Some(dia);
            g.seguindo = true;
            g.segmentos.clear();
            g.eventos.clear();
            g.interacoes.clear();
            g.pos = 0;
        }
        self.repintar(ui);
    }

    pub fn fechar(&mut self, ui: &mut Ui) {
        self.data.regua.borrow_mut().dia = None;
        self.repintar(ui);
    }

    /// O dia gravado vai até `fim` agora. Se a janela mostrava o fim, ela anda junto.
    pub fn estender(&mut self, ui: &mut Ui, fim: i64) {
        {
            let mut g = self.data.regua.borrow_mut();
            let Some(d) = g.dia.as_mut() else { return };
            if fim <= d.fim_ms {
                return;
            }
            let antigo = d.fim_ms;
            d.fim_ms = fim;
            if g.seguindo && g.t1 >= antigo && !self.data.apertado {
                let span = g.t1 - g.t0;
                g.t1 = fim;
                g.t0 = fim - span;
                g.limitar();
            }
        }
        self.repintar(ui);
    }

    pub fn set_segmentos(&mut self, ui: &mut Ui, v: Vec<(i64, i64)>) {
        self.data.regua.borrow_mut().segmentos = v;
        self.repintar(ui);
    }

    pub fn set_eventos(&mut self, ui: &mut Ui, v: Vec<(i64, i64)>) {
        self.data.regua.borrow_mut().eventos = v;
        self.repintar(ui);
    }

    pub fn set_interacoes(&mut self, ui: &mut Ui, v: Vec<(i64, i64)>) {
        self.data.regua.borrow_mut().interacoes = v;
        self.repintar(ui);
    }

    /// A posição da reprodução (quem chama é o player, a cada quadro).
    pub fn posicao(&mut self, ui: &mut Ui, ms: i64) {
        if self.data.puxando {
            return;
        }
        {
            let mut g = self.data.regua.borrow_mut();
            g.pos = ms;
            g.seguir();
        }
        self.repintar(ui);
    }

    /// A faixa de miniaturas do player acompanha a janela e o dedo.
    fn tiras(&self, ui: &mut Ui, quem: ComponentId, dedo: i64) {
        let (t0, t1) = {
            let g = self.data.regua.borrow();
            (g.t0, g.t1)
        };
        Self::player(ui, quem, move |f, ui| f.tiras(ui, t0, t1, dedo));
    }

    fn player(ui: &mut Ui, quem: ComponentId, f: impl FnOnce(&mut FraPlayer, &mut Ui) + 'static) {
        ui.with_form::<FraPlayer>(quem, f);
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraRegua {
    /// Duplo clique volta ao dia inteiro: a saída do zoom sem procurar botão.
    pub fn pnlRegua_dblclick(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        {
            let mut g = self.data.regua.borrow_mut();
            let Some(d) = g.dia.clone() else { return };
            g.t0 = d.inicio_ms;
            g.t1 = d.fim_ms;
        }
        self.repintar(ui);
    }

    pub fn pnlRegua_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Pointer(p) = args else { return };
        let l = self.largura(ui);
        let (ms, pega) = {
            let g = self.data.regua.borrow();
            if g.dia.is_none() {
                return;
            }
            (g.ms_no_x(p.position.x, l), g.pos > 0 && (p.position.x - g.x_de(g.pos, l)).abs() <= PEGA_PX)
        };
        self.data.apertado = true;
        self.data.puxando = pega;
        self.data.andou = 0.0;
        self.data.x0 = p.position.x;
        self.data.t0_ini = self.data.regua.borrow().t0;
        self.tiras(ui, sender, ms);
        Self::player(ui, sender, |f, ui| f.adiar_ocultar(ui));
    }

    pub fn pnlRegua_move(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Pointer(p) = args else { return };
        if !self.data.apertado {
            return;
        }
        let l = self.largura(ui);
        let dx = p.position.x - self.data.x0;
        self.data.andou = self.data.andou.max(dx.abs());
        let ms = {
            let mut g = self.data.regua.borrow_mut();
            g.seguindo = false;
            if self.data.puxando {
                // O indicador segue o ponteiro e a prévia vai junto; nada se decodifica.
                g.pos = g.ms_no_x(p.position.x, l);
                g.pos
            } else {
                let span = g.t1 - g.t0;
                g.t0 = self.data.t0_ini - (span as f64 * dx as f64 / l.max(1.0) as f64) as i64;
                g.t1 = g.t0 + span;
                g.limitar();
                g.ms_no_x(p.position.x, l)
            }
        };
        self.repintar(ui);
        self.tiras(ui, sender, ms);
    }

    /// Soltar: puxou o indicador ou tocou sem arrastar, salta para lá e deixa a prévia
    /// no ar até o primeiro quadro; deslocou a janela, a prévia sai.
    pub fn pnlRegua_up(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Pointer(p) = args else { return };
        if !self.data.apertado {
            return;
        }
        self.data.apertado = false;
        let puxando = std::mem::take(&mut self.data.puxando);
        let l = self.largura(ui);
        let ms = self.data.regua.borrow().ms_no_x(p.position.x, l);
        Self::player(ui, sender, |f, ui| f.fechar_tiras(ui));
        if puxando || self.data.andou <= 4.0 {
            Self::player(ui, sender, move |f, ui| f.ir_com_previa(ui, ms));
        }
    }

    pub fn pnlRegua_wheel(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Wheel(w) = args else { return };
        // A rolagem do toque (e a inércia dela) não é a roda: o arrasto chega pelo move.
        if w.touch || w.delta.y == 0.0 {
            return;
        }
        let l = self.largura(ui);
        {
            let mut g = self.data.regua.borrow_mut();
            if g.dia.is_none() {
                return;
            }
            let fixo = g.ms_no_x(w.position.x, l);
            g.zoom(if w.delta.y > 0.0 { 1.0 / 1.25 } else { 1.25 }, fixo);
        }
        self.repintar(ui);
    }

    /// A pinça na régua amplia ou reduz a janela em volta do ponto entre os dedos, e
    /// arrastar os dois dedos a desloca. O dedo que encostou primeiro deixa de arrastar.
    pub fn pnlRegua_gesture(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Gesture(e) = args else { return };
        if self.data.regua.borrow().dia.is_none() {
            return;
        }
        match e.phase {
            GesturePhase::Begin => {
                self.data.apertado = false;
                self.data.puxando = false;
                Self::player(ui, sender, |f, ui| f.fechar_tiras(ui));
            }
            GesturePhase::Update => {
                let l = self.largura(ui);
                {
                    let mut g = self.data.regua.borrow_mut();
                    if e.delta_scale.is_finite() && e.delta_scale > 0.0 && e.delta_scale != 1.0 {
                        let fixo = g.ms_no_x(e.center.x, l);
                        g.zoom(1.0 / e.delta_scale as f64, fixo);
                    }
                    if e.pan.x != 0.0 {
                        g.seguindo = false;
                        let span = g.t1 - g.t0;
                        g.t0 -= (span as f64 * e.pan.x as f64 / l as f64) as i64;
                        g.t1 = g.t0 + span;
                        g.limitar();
                    }
                }
                self.repintar(ui);
            }
            GesturePhase::End => {}
        }
        Self::player(ui, sender, |f, ui| f.adiar_ocultar(ui));
    }
}

/// Não há o que fazer na casca a partir da régua; o uso de `navegar` fica para o
/// salto entre dias (um instante fora do dia aberto).
#[allow(dead_code)]
fn fora_do_dia(ui: &mut Ui, quem: ComponentId, ms: i64) {
    navegar(ui, quem, Ir::Instante(ms));
}
