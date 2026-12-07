//! Os eventos do form fraCameraServ: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// Uma câmera do cadastro DO SERVIDOR. O que ela NÃO faz, de propósito:
//
// * não renomeia: o nome é o da pasta em disco, o da rota RTSP e o `?camera=` de tudo;
//   renomear separaria a câmera das gravações dela;
// * não apaga: apagar a linha leva junto, por cascata, o inventário das gravações e os
//   eventos. Para parar uma câmera basta desligar "habilitada";
// * não mostra senha: ela nunca sai do servidor. Campo vazio = mantenha a que está lá.
//
// Ao salvar, o servidor reinicia só a captura desta câmera, em alguns segundos.

use serde_json::{Value, json};

use crate::generated::FraCameraServ;
use crate::generated::principal::{Ir, navegar};
use crate::{coluna, estado, linhas, nucleo};

const ALTURA_ROTA: usize = 296;

#[derive(Default)]
pub struct Data {
    /// A câmera em edição (uma cópia: desistir não deixa nada pela metade). Sem `id`: nova.
    cam: Value,
    /// Os caminhos (`endpoints`), cada um com o que o servidor mandou (`label`...) e o que
    /// foi digitado por cima.
    rotas: Vec<Value>,
}

impl FraCameraServ {
    pub fn editar(&mut self, ui: &mut Ui, cam: Option<Value>) {
        self.carregar(ui, cam.unwrap_or_else(|| json!({ "enabled": true, "recordAudio": true })));
        self.recado(ui, "", false);
    }

    fn carregar(&mut self, ui: &mut Ui, cam: Value) {
        let existe = cam["id"].as_i64().is_some_and(|i| i > 0);
        let nome = cam["name"].as_str().unwrap_or("").to_owned();
        self.lblTitulo.set_text(ui, if existe { nome.clone() } else { "Nova câmera".into() });
        self.edtNome.set_text(ui, &nome);
        // O nome só se escreve uma vez.
        self.edtNome.set_enabled(ui, !existe);
        self.lblNomeAjuda.set_visible(ui, !existe);
        self.lblAviso.set_visible(ui, existe);
        self.swAtiva.set_checked(ui, cam["enabled"].as_bool() != Some(false));
        self.swAudio.set_checked(ui, cam["recordAudio"].as_bool() != Some(false));
        self.edtPtz.set_text(ui, cam["ptz"].as_str().unwrap_or(""));
        self.data.rotas = cam["endpoints"].as_array().cloned().filter(|a| !a.is_empty()).unwrap_or_else(|| vec![json!({ "transport": "tcp,udp" })]);
        // A senha nunca vem; o campo nasce vazio.
        for r in &mut self.data.rotas {
            r["password"] = "".into();
        }
        self.data.cam = cam;
        self.pintar_rotas(ui);
        self.sbForm.set_scroll_position(ui, 0.0);
    }

    fn recado(&mut self, ui: &mut Ui, texto: &str, erro: bool) {
        self.lblMsg.set_text(ui, texto);
        self.lblMsg.set_color(ui, crate::cor(if erro { "danger" } else { "text" }));
    }

    fn pintar_rotas(&mut self, ui: &mut Ui) {
        let linhas: Vec<Value> = self.data.rotas.iter().map(|r| json!({ "url": r["url"] })).collect();
        let n = linhas.len().max(1);
        let _ = data_set(ui, self.cdsRotas.id).load_json(&Value::Array(linhas));
        self.drRotas.set_height(ui, (n * ALTURA_ROTA) as f64);
    }

    fn campo_da_rota(&mut self, ui: &Ui, sender: ComponentId, campo: &str, valor: String) {
        let Some(i) = linhas::indice(ui, self.drRotas.id, sender) else { return };
        if let Some(r) = self.data.rotas.get_mut(i) {
            r[campo] = valor.into();
        }
    }

    /// O que está nos campos, ou `None` com o erro na tela.
    fn montar(&mut self, ui: &mut Ui) -> Option<Value> {
        let mut c = self.data.cam.clone();
        if !c.is_object() {
            c = json!({});
        }
        let nome = self.edtNome.text(ui).trim().to_owned();
        if nome.is_empty() {
            self.recado(ui, "a câmera precisa de um nome", true);
            return None;
        }
        if self.data.rotas.iter().any(|r| r["url"].as_str().unwrap_or("").trim().is_empty()) {
            self.recado(ui, "há um caminho sem URL", true);
            return None;
        }
        c["name"] = nome.into();
        c["enabled"] = self.swAtiva.checked(ui).into();
        c["recordAudio"] = self.swAudio.checked(ui).into();
        c["ptz"] = self.edtPtz.text(ui).trim().into();
        c["endpoints"] = Value::Array(
            self.data
                .rotas
                .iter()
                .map(|r| {
                    let mut r = r.clone();
                    if let Some(o) = r.as_object_mut() {
                        o.remove("temSenha");
                    }
                    r["url"] = r["url"].as_str().unwrap_or("").trim().into();
                    r
                })
                .collect(),
        );
        Some(c)
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraCameraServ {
    pub fn fraCameraServ_resize(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        let largura = crate::tamanho(ui, self.form.id).0;
        let lado = ((largura - coluna::LARGURA) / 2.0).max(0.0) + 12.0;
        if let Some(c) = ui.control_mut(self.sbForm.id) {
            let p = c.padding();
            c.set_padding(Bounds::new(lado, p.top, lado, p.bottom));
        }
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0)]);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        navegar(ui, sender.id, Ir::CamerasServ);
    }

    pub fn btnSalvar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(c) = self.montar(ui) else { return };
        self.recado(ui, "gravando...", false);
        let serv = estado::serv_atual();
        let uri = nucleo::api("/api/config/cameras", &serv);
        nucleo::pedir::<FraCameraServ>(ui, self.form.id, "POST", uri, c.to_string().into_bytes(), move |f, ui, r| {
            let j = match nucleo::json_ou_erro(&r) {
                Ok(j) => j,
                Err((_, e)) => {
                    f.recado(ui, &e, true);
                    return;
                }
            };
            // Reabre com o que FICOU gravado: se o servidor ajustou algo, vale o dele.
            let id = j["id"].as_i64().unwrap_or(0);
            let uri = nucleo::api("/api/config/cameras", &serv);
            nucleo::pedir::<FraCameraServ>(ui, f.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
                let gravada = r.json_value()["cameras"].as_array().and_then(|a| a.iter().find(|c| c["id"].as_i64() == Some(id)).cloned());
                if let Some(c) = gravada {
                    f.carregar(ui, c);
                }
                f.recado(ui, "gravado. A captura desta câmera reinicia em alguns segundos.", false);
            });
        });
    }

    /// Procura o ONVIF A PARTIR DO SERVIDOR: quem vai mandar o comando de PTZ é ele, e o que
    /// este aparelho alcança não é o que o servidor alcança.
    pub fn btnProcurar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let r0 = self.data.rotas.first().cloned().unwrap_or_default();
        let url = r0["url"].as_str().unwrap_or("").trim().to_owned();
        if url.is_empty() {
            self.recado(ui, "escreva a URL do caminho preferido primeiro", true);
            return;
        }
        self.recado(ui, "procurando nas portas comuns...", false);
        let corpo = json!({ "url": url, "user": r0["user"].as_str().unwrap_or(""), "password": r0["password"].as_str().unwrap_or("") });
        let uri = nucleo::api("/api/config/ptz/procurar", &estado::serv_atual());
        nucleo::pedir::<FraCameraServ>(ui, self.form.id, "POST", uri, corpo.to_string().into_bytes(), |f, ui, r| {
            let j = match nucleo::json_ou_erro(&r) {
                Ok(j) => j,
                Err((_, e)) => {
                    f.recado(ui, &e, true);
                    return;
                }
            };
            if let Some(m) = j["melhor"].as_str().filter(|m| !m.is_empty()) {
                f.edtPtz.set_text(ui, m);
                f.recado(ui, &format!("achei em {m}. Salve para valer."), false);
                return;
            }
            let portas: Vec<String> = j["achados"].as_array().map(|a| a.iter().map(|x| x["porta"].to_string()).collect()).unwrap_or_default();
            let m = if portas.is_empty() {
                "não achei ONVIF nas portas comuns. Se a câmera for dvrip, a PTZ dela vai pela conexão de vídeo e este campo fica vazio.".to_owned()
            } else {
                format!("responde ONVIF na porta {}, mas essa câmera não tem PTZ", portas.join(", "))
            };
            f.recado(ui, &m, false);
        });
    }

    pub fn drRotas_bind(&mut self, ui: &mut Ui, sender: crate::generated::DataRepeater, value: i64) {
        let i = value.max(0) as usize;
        let Some(r) = self.data.rotas.get(i).cloned() else { return };
        let lista = sender.id;
        let s = |v: &Value| v.as_str().unwrap_or("").to_owned();
        linhas::por(ui, lista, i, "lblRotaTitulo", "text", if i == 0 { "preferido".to_owned() } else { format!("alternativo {i}") });
        linhas::por(ui, lista, i, "edtRotaUrl", "text", s(&r["url"]));
        linhas::por(ui, lista, i, "edtRotaUsuario", "text", s(&r["user"]));
        linhas::por(ui, lista, i, "edtRotaSenha", "text", s(&r["password"]));
        linhas::por(ui, lista, i, "edtRotaTransporte", "text", r["transport"].as_str().unwrap_or("tcp,udp").to_owned());
        let guardada = r["temSenha"].as_bool() == Some(true);
        linhas::por(ui, lista, i, "edtRotaSenha", "placeholder", if guardada { "Senha (guardada; escreva para trocar)" } else { "Senha" });
        linhas::por(ui, lista, i, "btnRemoverRota", "visible", self.data.rotas.len() > 1);
    }

    pub fn btnRemoverRota_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let Some(i) = linhas::indice(ui, self.drRotas.id, sender.id) else { return };
        if self.data.rotas.len() > 1 && i < self.data.rotas.len() {
            self.data.rotas.remove(i);
        }
        self.pintar_rotas(ui);
    }

    pub fn edtRotaUrl_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        self.campo_da_rota(ui, sender.id, "url", value);
    }

    pub fn edtRotaUsuario_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        self.campo_da_rota(ui, sender.id, "user", value);
    }

    pub fn edtRotaSenha_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        self.campo_da_rota(ui, sender.id, "password", value);
    }

    pub fn edtRotaTransporte_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        self.campo_da_rota(ui, sender.id, "transport", value);
    }

    pub fn btnNovaRota_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.data.rotas.push(json!({ "transport": "tcp,udp", "password": "" }));
        self.pintar_rotas(ui);
    }
}
