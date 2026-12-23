//! Os eventos do form fraPlayer: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;
use aylis::prelude::handles::ColorRef;

// A reprodução: o vídeo ocupa a tela, e as duas barras flutuam sobre ele. Ao vivo elas
// somem sozinhas depois de alguns segundos; na gravação, só com um toque no vídeo. A
// régua, a PTZ e o diálogo das posições são frames dentro dele.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::estado::{self, Dia};
use crate::generated::principal::{Ir, navegar};
use crate::generated::{FraPlayer, FraPosicoes, FraPtz, FraRegua};
use crate::motor::{Entrega, Evento, Tocador};
use crate::{nucleo, texto};

const ZOOM_MIN: f32 = 1.0;
const ZOOM_MAX: f32 = 8.0;
const MINUTO_MS: i64 = 60_000;

#[derive(Default)]
pub struct Data {
    tocador: Option<Tocador>,
    /// Invalida eventos do tocador anterior que ainda estejam a caminho.
    geracao: u64,
    camera: String,
    escopo: String,
    dia: Option<Dia>,
    pos_atual: i64,
    tocava_ao_sair: bool,
    mudo: bool,
    velocidade: f64,
    /// O último quadro (para redesenhar com zoom).
    quadro: Option<(Image, u32, u32)>,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    /// O gesto no palco: onde apertou e o último ponto (arrasto com zoom).
    apertado: Option<(f32, f32)>,
    ultimo: (f32, f32),
    /// Dois dedos no palco (pinça): o arrasto e o toque de um dedo esperam.
    pincando: bool,
    imerso: bool,
    previa_min: i64,
    /// A faixa de miniaturas que sobe da régua enquanto o dedo está nela.
    tiras: Rc<RefCell<Tiras>>,
    tiras_pintura: bool,
    tiras_versao: i64,
    /// Quando a régua foi pedida por último: perto do fim do que já estava gravado,
    /// ela é pedida de novo, porque a câmera continua gravando.
    regua_em: Option<std::time::Instant>,
    /// O PNG do quadro capturado, esperando o diálogo de salvar.
    foto: Option<Vec<u8>>,
    /// O trecho escolhido para exportar e, enquanto exporta, o botão de desistir.
    trecho: (i64, i64),
    exportando: Option<Arc<AtomicBool>>,
}

/// Perto disto do fim gravado conhecido, a régua é pedida de novo...
const PERTO_DO_FIM_MS: i64 = 60_000;
/// ...no máximo uma vez a cada tanto.
const REGUA_DE_NOVO_S: u64 = 10;

/// Uma miniatura por minuto, do servidor: ainda vindo, pronta ou sem imagem (buraco).
enum Miniatura {
    Vindo,
    Pronta(Image),
    Falta,
}

/// O que a pintura da faixa lê: a janela da régua, onde está o dedo e as miniaturas.
#[derive(Default)]
struct Tiras {
    t0: i64,
    t1: i64,
    dedo: i64,
    imagens: HashMap<i64, Miniatura>,
    /// Subindo (aberta) ou descendo, e quanto já subiu (0 escondida, 1 inteira).
    aberta: bool,
    progresso: f32,
    /// Solta a régua: a faixa espera até aqui antes de descer (para pegar de novo).
    fecha_em: Option<std::time::Instant>,
    ultimo_passo: Option<std::time::Instant>,
}

/// Quanto a faixa leva para subir ou descer inteira.
const TIRA_ANIMA_S: f32 = 0.18;
/// Quanto a faixa espera aberta depois de soltar a régua.
const TIRA_ESPERA_MS: u64 = 1500;

/// Quanto da largura da régua cada miniatura ocupa, em média (a quantidade sai disso).
const TIRA_PASSO_W: f32 = 70.0;
/// A largura da miniatura do centro do carrossel; as das bordas têm a metade.
const TIRA_CENTRO_W: f32 = 112.0;
/// A régua tem 8 px de margem dos lados: a faixa usa a mesma.
const TIRA_MARGEM: f32 = 8.0;
/// Além da borda (em frações da meia largura), a miniatura ainda aparece sumindo.
const TIRA_SOBRA: f32 = 0.3;

impl Tiras {
    /// As miniaturas: horas redondas (de 1, 2, 5, 10, 15, 30 min...) espaçadas para caber
    /// uma a cada `TIRA_PASSO_W`, cada uma com o x do instante dela na régua, e uma a mais
    /// de cada lado, que entra no carrossel sumindo. Presas à hora, elas andam com a régua
    /// no arrasto, e só as que entram são pedidas.
    fn casas(&self, largura: f32) -> Vec<(i64, f32)> {
        let n = ((largura / TIRA_PASSO_W).floor() as i64).max(1);
        let span = (self.t1 - self.t0).max(1);
        let passo = [1, 2, 5, 10, 15, 20, 30, 60, 120, 180, 240, 360, 720, 1440]
            .into_iter()
            .map(|m| m * MINUTO_MS)
            .find(|&p| p * n >= span)
            .unwrap_or(1440 * MINUTO_MS);
        let mut m = (self.t0 - passo).div_euclid(passo) * passo;
        let mut v = Vec::new();
        while m <= self.t1 + passo {
            v.push((m, largura * (m - self.t0) as f32 / span as f32));
            m += passo;
        }
        v
    }
}

/// Onde e como cada miniatura aparece no carrossel: `d` é a distância do centro da faixa
/// em meias larguras (0 no centro, ±1 na borda). Num arco visto de frente, as do meio
/// ficam espaçadas e grandes; as das bordas, juntas, pequenas e esmaecidas.
fn carrossel(d: f32) -> Option<(f32, f32, f32)> {
    if d.abs() > 1.0 + TIRA_SOBRA {
        return None;
    }
    let dc = d.clamp(-1.0, 1.0);
    let ang = dc * std::f32::consts::FRAC_PI_2;
    let pos = ang.sin();
    let escala = 0.5 + 0.5 * ang.cos();
    let mut opacidade = 1.0 - 0.55 * dc.abs();
    if d.abs() > 1.0 {
        opacidade *= 1.0 - (d.abs() - 1.0) / TIRA_SOBRA;
    }
    Some((pos, escala, opacidade))
}

fn pintar_tiras(c: &mut dyn Canvas, r: RectF, t: &Tiras) {
    if t.t1 <= t.t0 || t.progresso <= 0.0 {
        return;
    }
    // Sobe de baixo, presa ao próprio painel (não passa por cima da barra de baixo):
    // desacelera ao chegar.
    let p = 1.0 - (1.0 - t.progresso).powi(3);
    c.save();
    c.clip_rect(r);
    c.translate(0.0, (1.0 - p) * r.height);
    c.fill_rect(r, 0.0, &Brush::Solid(Color::rgba(0, 0, 0, 0xB4)));
    pintar_carrossel(c, r, t);
    c.restore();
}

fn pintar_carrossel(c: &mut dyn Canvas, r: RectF, t: &Tiras) {
    let area = RectF { x: r.x + TIRA_MARGEM, y: r.y, width: (r.width - 2.0 * TIRA_MARGEM).max(1.0), height: r.height };
    let casas = t.casas(area.width);
    let meia = area.width / 2.0;
    let centro = area.x + meia;
    // A do centro em 16:9, com espaço embaixo para a hora; as outras, em escala. Ela não
    // passa do espaço que o arco dá entre duas vizinhas no meio: lá elas nunca se cobrem, e
    // a ordem de quem fica por cima (que troca ao cruzar o centro) não aparece. Perto da
    // borda o arco junta as miniaturas, e a de fora fica sempre atrás da de dentro.
    // No centro, o x do arco anda (pi/2)·(meia - w/2)/meia por ponto da régua.
    let passo_px = casas.windows(2).map(|p| p[1].1 - p[0].1).next().unwrap_or(area.width);
    let a = 0.92 * passo_px * std::f32::consts::FRAC_PI_2 / meia;
    let w_cabe = a * meia / (1.0 + a / 2.0);
    let h_max = (TIRA_CENTRO_W.min(w_cabe) * 9.0 / 16.0).min(area.height - 26.0);
    let w_max = h_max * 16.0 / 9.0;
    let meio_y = area.y + 4.0 + h_max / 2.0;
    // Em destaque, a mais perto do dedo (na régua).
    let xd = area.width * (t.dedo - t.t0) as f32 / (t.t1 - t.t0) as f32;
    let dedo = casas.iter().filter(|(_, cx)| (0.0..=area.width).contains(cx)).min_by(|a, b| (a.1 - xd).abs().total_cmp(&(b.1 - xd).abs())).map(|(m, _)| *m);
    // As das bordas primeiro: a do centro fica por cima das vizinhas.
    let mut itens: Vec<(i64, f32, f32, f32)> = casas
        .iter()
        .filter_map(|&(min, cx)| carrossel((cx - meia) / meia).map(|(pos, escala, op)| (min, pos, escala, op)))
        .collect();
    itens.sort_by(|a, b| a.2.total_cmp(&b.2));
    for (min, pos, escala, op) in itens {
        let (w, h) = (w_max * escala, h_max * escala);
        let x = centro + pos * (meia - w / 2.0) - w / 2.0;
        let caixa = RectF { x, y: meio_y - h / 2.0, width: w, height: h };
        let alfa = |a: f32| (a * op * 255.0).round().clamp(0.0, 255.0) as u8;
        if dedo == Some(min) {
            c.fill_rect(RectF { x: x - 2.0, y: caixa.y - 2.0, width: w + 4.0, height: h + 4.0 }, 5.0, &Brush::Solid(Color::rgba(255, 255, 255, alfa(1.0))));
        }
        c.fill_rect(caixa, 3.0, &Brush::Solid(Color::rgba(0x26, 0x26, 0x26, alfa(1.0))));
        if let Some(Miniatura::Pronta(img)) = t.imagens.get(&min) {
            if let Some(tam) = c.image_size(img) {
                // Preenche a caixa cortando o que sobra (a imagem do servidor pode ser 4:3).
                let (iw, ih) = (tam.width.max(1.0), tam.height.max(1.0));
                let e = (w / iw).max(h / ih);
                let (sw2, sh2) = (w / e, h / e);
                let src = RectF { x: (iw - sw2) / 2.0, y: (ih - sh2) / 2.0, width: sw2, height: sh2 };
                c.draw_image(img, src, caixa, op);
            }
        }
        let rotulo = texto::hhmm(min);
        let tamanho = 9.0 + 2.0 * escala;
        let lw = rotulo.chars().count() as f32 * tamanho * 0.6;
        let estilo = TextStyle { font: FontSpec { family: "Segoe UI".into(), size: tamanho, ..Default::default() }, color: Color::rgba(0xc2, 0xc7, 0xc9, alfa(1.0)), ..Default::default() };
        c.draw_text(&rotulo, RectF { x: x + (w - lw) / 2.0, y: caixa.y + h + 3.0, width: lw + 20.0, height: 16.0 }, &estilo);
    }
}

/// Roda `f` com o form `T` que está dentro do frame.
fn no_frame<T: 'static>(ui: &mut Ui, frame: ComponentId, f: impl FnOnce(&mut T, &mut Ui) + 'static) {
    if let Some(&raiz) = ui.children(frame).first() {
        ui.with_form::<T>(raiz, f);
    }
}

#[allow(non_snake_case)]
impl FraPlayer {
    // ------------------------------------------------------------- abrir

    /// O que vale para toda abertura: o tocador anterior sai, a imagem se apaga.
    fn reiniciar(&mut self, ui: &mut Ui, camera: &str) {
        self.data.tocador = None;
        self.data.geracao += 1;
        if self.data.camera != camera {
            self.data.tiras.borrow_mut().imagens.clear();
        }
        self.sumir_tiras(ui);
        self.data.camera = camera.to_owned();
        self.data.escopo = estado::serv_atual();
        self.data.quadro = None;
        self.data.tocava_ao_sair = false;
        self.data.pos_atual = 0;
        if self.data.velocidade <= 0.0 {
            self.data.velocidade = 1.0;
        }
        estado::com(|e| e.cam_atual = camera.to_owned());
        self.resetar_zoom(ui);
        if let Some(fv) = ui.get_mut::<FrameView>(self.fvVideo.id) {
            fv.set_frame(None);
        }
        self.lblEstado.set_text(ui, "");
        self.lblEstado.set_color(ui, ColorRef::token("text_muted"));
        self.lblHora.set_text(ui, "--:--:--");
    }

    /// A entrega do motor: cada evento volta à tela pelo `post`.
    fn entrega(&self, ui: &Ui) -> Entrega {
        let poster = ui.poster();
        let raiz = self.form.id;
        let ger = self.data.geracao;
        Arc::new(move |ev: Evento| {
            poster.post(move |ui| {
                ui.with_form::<FraPlayer>(raiz, move |f, ui| f.evento(ui, ger, ev));
            });
        })
    }

    /// Pausar, velocidade e "histórico" dependem de haver gravação; eventos, de servidor.
    fn ajustar_botoes(&mut self, ui: &mut Ui) {
        let com_servidor = !self.data.escopo.is_empty();
        let gravacao = self.data.dia.is_some();
        self.btnEventos.set_visible(ui, com_servidor);
        self.btnHistorico.set_visible(ui, com_servidor && !gravacao);
        self.btnTocar.set_visible(ui, gravacao);
        self.btnVelocidade.set_visible(ui, gravacao);
        self.btnExportar.set_visible(ui, gravacao);
        if !gravacao {
            // Uma velocidade herdada da gravação faria o ao vivo correr na frente.
            self.set_velocidade(ui, 1.0);
        }
        self.btnTocar.set_text(ui, "Pausar");
    }

    /// Ao vivo: a régua some, porque não há dia a mostrar.
    pub fn ao_vivo(&mut self, ui: &mut Ui, camera: &str) {
        self.reiniciar(ui, camera);
        self.data.dia = None;
        self.ajustar_botoes(ui);
        self.lblTitulo.set_text(ui, format!("{camera}  (ao vivo)"));
        self.aviso(ui, "conectando...");
        self.frRegua.set_visible(ui, false);
        self.pnlRodape.set_height(ui, 72.0);
        no_frame::<FraRegua>(ui, self.frRegua.id, |r, ui| r.fechar(ui));
        self.esconder_previa(ui);
        let (cam, esc) = (camera.to_owned(), self.data.escopo.clone());
        no_frame::<FraPtz>(ui, self.frPtz.id, move |p, ui| p.entrar(ui, &cam, &esc));
        let e = self.entrega(ui);
        self.data.tocador = Some(Tocador::ao_vivo(camera, &self.data.escopo, 1.0, self.data.mudo, e));
        self.adiar_ocultar(ui);
    }

    /// Uma gravação: o dia, a régua e o instante (ou o fim do dia gravado).
    pub fn abrir_dia(&mut self, ui: &mut Ui, camera: &str, dia: Dia, ms: Option<i64>) {
        self.reiniciar(ui, camera);
        self.data.dia = Some(dia.clone());
        self.ajustar_botoes(ui);
        self.lblTitulo.set_text(ui, camera);
        self.aviso(ui, "abrindo...");
        self.frRegua.set_visible(ui, true);
        self.pnlRodape.set_height(ui, 136.0);
        // Gravação não mostra PTZ: mover a câmera não muda o que já foi gravado.
        no_frame::<FraPtz>(ui, self.frPtz.id, |p, ui| p.sair(ui));
        let d2 = dia.clone();
        no_frame::<FraRegua>(ui, self.frRegua.id, move |r, ui| r.abrir(ui, d2, ms));
        self.carregar_regua(ui, camera, &dia);
        let alvo = ms.unwrap_or_else(|| dia.fim_ms.min(texto::agora_ms()) - 30_000);
        self.mostrar_previa(ui, alvo);
        let e = self.entrega(ui);
        self.data.tocador = Some(Tocador::gravacao(camera, &self.data.escopo, alvo, self.data.velocidade, self.data.mudo, e));
        self.parar_de_ocultar(ui);
    }

    /// Os trechos gravados, os eventos e as interações, para a régua.
    fn carregar_regua(&mut self, ui: &mut Ui, camera: &str, dia: &Dia) {
        self.data.regua_em = Some(std::time::Instant::now());
        let escopo = self.data.escopo.clone();
        let cam = nucleo::enc(camera);
        let pares = |v: &Value, chave: &str| -> Vec<(i64, i64)> {
            v[chave]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|s| {
                    let a = s["startMs"].as_i64().unwrap_or(0);
                    (a, s["endMs"].as_i64().unwrap_or(a))
                })
                .collect()
        };
        let regua = self.frRegua.id;
        let ger = self.data.geracao;
        let uri = nucleo::api(&format!("/api/segments?camera={cam}&day={}", nucleo::enc(&dia.dia)), &escopo);
        nucleo::pedir::<FraPlayer>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao == ger {
                let v = pares(&r.json_value(), "segments");
                // O dia gravado vai até onde o último trecho vai agora.
                if let Some(fim) = v.iter().map(|s| s.1).max() {
                    f.estender_dia(ui, fim);
                }
                no_frame::<FraRegua>(ui, regua, move |g, ui| g.set_segmentos(ui, v));
            }
        });
        if escopo.is_empty() {
            return;
        }
        let uri = nucleo::api(&format!("/api/events?camera={cam}&fromMs={}&toMs={}", dia.inicio_ms, dia.fim_ms), &escopo);
        nucleo::pedir::<FraPlayer>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao == ger {
                let v = pares(&r.json_value(), "events");
                no_frame::<FraRegua>(ui, regua, move |g, ui| g.set_eventos(ui, v));
            }
        });
        // As interações não dependem da análise de imagem: servidor sem análise responde
        // 503 no /api/events mas responde esta.
        let uri = nucleo::api(&format!("/api/interacoes?camera={cam}&fromMs={}&toMs={}", dia.inicio_ms, dia.fim_ms), &escopo);
        nucleo::pedir::<FraPlayer>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao == ger {
                let v = pares(&r.json_value(), "interactions");
                no_frame::<FraRegua>(ui, regua, move |g, ui| g.set_interacoes(ui, v));
            }
        });
    }

    /// O dia gravado cresceu (a câmera segue gravando): a régua e os saltos vão até lá.
    fn estender_dia(&mut self, ui: &mut Ui, fim: i64) {
        let Some(d) = self.data.dia.as_mut() else { return };
        if fim <= d.fim_ms {
            return;
        }
        d.fim_ms = fim;
        no_frame::<FraRegua>(ui, self.frRegua.id, move |r, ui| r.estender(ui, fim));
    }

    /// A reprodução chegou perto do fim do que a régua conhece: pede a régua de novo.
    fn atualizar_regua(&mut self, ui: &mut Ui, ms: i64) {
        let Some(d) = self.data.dia.clone() else { return };
        if ms < d.fim_ms - PERTO_DO_FIM_MS || self.data.regua_em.is_some_and(|t| t.elapsed().as_secs() < REGUA_DE_NOVO_S) {
            return;
        }
        let camera = self.data.camera.clone();
        self.carregar_regua(ui, &camera, &d);
    }

    /// Leva a reprodução a um instante. Ao vivo não há para onde saltar: carrega o dia
    /// daquele instante e entra na gravação.
    pub fn ir_para_instante(&mut self, ui: &mut Ui, ms: i64) {
        if let Some(d) = self.data.dia.clone().filter(|d| ms >= d.inicio_ms && ms <= d.fim_ms) {
            self.ir_com_previa(ui, ms);
            let _ = d;
            return;
        }
        let camera = estado::com(|e| e.cam_atual.clone());
        self.aviso(ui, "abrindo a gravação...");
        let uri = nucleo::api(&format!("/api/days?camera={}", nucleo::enc(&camera)), &estado::serv_atual());
        nucleo::pedir::<FraPlayer>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| match nucleo::json_ou_erro(&r) {
            Ok(j) => {
                let achado = j["days"].as_array().cloned().unwrap_or_default().into_iter().find(|d| {
                    let (a, b) = (d["startMs"].as_i64().unwrap_or(0), d["endMs"].as_i64().unwrap_or(0));
                    ms >= a && ms <= b
                });
                match achado {
                    Some(d) => {
                        let dia = Dia { dia: d["day"].as_str().unwrap_or("").to_owned(), inicio_ms: d["startMs"].as_i64().unwrap_or(0), fim_ms: d["endMs"].as_i64().unwrap_or(0) };
                        f.abrir_dia(ui, &camera, dia, Some(ms));
                    }
                    None => f.aviso(ui, "não há gravação neste instante"),
                }
            }
            Err((_, m)) => f.aviso(ui, &m),
        });
    }

    // ------------------------------------------------- sair e voltar

    /// Saiu da tela: pausa (o decodificador numa tela que ninguém vê gasta à toa), e a
    /// PTZ e a fala param.
    pub fn sair(&mut self, ui: &mut Ui) {
        no_frame::<FraPtz>(ui, self.frPtz.id, |p, ui| p.parar_tudo(ui));
        self.fechar_posicoes(ui);
        self.tmrOcultar.set_enabled(ui, false);
        self.esconder_previa(ui);
        if let Some(t) = &self.data.tocador {
            self.data.tocava_ao_sair = t.tocando();
            t.pausar();
        }
    }

    /// Voltou: devolve o estado. Ao vivo volta para o AGORA, e não para onde parou.
    pub fn voltar(&mut self, ui: &mut Ui) {
        if std::mem::take(&mut self.data.tocava_ao_sair) {
            if self.data.dia.is_none() && !self.data.camera.is_empty() {
                let cam = self.data.camera.clone();
                let geracao = self.data.geracao;
                self.data.geracao = geracao;
                self.data.tocador = None;
                self.data.geracao += 1;
                let e = self.entrega(ui);
                self.data.tocador = Some(Tocador::ao_vivo(&cam, &self.data.escopo, 1.0, self.data.mudo, e));
            } else if let Some(t) = &self.data.tocador {
                t.retomar();
            }
        }
        self.adiar_ocultar(ui);
    }

    // ------------------------------------------------------- eventos

    /// A pílula no meio do vídeo: do tamanho do texto (como na página), até 80% da
    /// largura do palco, quebrando em linhas quando não cabe.
    fn aviso(&mut self, ui: &mut Ui, texto: &str) {
        self.lblAviso.set_text(ui, texto);
        self.pnlAviso.set_visible(ui, !texto.is_empty());
        if texto.is_empty() {
            return;
        }
        const LADOS: f32 = 32.0; // padding 16 de cada lado
        const ALTO: f32 = 20.0; // padding 10 em cima e embaixo
        const LINHA: f32 = 18.0;
        let texto_w = match ui.invoke(self.lblAviso.id, "max_content_width", &[]) {
            Ok(PropValue::Float(w)) => w as f32,
            _ => 200.0,
        };
        let maximo = (crate::tamanho(ui, self.pnlPalco.id).0 * 0.8).max(120.0);
        let largura = (texto_w.ceil() + LADOS + 2.0).min(maximo);
        let linhas = (texto_w / (largura - LADOS)).ceil().max(1.0);
        self.pnlAviso.set_width(ui, largura as f64);
        self.pnlAviso.set_height(ui, (linhas * LINHA + ALTO) as f64);
    }

    /// O que o motor contou.
    pub fn evento(&mut self, ui: &mut Ui, ger: u64, ev: Evento) {
        if ger != self.data.geracao {
            return;
        }
        match ev {
            Evento::Quadro { imagem, largura, altura, ms } => {
                self.data.quadro = Some((imagem, largura, altura));
                self.desenhar(ui);
                self.data.pos_atual = ms;
                self.lblHora.set_text(ui, texto::hhmmss(ms));
                if self.pnlAviso.visible(ui) {
                    self.aviso(ui, "");
                }
                // Chegou quadro: a prévia cumpriu o papel dela.
                self.esconder_previa(ui);
                if self.data.dia.is_some() {
                    // Se tem quadro, tem vídeo: o dia vai ao menos até aqui.
                    self.estender_dia(ui, ms);
                    no_frame::<FraRegua>(ui, self.frRegua.id, move |r, ui| r.posicao(ui, ms));
                    self.atualizar_regua(ui, ms);
                }
            }
            Evento::Erro(m) => {
                self.lblEstado.set_color(ui, ColorRef::token("danger"));
                self.lblEstado.set_text(ui, &m);
                self.aviso(ui, &m);
            }
            Evento::Aviso(m) | Evento::SemSinal(m) => {
                if matches!(self.data.quadro, Some(_)) && m == "camera fora do ar" {
                    // Apagar é o ponto: imagem parada parece o agora.
                    self.data.quadro = None;
                    if let Some(fv) = ui.get_mut::<FrameView>(self.fvVideo.id) {
                        fv.set_frame(None);
                    }
                }
                self.aviso(ui, &m);
            }
            Evento::Codec(m) => {
                self.lblEstado.set_color(ui, ColorRef::token("text_muted"));
                self.lblEstado.set_text(ui, &m);
            }
            Evento::Reancorado(ms) => {
                let t = format!("{}   |   abriu em {}", self.lblEstado.text(ui), texto::hhmmss(ms));
                self.lblEstado.set_text(ui, t);
            }
        }
    }

    // ------------------------------------------------- o quadro e o zoom

    fn palco(&self, ui: &Ui) -> (f32, f32) {
        let (w, h) = crate::tamanho(ui, self.fvVideo.id);
        (w.max(1.0), h.max(1.0))
    }

    /// Onde a imagem fica desenhada (caber no palco, mantendo a proporção), sem zoom.
    fn area(&self, ui: &Ui) -> (f32, f32, f32, f32) {
        let (pw, ph) = self.palco(ui);
        let Some((_, w, h)) = &self.data.quadro else { return (0.0, 0.0, pw, ph) };
        let k = (pw / *w as f32).min(ph / *h as f32);
        let (lw, lh) = (*w as f32 * k, *h as f32 * k);
        ((pw - lw) / 2.0, (ph - lh) / 2.0, lw, lh)
    }

    fn desenhar(&mut self, ui: &mut Ui) {
        let Some((img, _, _)) = self.data.quadro.clone() else { return };
        let (mx, my, w, h) = self.area(ui);
        let z = self.data.zoom.max(1.0);
        let r = RectF { x: self.data.pan_x + mx * z, y: self.data.pan_y + my * z, width: w * z, height: h * z };
        if let Some(fv) = ui.get_mut::<FrameView>(self.fvVideo.id) {
            fv.set_frame(Some((img, r)));
        }
        ui.damage(self.fvVideo.id);
    }

    /// Até onde a imagem pode ser deslocada, eixo a eixo: cobrindo o palco quando é
    /// maior que ele, inteira dentro dele quando é menor.
    fn limitar_pan(&mut self, ui: &Ui) {
        let (pw, ph) = self.palco(ui);
        let (mx, my, w, h) = self.area(ui);
        let z = self.data.zoom;
        let eixo = |pan: f32, margem: f32, tam: f32, palco: f32| {
            let (comeco, fim) = (-margem * z, palco - (margem + tam) * z);
            pan.clamp(comeco.min(fim), comeco.max(fim))
        };
        self.data.pan_x = eixo(self.data.pan_x, mx, w, pw);
        self.data.pan_y = eixo(self.data.pan_y, my, h, ph);
    }

    /// Amplia mantendo fixo o ponto sob o cursor.
    fn zoom_em(&mut self, ui: &mut Ui, fator: f32, x: f32, y: f32) {
        let novo = (self.data.zoom * fator).clamp(ZOOM_MIN, ZOOM_MAX);
        if (novo - self.data.zoom).abs() < f32::EPSILON {
            return;
        }
        let k = novo / self.data.zoom;
        self.data.pan_x -= (k - 1.0) * (x - self.data.pan_x);
        self.data.pan_y -= (k - 1.0) * (y - self.data.pan_y);
        self.data.zoom = novo;
        if self.data.zoom <= 1.0 {
            self.data.pan_x = 0.0;
            self.data.pan_y = 0.0;
        }
        self.limitar_pan(ui);
        self.desenhar(ui);
    }

    fn resetar_zoom(&mut self, ui: &mut Ui) {
        self.data.zoom = 1.0;
        self.data.pan_x = 0.0;
        self.data.pan_y = 0.0;
        self.desenhar(ui);
    }

    // ------------------------------------------------------- a prévia

    /// A miniatura do instante que se está escolhendo, por cima do vídeo. Uma por minuto
    /// no servidor: pedir alinhado ao minuto é o mais fino que existe.
    pub fn mostrar_previa(&mut self, ui: &mut Ui, ms: i64) {
        if self.data.escopo.is_empty() || self.data.camera.is_empty() || ms <= 0 {
            return;
        }
        let ms = match &self.data.dia {
            Some(d) => ms.clamp(d.inicio_ms, d.fim_ms),
            None => ms,
        };
        let min = ms.div_euclid(MINUTO_MS) * MINUTO_MS;
        if min == self.data.previa_min {
            return;
        }
        self.data.previa_min = min;
        let uri = nucleo::api(&format!("/api/thumb?camera={}&ms={min}", nucleo::enc(&self.data.camera)), &self.data.escopo);
        nucleo::pedir::<FraPlayer>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.previa_min != min {
                return;
            }
            // Minuto sem imagem responde 404: some, e o palco volta a ser o que era.
            if r.status != 200 || r.body.is_empty() {
                f.esconder_previa(ui);
                return;
            }
            if let Some(iv) = ui.get_mut::<ImageView>(f.imgPrevia.id) {
                iv.set_picture(Some(Image::encoded(r.body)));
            }
            f.imgPrevia.set_visible(ui, true);
        });
    }

    pub fn esconder_previa(&mut self, ui: &mut Ui) {
        if self.data.previa_min < 0 {
            return;
        }
        self.data.previa_min = -1;
        self.imgPrevia.set_visible(ui, false);
    }

    // ------------------------------------------------- a faixa de miniaturas

    /// O dedo está na régua: a faixa sobe (ou acompanha), com as miniaturas da janela
    /// `t0..t1` e a casa de `dedo` em destaque. Os minutos que faltam são pedidos.
    pub fn tiras(&mut self, ui: &mut Ui, t0: i64, t1: i64, dedo: i64) {
        if self.data.escopo.is_empty() || self.data.camera.is_empty() || t1 <= t0 {
            return;
        }
        if !self.data.tiras_pintura {
            self.data.tiras_pintura = true;
            let t = self.data.tiras.clone();
            ui.on_paint(self.pnlTiras.id, move |c, ctx, _base| pintar_tiras(c, ctx.rect, &t.borrow()));
        }
        let largura = (crate::tamanho(ui, self.pnlTiras.id).0.max(crate::tamanho(ui, self.pnlPalco.id).0) - 2.0 * TIRA_MARGEM).max(1.0);
        let faltam: Vec<i64> = {
            let mut t = self.data.tiras.borrow_mut();
            t.t0 = t0;
            t.t1 = t1;
            t.dedo = dedo;
            let faltam: Vec<i64> = t.casas(largura).into_iter().map(|(m, _)| m).filter(|m| !t.imagens.contains_key(m)).collect();
            for &m in &faltam {
                t.imagens.insert(m, Miniatura::Vindo);
            }
            faltam
        };
        for min in faltam {
            let uri = nucleo::api(&format!("/api/thumb?camera={}&ms={min}", nucleo::enc(&self.data.camera)), &self.data.escopo);
            let cam = self.data.camera.clone();
            nucleo::pedir::<FraPlayer>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
                if f.data.camera != cam {
                    return;
                }
                let m = if r.status == 200 && !r.body.is_empty() { Miniatura::Pronta(Image::encoded(r.body)) } else { Miniatura::Falta };
                f.data.tiras.borrow_mut().imagens.insert(min, m);
                f.repintar_tiras(ui);
            });
        }
        {
            let mut t = self.data.tiras.borrow_mut();
            t.fecha_em = None;
            if !t.aberta || t.progresso < 1.0 {
                t.aberta = true;
                self.tmrTiras.set_enabled(ui, true);
            }
        }
        self.pnlTiras.set_visible(ui, true);
        self.repintar_tiras(ui);
    }

    /// O dedo saiu da régua: a faixa espera um pouco (para o dedo voltar e continuar o
    /// arrasto) e desce.
    pub fn fechar_tiras(&mut self, ui: &mut Ui) {
        let mut t = self.data.tiras.borrow_mut();
        if t.aberta && t.fecha_em.is_none() {
            t.fecha_em = Some(std::time::Instant::now() + std::time::Duration::from_millis(TIRA_ESPERA_MS));
            drop(t);
            self.tmrTiras.set_enabled(ui, true);
        }
    }

    /// Some na hora, sem descer (troca de câmera ou de dia, pinça na régua).
    fn sumir_tiras(&mut self, ui: &mut Ui) {
        {
            let mut t = self.data.tiras.borrow_mut();
            t.aberta = false;
            t.progresso = 0.0;
            t.fecha_em = None;
            t.ultimo_passo = None;
        }
        self.tmrTiras.set_enabled(ui, false);
        self.pnlTiras.set_visible(ui, false);
    }

    fn repintar_tiras(&mut self, ui: &mut Ui) {
        // A pintura lê o estado de fora: mexer numa propriedade avisa que mudou.
        self.data.tiras_versao += 1;
        self.pnlTiras.set_tag(ui, self.data.tiras_versao);
        ui.damage(self.pnlTiras.id);
    }

    /// Salta e deixa a prévia no ar: quem a tira é o primeiro quadro.
    pub fn ir_com_previa(&mut self, ui: &mut Ui, ms: i64) {
        let Some(dia) = self.data.dia.clone() else {
            self.esconder_previa(ui);
            return;
        };
        self.mostrar_previa(ui, ms);
        let cam = self.data.camera.clone();
        self.data.tocador = None;
        self.data.geracao += 1;
        let e = self.entrega(ui);
        self.data.tocador = Some(Tocador::gravacao(&cam, &self.data.escopo, ms, self.data.velocidade, self.data.mudo, e));
        self.btnTocar.set_text(ui, "Pausar");
        let _ = dia;
    }

    // ------------------------------------------------- as barras

    fn mostrar_barras(&mut self, ui: &mut Ui, sim: bool) {
        self.data.imerso = !sim;
        self.pnlTopo.set_visible(ui, sim);
        self.pnlRodape.set_visible(ui, sim);
        self.reposicionar_ptz(ui);
    }

    /// Traz as barras e reinicia a contagem (só ao vivo elas fogem sozinhas).
    pub fn adiar_ocultar(&mut self, ui: &mut Ui) {
        self.tmrOcultar.set_enabled(ui, false);
        self.mostrar_barras(ui, true);
        if self.data.dia.is_none() {
            self.tmrOcultar.set_enabled(ui, true);
        }
    }

    fn parar_de_ocultar(&mut self, ui: &mut Ui) {
        self.tmrOcultar.set_enabled(ui, false);
        self.mostrar_barras(ui, true);
    }

    /// A velocidade da gravação, no botão e no tocador.
    fn set_velocidade(&mut self, ui: &mut Ui, v: f64) {
        self.data.velocidade = v;
        self.btnVelocidade.set_text(ui, format!("{v}x"));
        if let Some(t) = &self.data.tocador {
            t.set_velocidade(v);
        }
    }

    pub fn pintar_frente(&mut self, ui: &mut Ui, ligado: bool) {
        // "Sempre à frente" é coisa de janela: no celular não há outras por cima.
        self.btnFixar.set_visible(ui, !cfg!(any(target_os = "android", target_os = "ios")));
        self.btnFixar.set_text_color(ui, ColorRef::token(if ligado { "primary" } else { "text" }));
        self.btnFixar.set_hint(ui, if ligado { "Deixar de ficar à frente (Ctrl+T)" } else { "Sempre à frente (Ctrl+T)" });
    }

    // ------------------------------------------- a PTZ e as posições

    /// O frame da PTZ cresce quando o teclado abre (fechado, não cobre o vídeo). Fica acima da
    /// barra de baixo quando ela aparece: no celular ele ocupa a largura toda e, por cima da
    /// barra, ficava com o toque do Histórico e do Eventos (o toque caía no vídeo e só
    /// escondia as barras).
    pub fn ajustar_ptz(&mut self, ui: &mut Ui, altura: f32) {
        let (pw, ph) = crate::tamanho(ui, self.form.id);
        let rodape = if self.pnlRodape.visible(ui) { ui.control(self.pnlRodape.id).map_or(0.0, |c| c.height()) } else { 0.0 };
        let largura = pw.min(408.0);
        self.frPtz.set_width(ui, largura as f64);
        self.frPtz.set_height(ui, altura as f64);
        self.frPtz.set_left(ui, (pw - largura) as f64);
        self.frPtz.set_top(ui, (ph - rodape - altura) as f64);
    }

    /// A PTZ acompanha a barra de baixo.
    fn reposicionar_ptz(&mut self, ui: &mut Ui) {
        let altura = ui.control(self.frPtz.id).map_or(42.0, |c| c.height());
        self.ajustar_ptz(ui, altura);
    }

    pub fn abrir_posicoes(&mut self, ui: &mut Ui, via: String, lista: Option<Vec<(String, String)>>) {
        self.frPosicoes.set_visible(ui, true);
        no_frame::<FraPosicoes>(ui, self.frPosicoes.id, move |p, ui| p.abrir(ui, &via, lista));
    }

    /// A lista da câmera mudou (ONVIF): o diálogo aberto mostra a nova.
    pub fn posicoes_mudaram(&mut self, ui: &mut Ui, lista: Vec<(String, String)>) {
        if self.frPosicoes.visible(ui) {
            no_frame::<FraPosicoes>(ui, self.frPosicoes.id, move |p, ui| p.pintar(ui, Some(lista)));
        }
    }

    pub fn fechar_posicoes(&mut self, ui: &mut Ui) {
        self.frPosicoes.set_visible(ui, false);
    }

    /// O diálogo pede à PTZ para guardar ou apagar uma posição.
    pub fn mexer_posicao(&mut self, ui: &mut Ui, op: String, valor: String, nome: String) {
        no_frame::<FraPtz>(ui, self.frPtz.id, move |p, ui| p.mexer_posicao(ui, &op, &valor, &nome));
    }

    pub fn recado_posicoes(&mut self, ui: &mut Ui, texto: String) {
        no_frame::<FraPosicoes>(ui, self.frPosicoes.id, move |p, ui| p.recado(ui, &texto));
    }

    /// A pinça amplia no ponto entre os dedos (como a roda do mouse, no cursor), e os dois
    /// dedos juntos arrastam a imagem ampliada.
    pub fn pnlPalco_gesture(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Gesture(g) = args else { return };
        match g.phase {
            GesturePhase::Begin => {
                // O dedo que encostou primeiro não vale mais como toque nem como arrasto.
                self.data.pincando = true;
                self.data.apertado = None;
            }
            GesturePhase::Update => {
                if g.delta_scale.is_finite() && g.delta_scale > 0.0 {
                    self.zoom_em(ui, g.delta_scale, g.center.x, g.center.y);
                }
                if self.data.zoom > 1.0 && (g.pan.x != 0.0 || g.pan.y != 0.0) {
                    self.data.pan_x += g.pan.x;
                    self.data.pan_y += g.pan.y;
                    self.limitar_pan(ui);
                    self.desenhar(ui);
                }
            }
            GesturePhase::End => self.data.pincando = false,
        }
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraPlayer {
    pub fn fraPlayer_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.reposicionar_ptz(ui);
        self.limitar_pan(ui);
        self.desenhar(ui);
    }

    /// Duplo clique volta o zoom ao normal.
    pub fn pnlPalco_dblclick(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.resetar_zoom(ui);
    }

    pub fn pnlPalco_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Pointer(p) = args else { return };
        self.data.apertado = Some((p.position.x, p.position.y));
        self.data.ultimo = (p.position.x, p.position.y);
        let _ = ui;
    }

    /// Com zoom, arrastar desloca a imagem.
    pub fn pnlPalco_move(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Pointer(p) = args else { return };
        if self.data.apertado.is_none() || self.data.pincando {
            return;
        }
        if self.data.zoom > 1.0 {
            self.data.pan_x += p.position.x - self.data.ultimo.0;
            self.data.pan_y += p.position.y - self.data.ultimo.1;
            self.limitar_pan(ui);
            self.desenhar(ui);
        }
        self.data.ultimo = (p.position.x, p.position.y);
    }

    /// Um toque limpo (sem arrastar) esconde as barras; com elas escondidas, traz de volta.
    pub fn pnlPalco_up(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Pointer(p) = args else { return };
        let Some((x0, y0)) = self.data.apertado.take() else { return };
        if (p.position.x - x0).hypot(p.position.y - y0) > 6.0 {
            return;
        }
        if self.data.imerso {
            self.adiar_ocultar(ui);
        } else {
            self.tmrOcultar.set_enabled(ui, false);
            self.mostrar_barras(ui, false);
        }
    }

    pub fn pnlPalco_wheel(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Wheel(w) = args else { return };
        // O dedo arrastando chega como roda (`touch`, a rolagem do celular), e não como
        // movimento do ponteiro: com zoom, é ele que desloca a imagem (1:1 com o dedo, e com
        // a inércia depois de soltar); sem zoom, não faz nada. No toque, o zoom é a pinça.
        if w.touch {
            if self.data.zoom > 1.0 && !self.data.pincando {
                self.data.pan_x += w.delta.x;
                self.data.pan_y += w.delta.y;
                self.limitar_pan(ui);
                self.desenhar(ui);
            }
            return;
        }
        if w.delta.y == 0.0 {
            return;
        }
        self.zoom_em(ui, if w.delta.y > 0.0 { 1.15 } else { 1.0 / 1.15 }, w.position.x, w.position.y);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::VoltarDoPlayer);
    }

    pub fn btnFixar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::AlternarFrente);
    }

    pub fn btnTocar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let Some(t) = &self.data.tocador else { return };
        if t.tocando() {
            t.pausar();
            self.btnTocar.set_text(ui, "Tocar");
        } else {
            t.retomar();
            self.btnTocar.set_text(ui, "Pausar");
        }
    }

    /// Abre o popup com as velocidades, em botões altos para o dedo, com a atual marcada.
    pub fn btnVelocidade_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let v = self.data.velocidade;
        let itens = [(self.btnVel1, 1.0), (self.btnVel2, 2.0), (self.btnVel4, 4.0), (self.btnVel8, 8.0), (self.btnVel16, 16.0)];
        for (b, s) in itens {
            b.set_style(ui, if v == s { crate::generated::ButtonStyle::Tonal } else { crate::generated::ButtonStyle::Flat });
        }
        let _ = self.popVelocidade.popup(ui, self.btnVelocidade);
    }

    /// Um item do popVelocidade: a velocidade está no `tag` do botão.
    pub fn btnVelItem_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let v = ui.control(sender).map_or(1, |c| c.tag()) as f64;
        let _ = self.popVelocidade.close(ui);
        self.set_velocidade(ui, v);
    }

    pub fn btnSom_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.data.mudo = !self.data.mudo;
        if let Some(t) = &self.data.tocador {
            t.set_mudo(self.data.mudo);
        }
        self.btnSom.set_text(ui, if self.data.mudo { "Mudo" } else { "Som" });
        self.btnSom.set_style(ui, if self.data.mudo { crate::generated::ButtonStyle::Outline } else { crate::generated::ButtonStyle::Default });
    }

    /// Do ao vivo para os dias: o voltar deles traz de volta a esta câmera.
    pub fn btnHistorico_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::DiasDoAoVivo);
    }

    /// Os eventos do dia aberto; ao vivo, os de hoje.
    pub fn btnEventos_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        if self.data.escopo.is_empty() || self.data.camera.is_empty() {
            return;
        }
        let (de, ate) = match &self.data.dia {
            Some(d) => (d.inicio_ms, d.fim_ms),
            None => {
                let d0 = texto::meia_noite(texto::agora_ms());
                (d0, d0 + 86_400_000)
            }
        };
        navegar(ui, sender, Ir::Eventos { camera: self.data.camera.clone(), escopo: self.data.escopo.clone(), de, ate });
    }

    pub fn tmrOcultar_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.tmrOcultar.set_enabled(ui, false);
        if self.data.dia.is_none() {
            self.mostrar_barras(ui, false);
        }
    }

    /// A faixa sobe ou desce um passo; solta há tempo bastante, começa a descer.
    pub fn tmrTiras_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let agora = std::time::Instant::now();
        let (fim, some) = {
            let mut t = self.data.tiras.borrow_mut();
            if t.fecha_em.is_some_and(|f| agora >= f) {
                t.fecha_em = None;
                t.aberta = false;
            }
            let dt = t.ultimo_passo.map_or(0.016, |u| agora.duration_since(u).as_secs_f32()).min(0.1);
            t.ultimo_passo = Some(agora);
            let alvo = if t.aberta { 1.0 } else { 0.0 };
            let passo = dt / TIRA_ANIMA_S;
            t.progresso = if t.progresso < alvo { (t.progresso + passo).min(alvo) } else { (t.progresso - passo).max(alvo) };
            let parada = t.progresso == alvo && t.fecha_em.is_none();
            (parada, !t.aberta && t.progresso == 0.0)
        };
        if fim {
            self.tmrTiras.set_enabled(ui, false);
            self.data.tiras.borrow_mut().ultimo_passo = None;
        }
        if some {
            self.pnlTiras.set_visible(ui, false);
        }
        self.repintar_tiras(ui);
    }



    pub fn btnFoto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some((imagem, _, _)) = &self.data.quadro else {
            self.aviso(ui, "ainda não há imagem para capturar");
            return;
        };
        match crate::exportar::png(imagem) {
            Ok(png) => {
                self.data.foto = Some(png);
                let nome = format!("{}.png", crate::exportar::nome_arquivo(&self.data.camera, self.data.pos_atual));
                self.dlgSalvarFoto.set_file_name(ui, nome);
                self.dlgSalvarFoto.execute(ui);
            }
            Err(e) => self.aviso(ui, &format!("não deu para capturar: {e}")),
        }
    }

    pub fn dlgSalvarFoto_select(&mut self, ui: &mut Ui, sender: crate::generated::SaveDialog, value: Vec<String>) {
        let _ = sender;
        let (Some(png), Some(caminho)) = (self.data.foto.take(), value.first()) else { return };
        match aylis::core::files::write(caminho, &png) {
            Ok(()) => toast(ui, &format!("imagem salva: {}", aylis::core::files::file_name(caminho))),
            Err(e) => self.aviso(ui, &format!("não deu para salvar a imagem: {e}")),
        }
    }

    // ------------------------------------------------- exportar um trecho

    /// O popup do trecho: de onde está tocando até um minuto depois (ou o fim gravado).
    pub fn btnExportar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(dia) = self.data.dia.clone() else { return };
        if self.data.exportando.is_none() {
            let de = if self.data.pos_atual > 0 { self.data.pos_atual } else { dia.inicio_ms };
            let ate = (de + MINUTO_MS).min(dia.fim_ms.max(de + 1000));
            self.edtExpInicio.set_text(ui, texto::hhmmss(de));
            self.edtExpFim.set_text(ui, texto::hhmmss(ate));
            self.pbExportar.set_visible(ui, false);
            self.btnExpSalvar.set_enabled(ui, true);
            self.btnExpCancelar.set_text(ui, "Fechar");
            self.conferir_trecho(ui);
        }
        let _ = self.popExportar.popup(ui, self.btnExportar);
    }

    pub fn edtExp_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        let _ = (sender, value);
        if self.data.exportando.is_none() {
            self.conferir_trecho(ui);
        }
    }

    /// Lê os dois horários e diz a duração, ou o que está errado.
    fn conferir_trecho(&mut self, ui: &mut Ui) -> Option<(i64, i64)> {
        let meia_noite = texto::meia_noite(self.data.dia.as_ref()?.inicio_ms);
        let de = crate::exportar::hora_no_dia(&self.edtExpInicio.text(ui), meia_noite);
        let ate = crate::exportar::hora_no_dia(&self.edtExpFim.text(ui), meia_noite);
        let (texto, ok) = match (de, ate) {
            (None, _) | (_, None) => ("use a hora como 14:05:30".to_owned(), None),
            (Some(a), Some(b)) if b <= a => ("o fim precisa ser depois do início".to_owned(), None),
            (Some(a), Some(b)) if b - a > crate::exportar::MAX_TRECHO_MS => (format!("no máximo {} minutos por vez", crate::exportar::MAX_TRECHO_MS / MINUTO_MS), None),
            (Some(a), Some(b)) => {
                let s = (b - a) / 1000;
                (format!("{} de vídeo, em MP4 (H.264/H.265 como gravado, com o som).", if s < 60 { format!("{s} s") } else { format!("{} min {:02} s", s / 60, s % 60) }), Some((a, b)))
            }
        };
        self.lblExpInfo.set_color(ui, ColorRef::token(if ok.is_some() { "text_muted" } else { "danger" }));
        self.lblExpInfo.set_text(ui, texto);
        self.btnExpSalvar.set_enabled(ui, ok.is_some());
        ok
    }

    pub fn btnExpSalvar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.data.exportando.is_some() {
            return;
        }
        let Some((de, ate)) = self.conferir_trecho(ui) else { return };
        self.data.trecho = (de, ate);
        let nome = format!("{}.mp4", crate::exportar::nome_arquivo(&self.data.camera, de));
        self.dlgSalvarVideo.set_file_name(ui, nome);
        self.dlgSalvarVideo.execute(ui);
    }

    /// Fechar, ou desistir da exportação em andamento.
    pub fn btnExpCancelar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        match &self.data.exportando {
            Some(parar) => parar.store(true, Ordering::SeqCst),
            None => {
                let _ = self.popExportar.close(ui);
            }
        }
    }

    /// O arquivo escolhido: baixa o trecho numa thread e grava ao terminar.
    pub fn dlgSalvarVideo_select(&mut self, ui: &mut Ui, sender: crate::generated::SaveDialog, value: Vec<String>) {
        let _ = sender;
        let Some(caminho) = value.first().cloned() else { return };
        if self.data.exportando.is_some() {
            return;
        }
        let parar = Arc::new(AtomicBool::new(false));
        self.data.exportando = Some(parar.clone());
        self.btnExpSalvar.set_enabled(ui, false);
        self.btnExpCancelar.set_text(ui, "Cancelar");
        self.pbExportar.set_value(ui, 0.0);
        self.pbExportar.set_visible(ui, true);
        self.lblExpInfo.set_color(ui, ColorRef::token("text_muted"));
        self.lblExpInfo.set_text(ui, "baixando o trecho...");
        let (camera, escopo, (de, ate)) = (self.data.camera.clone(), self.data.escopo.clone(), self.data.trecho);
        let raiz = self.form.id;
        let poster = ui.poster();
        let _ = std::thread::Builder::new().name("exportar".into()).spawn(move || {
            let p = poster.clone();
            let progresso = move |f: f32| {
                p.post(move |ui| {
                    ui.with_form::<FraPlayer>(raiz, move |me, ui| me.progresso_exportar(ui, f));
                });
            };
            let r = crate::exportar::trecho_mp4(&camera, &escopo, de, ate, &parar, &progresso);
            poster.post(move |ui| {
                ui.with_form::<FraPlayer>(raiz, move |me, ui| me.fim_exportar(ui, caminho, r));
            });
        });
    }

    fn progresso_exportar(&mut self, ui: &mut Ui, f: f32) {
        if self.data.exportando.is_some() {
            self.pbExportar.set_value(ui, (f * 100.0) as f64);
            self.lblExpInfo.set_text(ui, format!("baixando o trecho... {}%", (f * 100.0).round() as i32));
        }
    }

    fn fim_exportar(&mut self, ui: &mut Ui, caminho: String, r: Result<Vec<u8>, String>) {
        self.data.exportando = None;
        self.pbExportar.set_visible(ui, false);
        self.btnExpSalvar.set_enabled(ui, true);
        self.btnExpCancelar.set_text(ui, "Fechar");
        let (texto, ok) = match r.and_then(|mp4| aylis::core::files::write(&caminho, &mp4).map(|_| mp4.len()).map_err(|e| e.to_string())) {
            Ok(n) => (format!("trecho salvo: {} ({})", aylis::core::files::file_name(&caminho), texto::bytes(n as f64)), true),
            Err(e) => (format!("não exportou: {e}"), false),
        };
        self.lblExpInfo.set_color(ui, ColorRef::token(if ok { "text_muted" } else { "danger" }));
        self.lblExpInfo.set_text(ui, &texto);
        toast(ui, &texto);
    }
}
