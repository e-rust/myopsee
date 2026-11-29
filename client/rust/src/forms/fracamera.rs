//! Os eventos do form fraCamera: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// O cadastro de uma câmera DESTE aparelho (`/api/app/cameras`): a lista inteira vai de
// uma vez, e a senha não volta para a tela (vazio = mantém a guardada).

use serde_json::{Value, json};

use crate::generated::FraCamera;
use crate::generated::principal::{Ir, navegar};
use crate::{coluna, estado, nucleo};

#[derive(Default)]
pub struct Data {
    editando: Option<usize>,
}

impl FraCamera {
    /// Abre a câmera `nome` (`None`: nova).
    pub fn editar(&mut self, ui: &mut Ui, nome: Option<&str>) {
        let config = estado::com(|e| e.config.clone()).unwrap_or_default();
        self.data.editando = nome.and_then(|n| config.iter().position(|c| c["name"].as_str() == Some(n)));
        let c = self.data.editando.map(|i| config[i].clone());
        let s = |k: &str| c.as_ref().and_then(|c| c[k].as_str()).unwrap_or("").to_owned();
        self.lblTitulo.set_text(ui, if c.is_some() { s("name") } else { "Nova câmera".into() });
        self.edtNome.set_text(ui, s("name"));
        self.edtUrl.set_text(ui, s("url"));
        self.edtUsuario.set_text(ui, s("user"));
        self.edtSenha.set_text(ui, "");
        let tem_senha = c.as_ref().is_some_and(|c| c["temSenha"].as_bool() == Some(true));
        self.lblSenhaAjuda.set_text(ui, if tem_senha { "guardada — escreva para trocar" } else { "deixe vazio se a câmera não pede" });
        self.edtPtz.set_text(ui, s("ptz"));
        self.swAtiva.set_checked(ui, c.as_ref().is_none_or(|c| c["enabled"].as_bool() != Some(false)));
        self.recado(ui, "", "danger");
        self.btnExcluir.set_visible(ui, c.is_some());
        self.sbForm.set_scroll_position(ui, 0.0);
    }

    fn recado(&mut self, ui: &mut Ui, texto: &str, cor: &str) {
        self.lblErro.set_text(ui, texto);
        self.lblErro.set_color(ui, crate::cor(cor));
    }

    fn gravar(&mut self, ui: &mut Ui, sender: ComponentId, lista: Vec<Value>) {
        // Array na raiz, como o cadastro exige.
        let r = nucleo::chamar("POST", "/api/app/cameras", Value::Array(lista).to_string().into_bytes());
        if (200..300).contains(&r.status) {
            estado::recarregar();
            navegar(ui, sender, Ir::VoltarParaLista);
        } else {
            let e = r.json_value()["error"].as_str().map_or_else(|| format!("erro {}", r.status), str::to_owned);
            self.recado(ui, &e, "danger");
        }
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraCamera {
    pub fn fraCamera_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let largura = crate::tamanho(ui, self.form.id).0;
        let lado = ((largura - coluna::LARGURA) / 2.0).max(0.0) + 12.0;
        if let Some(c) = ui.control_mut(self.sbForm.id) {
            let p = c.padding();
            c.set_padding(Bounds::new(lado, p.top, lado, p.bottom));
        }
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0)]);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::VoltarParaLista);
    }

    /// Descobre em que porta a câmera atende ONVIF. Vai por POST: leva a senha, e senha
    /// não entra em URL. Leva o nome também, para valer a senha do cadastro.
    pub fn btnProcurar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let url = self.edtUrl.text(ui).trim().to_owned();
        if url.is_empty() {
            self.recado(ui, "escreva a URL da câmera primeiro", "danger");
            return;
        }
        self.recado(ui, "procurando nas portas comuns...", "warning");
        let corpo = json!({ "url": url, "user": self.edtUsuario.text(ui), "password": self.edtSenha.text(ui), "camera": self.edtNome.text(ui).trim() }).to_string().into_bytes();
        nucleo::pedir::<FraCamera>(ui, self.form.id, "POST", "/api/ptz/procurar".into(), corpo, |f, ui, r| {
            let j = r.json_value();
            if !(200..300).contains(&r.status) {
                let e = j["error"].as_str().map_or_else(|| format!("erro {}", r.status), str::to_owned);
                f.recado(ui, &e, "danger");
                return;
            }
            if let Some(m) = j["melhor"].as_str().filter(|m| !m.is_empty()) {
                f.edtPtz.set_text(ui, m);
                f.recado(ui, &format!("achei em {m}. Salve para valer."), "ok");
                return;
            }
            // Respondeu ONVIF mas sem PTZ é câmera fixa, e não vale procurar de novo.
            let portas: Vec<String> = j["achados"].as_array().cloned().unwrap_or_default().iter().map(|a| a["porta"].to_string()).collect();
            let m = if portas.is_empty() {
                "não achei ONVIF nas portas comuns. Se a câmera for dvrip, a PTZ dela vai pela conexão de vídeo e este campo fica vazio.".to_owned()
            } else {
                format!("responde ONVIF na porta {}, mas essa câmera não tem PTZ", portas.join(", "))
            };
            f.recado(ui, &m, "warning");
        });
    }

    pub fn btnSalvar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(config) = estado::com(|e| e.config.clone()) else { return };
        let nome = self.edtNome.text(ui).trim().to_owned();
        let url = self.edtUrl.text(ui).trim().to_owned();
        if nome.is_empty() || url.is_empty() {
            self.recado(ui, "nome e URL são obrigatórios", "danger");
            return;
        }
        // Parte da câmera que já existe: o arquivo guarda mais do que os cinco campos
        // (caminhos alternativos, atrasos, tentativas), e montar do zero apagaria isso.
        let mut c = self.data.editando.map(|i| config[i].clone()).unwrap_or_else(|| json!({}));
        c["name"] = nome.into();
        c["url"] = url.into();
        c["user"] = self.edtUsuario.text(ui).into();
        let senha = self.edtSenha.text(ui);
        c["password"] = senha.clone().into();
        if !senha.is_empty() {
            c["temSenha"] = true.into();
            // O principal é o primeiro caminho: é dele que se lê a senha.
            if let Some(e0) = c["endpoints"].as_array_mut().and_then(|e| e.first_mut()) {
                e0["password"] = senha.into();
            }
        }
        c["enabled"] = self.swAtiva.checked(ui).into();
        let ptz = self.edtPtz.text(ui).trim().to_owned();
        if let Some(o) = c.as_object_mut() {
            if ptz.is_empty() {
                // Vazio sai do objeto: é assim que se diz "esta câmera não tem ONVIF".
                o.remove("ptz");
            } else {
                o.insert("ptz".into(), ptz.into());
            }
        }
        let mut lista = config;
        match self.data.editando {
            Some(i) => lista[i] = c,
            None => lista.push(c),
        }
        self.recado(ui, "salvando...", "text");
        self.gravar(ui, sender, lista);
    }

    pub fn btnExcluir_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let (Some(mut lista), Some(i)) = (estado::com(|e| e.config.clone()), self.data.editando) else { return };
        lista.remove(i);
        self.recado(ui, "excluindo...", "text");
        self.gravar(ui, sender, lista);
    }
}
