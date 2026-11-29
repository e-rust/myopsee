//! Os eventos do form fraParametros: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// Os parâmetros do servidor (`/api/settings`) e a senha dele (`/api/auth/...`).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::generated::FraParametros;
use crate::generated::principal::{Ir, navegar};
use crate::{coluna, estado, linhas, nucleo};

#[derive(Default)]
pub struct Data {
    /// Todos os parâmetros (chave, valor).
    params: Vec<(String, String)>,
    /// Os que estão na lista agora (o filtro).
    visiveis: Vec<String>,
    mudados: BTreeMap<String, String>,
}

impl FraParametros {
    pub fn abrir(&mut self, ui: &mut Ui) {
        let serv = estado::serv_atual();
        self.lblTitulo.set_text(ui, if serv.is_empty() { "Parâmetros".to_owned() } else { serv });
        self.recado(ui, "", false);
        self.carregar_senha(ui);
        self.carregar(ui, None);
    }

    fn recado(&mut self, ui: &mut Ui, texto: &str, erro: bool) {
        self.lblErro.set_text(ui, texto);
        self.lblErro.set_color(ui, crate::cor(if erro { "danger" } else { "text" }));
    }

    /// O estado da senha. Servidor de versão anterior não tem a rota: o bloco some.
    fn carregar_senha(&mut self, ui: &mut Ui) {
        self.pnlSenha.set_visible(ui, false);
        self.lblSenhaErro.set_text(ui, "");
        self.edtSenhaNova.set_text(ui, "");
        self.edtSenhaRepita.set_text(ui, "");
        let uri = nucleo::api("/api/auth/status", &estado::serv_atual());
        nucleo::pedir::<FraParametros>(ui, self.form.id, "GET", uri, Vec::new(), |f, ui, r| f.pintar_senha(ui, r.status, r.json_value()));
    }

    fn pintar_senha(&mut self, ui: &mut Ui, status: u16, j: Value) {
        if !(200..300).contains(&status) || !j["enabled"].is_boolean() {
            return;
        }
        self.pnlSenha.set_visible(ui, true);
        // Só sobrescreve quando o servidor DISSE o usuário.
        if let Some(u) = j["user"].as_str().filter(|u| !u.is_empty()) {
            self.edtSenhaUsuario.set_text(ui, u);
        }
        let precisa = j["needsSetup"].as_bool().unwrap_or(false);
        let estado = if j["enabled"].as_bool() != Some(true) {
            "autenticação desligada neste servidor (auth.enabled)"
        } else if precisa {
            "ainda sem senha — defina uma antes de pôr este servidor num endereço alcançável de fora"
        } else {
            "definida"
        };
        self.lblSenhaEstado.set_text(ui, estado);
        self.btnSenhaSalvar.set_text(ui, if precisa { "Definir senha" } else { "Trocar senha" });
    }

    /// Relê a lista sem apagar a mensagem que diz o que aconteceu.
    fn carregar(&mut self, ui: &mut Ui, aviso: Option<String>) {
        self.data.mudados.clear();
        self.data.params.clear();
        self.lblVazio.set_text(ui, "carregando...");
        self.lblVazio.set_visible(ui, true);
        self.filtrar(ui);
        let uri = nucleo::api("/api/settings", &estado::serv_atual());
        nucleo::pedir::<FraParametros>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            let j = r.json_value();
            if let Some(e) = j["error"].as_str() {
                f.lblVazio.set_visible(ui, false);
                f.recado(ui, &format!("falhou: {e}"), true);
                return;
            }
            f.data.params = j["settings"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|p| {
                    let v = match &p["value"] {
                        Value::String(s) => s.clone(),
                        Value::Null => String::new(),
                        o => o.to_string(),
                    };
                    (p["key"].as_str().unwrap_or("").to_owned(), v)
                })
                .collect();
            f.filtrar(ui);
            if let Some(a) = &aviso {
                f.recado(ui, a, false);
            }
        });
    }

    fn filtrar(&mut self, ui: &mut Ui) {
        let filtro = self.edtFiltro.text(ui).trim().to_lowercase();
        let mut linhas = Vec::new();
        self.data.visiveis.clear();
        for (k, v) in &self.data.params {
            if !filtro.is_empty() && !k.to_lowercase().contains(&filtro) {
                continue;
            }
            let valor = self.data.mudados.get(k).cloned().unwrap_or_else(|| v.clone());
            linhas.push(json!({ "chave": k, "valor": valor }));
            self.data.visiveis.push(k.clone());
        }
        if !self.data.params.is_empty() {
            self.lblVazio.set_text(ui, "nada com esse filtro");
            self.lblVazio.set_visible(ui, linhas.is_empty());
        }
        let _ = data_set(ui, self.cdsLista.id).load_json(&Value::Array(linhas));
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraParametros {
    pub fn fraParametros_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0), (self.layTopo.id, 12.0), (self.drLista.id, 12.0)]);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::VoltarCameras);
    }

    pub fn btnSalvar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        if self.data.mudados.is_empty() {
            self.recado(ui, "nada mudou", false);
            return;
        }
        self.recado(ui, "salvando...", false);
        let corpo = json!(self.data.mudados).to_string().into_bytes();
        let uri = nucleo::api("/api/settings", &estado::serv_atual());
        nucleo::pedir::<FraParametros>(ui, self.form.id, "POST", uri, corpo, |f, ui, r| {
            let j = r.json_value();
            if let Some(e) = j["error"].as_str() {
                f.recado(ui, &format!("falhou: {e}"), true);
                return;
            }
            let recusadas = j["unknown"].as_array().map_or(0, Vec::len);
            let mut aviso = format!("{} gravado(s)", j["saved"].as_i64().unwrap_or(0));
            if recusadas > 0 {
                aviso.push_str(&format!(", {recusadas} chave(s) desconhecida(s)"));
            }
            if let Some(n) = j["note"].as_str().filter(|n| !n.is_empty()) {
                aviso.push_str(&format!("  --  {n}"));
            }
            f.carregar(ui, Some(aviso));
        });
    }

    pub fn btnSenhaSalvar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let nova = self.edtSenhaNova.text(ui);
        if nova.chars().count() < 8 {
            self.lblSenhaErro.set_color(ui, crate::cor("danger"));
            self.lblSenhaErro.set_text(ui, "ao menos 8 caracteres");
            return;
        }
        if nova != self.edtSenhaRepita.text(ui) {
            self.lblSenhaErro.set_color(ui, crate::cor("danger"));
            self.lblSenhaErro.set_text(ui, "as duas não batem");
            return;
        }
        self.lblSenhaErro.set_color(ui, crate::cor("text"));
        self.lblSenhaErro.set_text(ui, "gravando...");
        let corpo = json!({ "user": self.edtSenhaUsuario.text(ui).trim(), "password": nova }).to_string().into_bytes();
        let uri = nucleo::api("/api/auth/password", &estado::serv_atual());
        nucleo::pedir::<FraParametros>(ui, self.form.id, "POST", uri, corpo, |f, ui, r| {
            if !(200..300).contains(&r.status) {
                let e = r.json_value()["error"].as_str().map_or_else(|| format!("erro {}", r.status), str::to_owned);
                f.lblSenhaErro.set_color(ui, crate::cor("danger"));
                f.lblSenhaErro.set_text(ui, &e);
                return;
            }
            f.carregar_senha(ui);
            // Trocar a senha derruba as sessões, e a credencial do cadastro virou a antiga.
            f.lblSenhaErro.set_color(ui, crate::cor("text"));
            f.lblSenhaErro.set_text(ui, if estado::com_servidor() { "senha trocada — atualize-a no cadastro do servidor" } else { "senha trocada" });
        });
    }

    pub fn edtFiltro_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.filtrar(ui);
    }

    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        let Some(k) = self.data.visiveis.get(i).cloned() else { return };
        let v = self.data.mudados.get(&k).cloned().or_else(|| self.data.params.iter().find(|(c, _)| *c == k).map(|(_, v)| v.clone())).unwrap_or_default();
        linhas::por(ui, sender, i, "lblChave", "text", k);
        linhas::por(ui, sender, i, "edtValor", "text", v);
    }

    pub fn edtValor_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let Some(i) = linhas::indice(ui, self.drLista.id, sender) else { return };
        let (Some(k), Some(t)) = (self.data.visiveis.get(i).cloned(), args.text()) else { return };
        let original = self.data.params.iter().find(|(c, _)| *c == k).map(|(_, v)| v.clone()).unwrap_or_default();
        if t == original && !self.data.mudados.contains_key(&k) {
            return; // o próprio preenchimento da linha
        }
        self.data.mudados.insert(k, t.to_owned());
    }
}
