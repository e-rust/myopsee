//! Os eventos do form fraEventos: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// Os eventos de um trecho da câmera (movimento e objetos), em grade de miniaturas. O
// toque num evento leva o player àquele instante.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::generated::FraEventos;
use crate::generated::principal::{Ir, navegar};
use crate::{nucleo, texto};

/// Teto de eventos na lista. O pedido leva um a mais: é assim que se sabe se sobrou
/// (pedir exatamente o teto devolve uma lista cheia sem dizer se ela acabou ali).
const TETO: usize = 10_000;
/// Largura mínima de um cartão, e a faixa da hora embaixo da miniatura.
const CARTAO_MIN: f32 = 190.0;
const RODAPE: f32 = 40.0;

#[derive(Clone)]
struct Evento {
    ms: i64,
    kind: String,
    name: String,
}

#[derive(Default)]
pub struct Data {
    camera: String,
    escopo: String,
    de: i64,
    ate: i64,
    eventos: Vec<Evento>,
    cortou: bool,
    /// Índices (em `eventos`) dos que o filtro deixa à vista, na ordem da grade.
    visiveis: Vec<usize>,
    miniaturas: HashMap<i64, Vec<u8>>,
    pedindo: HashSet<i64>,
    /// Muda a cada abertura: resposta de um pedido antigo não pinta a lista nova.
    geracao: u64,
}

impl FraEventos {
    /// Abre os eventos de `camera` entre `de` e `ate`. O mesmo trecho de novo não relê.
    pub fn abrir(&mut self, ui: &mut Ui, camera: &str, escopo: &str, de: i64, ate: i64) {
        if self.data.camera == camera && self.data.escopo == escopo && self.data.de == de && self.data.ate == ate && !self.data.eventos.is_empty() {
            return;
        }
        self.data.camera = camera.to_owned();
        self.data.escopo = escopo.to_owned();
        self.data.de = de;
        self.data.ate = ate;
        self.data.eventos.clear();
        self.data.miniaturas.clear();
        self.data.pedindo.clear();
        self.data.cortou = false;
        self.data.geracao += 1;
        self.lblTitulo.set_text(ui, camera);
        self.lblConta.set_text(ui, "");
        self.pintar(ui);
        self.lblVazio.set_text(ui, "carregando...");
        self.lblVazio.set_visible(ui, true);
        if camera.is_empty() || ate <= de {
            self.lblVazio.set_text(ui, "faltou câmera ou intervalo");
            return;
        }
        let uri = nucleo::api(&format!("/api/events?camera={}&fromMs={de}&toMs={ate}&limit={}", nucleo::enc(camera), TETO + 1), escopo);
        let ger = self.data.geracao;
        nucleo::pedir::<FraEventos>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.geracao != ger {
                return;
            }
            let j = match nucleo::json_ou_erro(&r) {
                Ok(j) => j,
                Err((_, e)) => {
                    f.lblVazio.set_text(ui, &format!("falhou: {e}"));
                    return;
                }
            };
            let mut evs: Vec<Evento> = j["events"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|e| Evento {
                            ms: e["startMs"].as_i64().unwrap_or(0),
                            kind: e["kind"].as_str().unwrap_or("").to_owned(),
                            name: e["name"].as_str().unwrap_or("").to_owned(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            // O que passou do teto não entra na lista, mas deixa marca (o "+" da conta).
            f.data.cortou = evs.len() > TETO;
            evs.truncate(TETO);
            f.data.eventos = evs;
            f.pintar(ui);
        });
    }

    fn filtro(&self, ui: &Ui) -> &'static str {
        match self.segFiltro.item_index(ui) {
            1 => "object",
            2 => "motion",
            _ => "",
        }
    }

    fn pintar(&mut self, ui: &mut Ui) {
        let filtro = self.filtro(ui);
        self.data.visiveis = self.data.eventos.iter().enumerate().filter(|(_, e)| filtro.is_empty() || e.kind == filtro).map(|(i, _)| i).collect();
        let linhas: Vec<Value> = self.data.visiveis.iter().map(|&i| json!({ "hora": texto::hhmmss(self.data.eventos[i].ms) })).collect();
        let _ = data_set(ui, self.cdsEventos.id).load_json(&Value::Array(linhas));
        let n = self.data.visiveis.len();
        if !self.data.eventos.is_empty() || self.data.geracao > 0 {
            self.lblConta.set_text(ui, &format!("{n} de {}{}", self.data.eventos.len(), if self.data.cortou { "+" } else { "" }));
        }
        self.lblVazio.set_visible(ui, n == 0);
        if n == 0 {
            self.lblVazio.set_text(ui, if self.data.eventos.is_empty() { "nenhum evento neste trecho" } else { "nada neste filtro" });
        } else if self.data.cortou {
            self.lblVazio.set_visible(ui, true);
            self.lblVazio.set_text(ui, "o trecho tem mais eventos do que a lista mostra");
        }
        self.ajustar_grade(ui);
    }

    /// Quantas colunas cabem e a altura do cartão (a miniatura em 16:9 mais a faixa da hora).
    fn ajustar_grade(&mut self, ui: &mut Ui) {
        let tela = crate::tamanho(ui, self.form.id).0;
        if tela <= 0.0 {
            return;
        }
        let largura = tela - 24.0;
        let colunas = ((largura / CARTAO_MIN).floor() as i64).clamp(1, 8).max(if largura >= 320.0 { 2 } else { 1 });
        let celula = largura / colunas as f32;
        let altura = ((celula - 12.0) * 9.0 / 16.0 + RODAPE + 12.0).round();
        let _ = ui.set_prop(self.drEventos.id, "columns", PropValue::Int(colunas));
        let _ = ui.set_prop(self.drEventos.id, "item_height", PropValue::Float(altura as f64));
    }

    /// As peças do cartão `i` (da grade), e a miniatura se já veio; senão, pede.
    fn pintar_cartao(&mut self, ui: &mut Ui, i: usize) {
        let Some(e) = self.data.visiveis.get(i).and_then(|&k| self.data.eventos.get(k)).cloned() else { return };
        let lista = self.drEventos.id;
        let peca = |ui: &Ui, id: ComponentId| VirtualList::part(ui, lista, i, id);
        if let Some(l) = peca(ui, self.lblHora.id) {
            let _ = ui.set_prop(l, "text", PropValue::from(texto::hhmmss(e.ms)));
        }
        if let Some(l) = peca(ui, self.lblNome.id) {
            // Evento de objeto traz a classe da rede ("motorcycle"); o de movimento não tem nome.
            let nome = if !e.name.is_empty() { e.name.clone() } else if e.kind == "motion" { "movimento".into() } else { e.kind.clone() };
            let _ = ui.set_prop(l, "text", PropValue::from(nome));
        }
        if let Some(p) = peca(ui, self.pinEv.id) {
            let _ = ui.set_prop(p, "fill", PropValue::from(if e.kind == "object" { "primary" } else { "warning" }));
        }
        let mini = self.data.miniaturas.get(&e.ms).cloned();
        if let Some(img) = peca(ui, self.imgEv.id) {
            if let Some(iv) = ui.get_mut::<ImageView>(img) {
                iv.set_picture(mini.clone().map(Image::encoded));
            }
        }
        if mini.is_none() && self.data.pedindo.insert(e.ms) {
            let uri = nucleo::api(&format!("/api/thumb?camera={}&ms={}", nucleo::enc(&self.data.camera), e.ms), &self.data.escopo);
            let ger = self.data.geracao;
            nucleo::pedir::<FraEventos>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
                if f.data.geracao != ger {
                    return;
                }
                if r.status == 200 && !r.body.is_empty() {
                    f.data.miniaturas.insert(e.ms, r.body);
                    if let Some(j) = f.data.visiveis.iter().position(|&k| f.data.eventos.get(k).is_some_and(|x| x.ms == e.ms)) {
                        if VirtualList::visible(ui, f.drEventos.id).contains(&j) {
                            f.pintar_cartao(ui, j);
                        }
                    }
                }
            });
        }
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraEventos {
    pub fn fraEventos_resize(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        // A grade ocupa a tela toda; a barra de cima acompanha (sem a coluna de 880).
        self.ajustar_grade(ui);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        navegar(ui, sender.id, Ir::Player);
    }

    pub fn segFiltro_change(&mut self, ui: &mut Ui, sender: crate::generated::SegmentedControl, value: i64) {
        let _ = (sender, value);
        self.pintar(ui);
    }

    pub fn drEventos_bind(&mut self, ui: &mut Ui, sender: crate::generated::DataRepeater, value: i64) {
        let _ = sender;
        if value >= 0 {
            self.pintar_cartao(ui, value as usize);
        }
    }

    pub fn crdEv_click(&mut self, ui: &mut Ui, sender: crate::generated::Panel) {
        let Some(i) = VirtualList::index_of(ui, self.drEventos.id, sender.id) else { return };
        let Some(e) = self.data.visiveis.get(i).and_then(|&k| self.data.eventos.get(k)) else { return };
        let ms = e.ms;
        navegar(ui, sender.id, Ir::Instante(ms));
    }
}
