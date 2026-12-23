//! Os eventos do form fraPosicoes: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// As posições guardadas da câmera, sobre o vídeo: é o enquadramento que se está vendo
// que vai ser guardado. Cada posição tem uma linha, e apagar pede um segundo toque.

use serde_json::{Value, json};

use crate::generated::{FraPlayer, FraPosicoes};
use crate::por_na_linha;

#[derive(Default)]
pub struct Data {
    via: String,
    itens: Vec<(String, String)>,
    /// A linha armada para apagar (o primeiro toque só arma).
    armada: Option<usize>,
}

impl FraPosicoes {
    /// Abre. Criar posição nova só existe no ONVIF (a câmera escolhe o token); no DVRIP
    /// as quatro já estão na lista, vazias ou não.
    pub fn abrir(&mut self, ui: &mut Ui, via: &str, lista: Option<Vec<(String, String)>>) {
        self.data.via = via.to_owned();
        self.btnNova.set_visible(ui, via == "onvif");
        self.lblAjuda.set_text(
            ui,
            if via == "onvif" {
                "Guardar grava o enquadramento que está na tela agora."
            } else {
                "São quatro posições fixas. Guardar grava o enquadramento que está na tela agora por cima da que você escolher."
            },
        );
        self.pintar(ui, lista);
    }

    pub fn pintar(&mut self, ui: &mut Ui, lista: Option<Vec<(String, String)>>) {
        self.data.armada = None;
        self.data.itens = if self.data.via == "onvif" { lista.unwrap_or_default() } else { (1..=4).map(|i| (i.to_string(), format!("posição {i}"))).collect() };
        if self.data.itens.is_empty() {
            self.lblAjuda.set_text(ui, "Nenhuma posição guardada ainda.");
        }
        let linhas: Vec<Value> = self.data.itens.iter().map(|(v, n)| json!({ "valor": v, "nome": n })).collect();
        self.drLista.set_height(ui, (self.data.itens.len().clamp(1, 6) * 56) as f64);
        let _ = data_set(ui, self.cdsLista.id).load_json(&Value::Array(linhas));
    }

    pub fn recado(&mut self, ui: &mut Ui, texto: &str) {
        self.lblAjuda.set_text(ui, texto);
    }

    fn mexer(&mut self, ui: &mut Ui, op: &str, i: Option<usize>) {
        let (valor, nome) = i.and_then(|i| self.data.itens.get(i).cloned()).unwrap_or_else(|| (String::new(), "posição nova".into()));
        let op = op.to_owned();
        ui.with_form::<FraPlayer>(self.form.id, move |p, ui| p.mexer_posicao(ui, op, valor, nome));
    }

    fn fechar(&mut self, ui: &mut Ui) {
        ui.with_form::<FraPlayer>(self.form.id, |p, ui| p.fechar_posicoes(ui));
    }

    fn pintar_armada(&mut self, ui: &mut Ui) {
        for i in 0..self.data.itens.len() {
            if let Some(b) = VirtualList::part(ui, self.drLista.id, i, self.btnApagar.id) {
                let armada = self.data.armada == Some(i);
                let _ = ui.set_prop(b, "text", if armada { "confirmar" } else { "apagar" });
                let _ = ui.set_prop(b, "fill", if armada { "danger" } else { "transparent" });
                let _ = ui.set_prop(b, "text_color", if armada { "on_danger" } else { "danger" });
            }
        }
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraPosicoes {
    /// Tocar fora da caixa fecha, como em qualquer diálogo.
    pub fn fraPosicoes_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        if sender == self.form.id {
            self.fechar(ui);
        }
    }

    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Value(PropValue::Int(i)) = args {
            let i = *i as usize;
            let nome = self.data.itens.get(i).map(|x| x.1.clone()).unwrap_or_default();
            por_na_linha(ui, sender, i, self.lblNome.id, "text", nome);
        }
        self.pintar_armada(ui);
    }

    pub fn btnApagar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = VirtualList::index_of(ui, self.drLista.id, sender) else { return };
        if self.data.armada == Some(i) {
            self.data.armada = None;
            self.tmrDesarmar.set_enabled(ui, false);
            self.pintar_armada(ui);
            self.mexer(ui, "apagar", Some(i));
            return;
        }
        // Desarma sozinho: botão vermelho esquecido é armadilha para o próximo toque.
        self.data.armada = Some(i);
        self.tmrDesarmar.set_enabled(ui, false);
        self.tmrDesarmar.set_enabled(ui, true);
        self.pintar_armada(ui);
    }

    pub fn btnGuardar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = VirtualList::index_of(ui, self.drLista.id, sender) else { return };
        self.mexer(ui, "gravar", Some(i));
    }

    pub fn btnFechar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.fechar(ui);
    }

    /// Sem número: a câmera cria em vez de sobrescrever, e batiza sozinha.
    pub fn btnNova_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.mexer(ui, "gravar", None);
    }

    pub fn tmrDesarmar_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.tmrDesarmar.set_enabled(ui, false);
        self.data.armada = None;
        self.pintar_armada(ui);
    }
}
