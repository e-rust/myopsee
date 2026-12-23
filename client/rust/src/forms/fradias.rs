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
use crate::{estado, nucleo, texto, por_na_linha};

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
    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::VoltarDosDias);
    }

    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        let eh_dia = self.data.dias.get(i).is_some_and(Option::is_some);
        if let Some(id) = VirtualList::part(ui, sender, i, self.crdItem.id) {
            let _ = ui.set_prop(id, "visible", eh_dia);
        }
        if let Some(id) = VirtualList::part(ui, sender, i, self.lblVazio.id) {
            let _ = ui.set_prop(id, "visible", !eh_dia);
        }
        let Some((rotulo, sub, cob, erro)) = self.data.textos.get(i).cloned() else { return };
        por_na_linha(ui, sender, i, self.lblRotulo.id, "text", rotulo);
        por_na_linha(ui, sender, i, self.lblSub.id, "text", sub.clone());
        por_na_linha(ui, sender, i, self.lblVazio.id, "text", sub);
        por_na_linha(ui, sender, i, self.lblVazio.id, "color", if erro { "danger" } else { "text_muted" });
        por_na_linha(ui, sender, i, self.pbCobertura.id, "value", cob);
    }

    pub fn crdItem_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = VirtualList::index_of(ui, self.drLista.id, sender) else { return };
        let Some(Some(dia)) = self.data.dias.get(i).cloned() else { return };
        navegar(ui, sender, Ir::Gravacao { dia, ms: None });
    }
}
