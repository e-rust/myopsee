//! Os eventos do form fraDias: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// Os dias gravados de uma câmera, do mais recente para o mais antigo, com a barra de
// cobertura: bater o olho e ver onde há buraco.

use serde_json::{Value, json};

use crate::estado::Dia;
use crate::generated::FraDias;
use crate::generated::principal::{Ir, navegar};
use crate::{coluna, estado, linhas, nucleo, texto};

#[derive(Default)]
pub struct Data {
    dias: Vec<Option<Dia>>,
    /// O que cada linha mostra: rótulo, linha de baixo, cobertura (%) e se é erro.
    textos: Vec<(String, String, f64, bool)>,
    camera: String,
}

impl FraDias {
    pub fn abrir(&mut self, ui: &mut Ui, camera: &str) {
        estado::com(|e| e.cam_atual = camera.to_owned());
        self.data.camera = camera.to_owned();
        self.lblTitulo.set_text(ui, camera);
        self.lblConta.set_text(ui, "");
        self.recado(ui, "carregando...", false);
        let uri = nucleo::api(&format!("/api/days?camera={}", nucleo::enc(camera)), &estado::serv_atual());
        let cam = camera.to_owned();
        nucleo::pedir::<FraDias>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.camera != cam {
                return;
            }
            match nucleo::json_ou_erro(&r) {
                Ok(j) => f.pintar(ui, j["days"].as_array().cloned().unwrap_or_default()),
                Err((_, m)) => f.recado(ui, &m, true),
            }
        });
    }

    /// Uma linha só, de recado (carregando, sem gravação, erro).
    fn recado(&mut self, ui: &mut Ui, texto: &str, erro: bool) {
        self.data.dias = vec![None];
        self.data.textos = vec![(String::new(), texto.to_owned(), 0.0, erro)];
        let _ = data_set(ui, self.cdsLista.id).load_json(&json!([{ "tipo": if erro { "erro" } else { "vazio" }, "sub": texto }]));
    }

    fn pintar(&mut self, ui: &mut Ui, mut dias: Vec<Value>) {
        // Do mais recente para o mais antigo, ordenado AQUI.
        dias.sort_by_key(|d| std::cmp::Reverse(d["startMs"].as_i64().unwrap_or(0)));
        self.lblConta.set_text(ui, format!("{} dias", dias.len()));
        if dias.is_empty() {
            self.recado(ui, "sem gravação", false);
            return;
        }
        let mut linhas = Vec::new();
        self.data.dias.clear();
        self.data.textos.clear();
        for d in dias {
            let dia = d["day"].as_str().unwrap_or("").to_owned();
            let cob = d["coverage"].as_f64().unwrap_or(0.0);
            let sub = format!("{}  ·  {}% do dia", texto::duracao(d["recordedMs"].as_i64().unwrap_or(0)), (cob * 100.0).round());
            linhas.push(json!({ "tipo": "dia", "dia": dia, "rotulo": texto::rotulo_dia(&dia), "sub": sub, "cobertura": (cob * 100.0).round() }));
            self.data.textos.push((texto::rotulo_dia(&dia), sub.clone(), (cob * 100.0).round(), false));
            self.data.dias.push(Some(Dia { dia, inicio_ms: d["startMs"].as_i64().unwrap_or(0), fim_ms: d["endMs"].as_i64().unwrap_or(0) }));
        }
        let _ = data_set(ui, self.cdsLista.id).load_json(&Value::Array(linhas));
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraDias {
    pub fn fraDias_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0), (self.drLista.id, 12.0)]);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::VoltarDosDias);
    }

    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        let eh_dia = self.data.dias.get(i).is_some_and(Option::is_some);
        if let Some(id) = linhas::peca(ui, sender, i, "crdItem") {
            let _ = ui.set_prop(id, "visible", eh_dia);
        }
        if let Some(id) = linhas::peca(ui, sender, i, "lblVazio") {
            let _ = ui.set_prop(id, "visible", !eh_dia);
        }
        let Some((rotulo, sub, cob, erro)) = self.data.textos.get(i).cloned() else { return };
        linhas::por(ui, sender, i, "lblRotulo", "text", rotulo);
        linhas::por(ui, sender, i, "lblSub", "text", sub.clone());
        linhas::por(ui, sender, i, "lblVazio", "text", sub);
        linhas::por(ui, sender, i, "lblVazio", "color", if erro { "danger" } else { "text_muted" });
        linhas::por(ui, sender, i, "pbCobertura", "value", cob);
    }

    pub fn crdItem_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = linhas::indice(ui, self.drLista.id, sender) else { return };
        let Some(Some(dia)) = self.data.dias.get(i).cloned() else { return };
        navegar(ui, sender, Ir::Gravacao { dia, ms: None });
    }
}
