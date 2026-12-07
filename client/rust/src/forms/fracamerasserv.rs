//! Os eventos do form fraCamerasServ: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// O cadastro de câmeras DO SERVIDOR (`/api/config/cameras`): a lista. O toque abre o
// editor (fraCameraServ). Senha nunca vem do servidor: a lista só diz o endereço.

use serde_json::{Value, json};

use crate::generated::FraCamerasServ;
use crate::generated::principal::{Ir, navegar};
use crate::{coluna, estado, nucleo};

#[derive(Default)]
pub struct Data {
    cameras: Vec<Value>,
}

impl FraCamerasServ {
    pub fn abrir(&mut self, ui: &mut Ui) {
        let serv = estado::serv_atual();
        self.lblTitulo.set_text(ui, if serv.is_empty() { "Câmeras do servidor".to_owned() } else { format!("Câmeras de {serv}") });
        self.lblVazio.set_text(ui, "carregando...");
        self.lblVazio.set_visible(ui, true);
        let uri = nucleo::api("/api/config/cameras", &serv);
        nucleo::pedir::<FraCamerasServ>(ui, self.form.id, "GET", uri, Vec::new(), |f, ui, r| match nucleo::json_ou_erro(&r) {
            Ok(j) => {
                f.data.cameras = j["cameras"].as_array().cloned().unwrap_or_default();
                f.pintar(ui);
            }
            Err((_, e)) => {
                f.data.cameras.clear();
                f.pintar(ui);
                f.lblVazio.set_text(ui, &e);
                f.lblVazio.set_visible(ui, true);
            }
        });
    }

    fn pintar(&mut self, ui: &mut Ui) {
        let linhas: Vec<Value> = self.data.cameras.iter().map(|c| json!({ "nome": c["name"] })).collect();
        let _ = data_set(ui, self.cdsCams.id).load_json(&Value::Array(linhas));
        self.lblVazio.set_text(ui, "nenhuma câmera cadastrada");
        self.lblVazio.set_visible(ui, self.data.cameras.is_empty());
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraCamerasServ {
    pub fn fraCamerasServ_resize(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0), (self.drCams.id, 12.0)]);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        navegar(ui, sender.id, Ir::VoltarCameras);
    }

    pub fn btnNova_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        navegar(ui, sender.id, Ir::EditarCameraServ(None));
    }

    pub fn drCams_bind(&mut self, ui: &mut Ui, sender: crate::generated::DataRepeater, value: i64) {
        let Some(c) = self.data.cameras.get(value.max(0) as usize).cloned() else { return };
        let (lista, i) = (sender.id, value as usize);
        let peca = |ui: &Ui, id: ComponentId| VirtualList::part(ui, lista, i, id);
        if let Some(l) = peca(ui, self.lblNomeCam.id) {
            let _ = ui.set_prop(l, "text", PropValue::from(c["name"].as_str().unwrap_or("").to_owned()));
        }
        if let Some(l) = peca(ui, self.lblUrlCam.id) {
            let url = c["endpoints"][0]["url"].as_str().filter(|u| !u.is_empty()).unwrap_or("sem endereço").to_owned();
            let _ = ui.set_prop(l, "text", PropValue::from(url));
        }
        // Um ponto só, e não a palavra: verde habilitada, cinza parada.
        if let Some(p) = peca(ui, self.pinCam.id) {
            let ligada = c["enabled"].as_bool() != Some(false);
            let _ = ui.set_prop(p, "fill", PropValue::from(if ligada { "ok" } else { "border" }));
        }
    }

    pub fn crdCam_click(&mut self, ui: &mut Ui, sender: crate::generated::Panel) {
        let Some(i) = VirtualList::index_of(ui, self.drCams.id, sender.id) else { return };
        let Some(c) = self.data.cameras.get(i).cloned() else { return };
        navegar(ui, sender.id, Ir::EditarCameraServ(Some(c)));
    }
}
