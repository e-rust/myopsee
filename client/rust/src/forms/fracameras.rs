//! Os eventos do form fraCameras: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// As câmeras de um servidor. O toque abre o ao vivo; o histórico fica no botão. O menu
// de três pontos leva aos parâmetros, à detecção e ao cadastro de câmeras do servidor.

use serde_json::{Value, json};

use crate::generated::FraCameras;
use crate::generated::principal::{Ir, Volta, navegar};
use crate::{coluna, estado, linhas, nucleo, texto};

#[derive(Clone, Default)]
struct Cam {
    tipo: &'static str,
    nome: String,
    sub: String,
    viva: bool,
    sabe: bool,
}

#[derive(Default)]
pub struct Data {
    cams: Vec<Cam>,
    escopo: String,
}

impl FraCameras {
    /// Entra na lista de um servidor.
    pub fn abrir(&mut self, ui: &mut Ui, nome: &str) {
        self.lblTitulo.set_text(ui, nome);
        self.carregar(ui);
    }

    fn pintar(&mut self, ui: &mut Ui, linhas: Vec<Value>, mut cams: Vec<Cam>) {
        for (c, l) in cams.iter_mut().zip(&linhas) {
            c.sub = l["sub"].as_str().unwrap_or("").to_owned();
        }
        self.data.cams = cams;
        let _ = data_set(ui, self.cdsLista.id).load_json(&Value::Array(linhas));
    }

    pub fn carregar(&mut self, ui: &mut Ui) {
        let com_servidor = estado::com_servidor();
        // Sem servidor não há o que configurar daqui: o menu some.
        self.btnMenu.set_visible(ui, com_servidor);
        self.pnlMenu.set_visible(ui, false);
        self.data.escopo = estado::serv_atual();
        self.pintar(ui, vec![json!({ "tipo": "vazio", "sub": "carregando..." })], vec![Cam { tipo: "vazio", ..Default::default() }]);
        let escopo = self.data.escopo.clone();
        let uri = nucleo::api("/api/cameras", &escopo);
        nucleo::pedir::<FraCameras>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            if f.data.escopo != escopo {
                return;
            }
            match nucleo::json_ou_erro(&r) {
                Ok(j) => {
                    let lista = j["cameras"].as_array().cloned().unwrap_or_default();
                    if lista.is_empty() {
                        f.pintar(ui, vec![json!({ "tipo": "vazio", "sub": "nenhuma câmera" })], vec![Cam { tipo: "vazio", ..Default::default() }]);
                        return;
                    }
                    let mut linhas = Vec::new();
                    let mut cams = Vec::new();
                    for c in lista {
                        let nome = c["name"].as_str().unwrap_or("").to_owned();
                        let sabe = c["live"].is_boolean();
                        let viva = c["live"].as_bool().unwrap_or(false);
                        let sub = if sabe {
                            let n = c["files"].as_i64().unwrap_or(0);
                            let p = if n > 0 { format!("{n} arquivos  ·  {}  ·  ", texto::bytes(c["bytes"].as_f64().unwrap_or(0.0))) } else { String::new() };
                            format!("{p}{}", if viva { "ao vivo" } else { "sem sinal" })
                        } else {
                            estado::url_da_camera(&nome)
                        };
                        linhas.push(json!({ "tipo": "camera", "titulo": nome, "sub": sub, "viva": viva, "sabe": sabe }));
                        cams.push(Cam { tipo: "camera", nome, sub: String::new(), viva, sabe });
                    }
                    f.pintar(ui, linhas, cams);
                }
                Err((status, m)) => {
                    let dica = if (status == 401 || status == 403) && !escopo.is_empty() { "\nServidores → editar → confira o usuário e a senha." } else { "" };
                    f.pintar(ui, vec![json!({ "tipo": "erro", "sub": format!("{m}{dica}") })], vec![Cam { tipo: "erro", ..Default::default() }]);
                }
            }
        });
    }

    fn cam_de(&self, ui: &Ui, quem: ComponentId) -> Option<Cam> {
        linhas::indice(ui, self.drLista.id, quem).and_then(|i| self.data.cams.get(i).cloned())
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraCameras {
    pub fn fraCameras_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0), (self.drLista.id, 12.0)]);
        // O menu fica ancorado no botão que o abre.
        let w = crate::tamanho(ui, self.form.id).0;
        let lado = ((w - coluna::LARGURA) / 2.0).max(0.0);
        self.pnlMenu.set_left(ui, (w - lado - 240.0 - 12.0).max(4.0) as f64);
    }

    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.pnlMenu.set_visible(ui, false);
        navegar(ui, sender, Ir::SairDoServidor);
    }

    pub fn btnMenu_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let aberto = self.pnlMenu.visible(ui);
        self.pnlMenu.set_visible(ui, !aberto);
    }

    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        let Some(c) = self.data.cams.get(i).cloned() else { return };
        let com_servidor = !self.data.escopo.is_empty();
        let lista = sender;
        let mut por = |nome: &str, prop: &str, valor: PropValue| {
            if let Some(id) = linhas::peca(ui, lista, i, nome) {
                let _ = ui.set_prop(id, prop, valor);
            }
        };
        por("crdItem", "visible", (c.tipo == "camera").into());
        por("lblVazio", "visible", (c.tipo != "camera").into());
        por("lblVazio", "color", (if c.tipo == "erro" { "danger" } else { "text_muted" }).into());
        por("layPinEstado", "visible", c.sabe.into());
        por("pinEstado", "fill", (if c.viva { "ok" } else { "border" }).into());
        por("pinEstado", "stroke", (if c.viva { "#7EE2A82E" } else { "#8B919424" }).into());
        por("btnLado", "text", (if com_servidor { "histórico" } else { "editar" }).into());
        por("lblNome", "text", c.nome.clone().into());
        por("lblSub", "text", c.sub.clone().into());
        por("lblVazio", "text", c.sub.clone().into());
    }

    pub fn crdItem_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.pnlMenu.set_visible(ui, false);
        let Some(c) = self.cam_de(ui, sender) else { return };
        navegar(ui, sender, Ir::AbrirCamera { escopo: self.data.escopo.clone(), camera: c.nome, historico: false });
    }

    pub fn btnLado_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.pnlMenu.set_visible(ui, false);
        let Some(c) = self.cam_de(ui, sender) else { return };
        if self.data.escopo.is_empty() {
            navegar(ui, sender, Ir::EditarCamera(Some(c.nome)));
        } else {
            navegar(ui, sender, Ir::AbrirCamera { escopo: self.data.escopo.clone(), camera: c.nome, historico: true });
        }
    }

    pub fn btnParametros_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.pnlMenu.set_visible(ui, false);
        navegar(ui, sender, Ir::Parametros);
    }

    /// A sintonia da detecção: a página do servidor, com a câmera que estava na tela.
    pub fn btnDeteccao_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.pnlMenu.set_visible(ui, false);
        let cam = estado::com(|e| e.cam_atual.clone());
        let mut caminho = "/ui/motion".to_owned();
        if !cam.is_empty() {
            caminho.push_str(&format!("?camera={}", nucleo::enc(&cam)));
        }
        let caminho = nucleo::api(&caminho, &self.data.escopo);
        navegar(ui, sender, Ir::Web { titulo: "Detecção de movimento".into(), caminho, volta: Volta::Cameras });
    }

    /// O cadastro de câmeras do servidor, na página que ele mesmo serve.
    pub fn btnCamerasServidor_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.pnlMenu.set_visible(ui, false);
        let caminho = nucleo::api("/ui/cameras", &self.data.escopo);
        navegar(ui, sender, Ir::Web { titulo: "Câmeras do servidor".into(), caminho, volta: Volta::Cameras });
    }
}
