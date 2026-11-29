//! Os eventos do form fraServidor: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// O cadastro de um servidor: nome, as rotas até ele (a da rede de casa, a da tailnet) e a
// credencial, que é do servidor e não da rota.

use serde_json::{Value, json};

use crate::generated::FraServidor;
use crate::generated::principal::{Ir, navegar};
use crate::{coluna, estado, linhas, nucleo};

/// Uma rota em edição: endereço, se é a da tailnet, e o que a sonda disse dela.
#[derive(Clone, Default)]
struct Rota {
    url: String,
    tailscale: bool,
    estado: String,
    ok: Option<bool>,
}

#[derive(Default)]
pub struct Data {
    editando: Option<usize>,
    rotas: Vec<Rota>,
    /// A senha guardada: o campo nasce vazio e vazio quer dizer "mantém a que já está".
    senha_original: String,
}

/// As rotas de um cadastro. O antigo tinha um `url` só: ler os dois formatos deixa uma
/// versão nova subir sem recadastrar nada.
pub fn rotas_de(sv: Option<&Value>) -> Vec<(String, bool)> {
    let Some(sv) = sv else { return vec![(String::new(), false)] };
    if let Some(rs) = sv["routes"].as_array().filter(|r| !r.is_empty()) {
        return rs.iter().map(|r| (r["url"].as_str().unwrap_or("").to_owned(), r["tailscale"].as_bool().unwrap_or(false))).collect();
    }
    vec![(sv["url"].as_str().unwrap_or("").to_owned(), sv["tailscale"].as_bool().unwrap_or(false))]
}

/// Endereço sem esquema ganha um, e a barra do fim sai. Um nome .ts.net (ou rota da
/// tailnet) é servido pelo `tailscale serve`, que termina TLS: ali é https.
fn normalizar_url(u: &str, tailscale: bool) -> String {
    let mut u = u.trim().to_owned();
    if u.is_empty() {
        return u;
    }
    let baixo = u.to_ascii_lowercase();
    if !baixo.starts_with("http:") && !baixo.starts_with("https:") {
        let ts = tailscale || baixo.split(['/', ':']).next().is_some_and(|h| h.ends_with(".ts.net"));
        u = format!("{}{u}", if ts { "https://" } else { "http://" });
    }
    u.trim_end_matches('/').to_owned()
}

impl FraServidor {
    /// Abre o cadastro do servidor `i` (`None`: novo).
    pub fn editar(&mut self, ui: &mut Ui, i: Option<usize>) {
        let sv = estado::com(|e| i.and_then(|i| e.servidores.get(i).cloned()));
        self.data.editando = sv.as_ref().and(i);
        self.lblTitulo.set_text(ui, sv.as_ref().and_then(|s| s["name"].as_str()).unwrap_or("Novo servidor"));
        self.edtNome.set_text(ui, sv.as_ref().and_then(|s| s["name"].as_str()).unwrap_or(""));
        self.edtUsuario.set_text(ui, sv.as_ref().and_then(|s| s["user"].as_str()).unwrap_or(""));
        self.data.senha_original = sv.as_ref().and_then(|s| s["password"].as_str()).unwrap_or("").to_owned();
        self.edtSenha.set_text(ui, "");
        self.dica_da_senha(ui);
        self.data.rotas = rotas_de(sv.as_ref()).into_iter().map(|(url, tailscale)| Rota { url, tailscale, ..Default::default() }).collect();
        self.pintar_rotas(ui);
        self.recado(ui, "", false);
        self.btnExcluir.set_visible(ui, sv.is_some());
        self.sbForm.set_scroll_position(ui, 0.0);
    }

    fn dica_da_senha(&mut self, ui: &mut Ui) {
        self.lblSenhaAjuda.set_text(ui, if self.data.senha_original.is_empty() { "deixe vazio se o servidor não pede" } else { "guardada — digite para trocar" });
    }

    fn recado(&mut self, ui: &mut Ui, texto: &str, erro: bool) {
        self.lblErro.set_text(ui, texto);
        self.lblErro.set_color(ui, crate::cor(if erro { "danger" } else { "text" }));
    }

    fn pintar_rotas(&mut self, ui: &mut Ui) {
        let linhas: Vec<Value> = self.data.rotas.iter().map(|r| json!({ "url": r.url, "tailscale": r.tailscale, "estado": r.estado })).collect();
        let n = linhas.len().max(1);
        let _ = data_set(ui, self.cdsRotas.id).load_json(&Value::Array(linhas));
        self.drRotas.set_height(ui, (n * 124) as f64);
    }

    /// O que está nos campos, ou `None` com o erro na tela.
    fn montar(&mut self, ui: &mut Ui) -> Option<Value> {
        let nome = self.edtNome.text(ui).trim().to_owned();
        let rotas: Vec<Value> = self
            .data
            .rotas
            .iter()
            .map(|r| (normalizar_url(&r.url, r.tailscale), r.tailscale))
            .filter(|(u, _)| !u.is_empty())
            .map(|(u, t)| json!({ "url": u, "tailscale": t }))
            .collect();
        if nome.is_empty() || rotas.is_empty() {
            self.recado(ui, "informe o nome e ao menos uma rota", true);
            return None;
        }
        // `url` vai junto com o primeiro endereço: um app de versão anterior lê esse campo.
        let mut sv = json!({ "name": nome, "routes": rotas, "url": rotas[0]["url"] });
        let usuario = self.edtUsuario.text(ui).trim().to_owned();
        if !usuario.is_empty() {
            sv["user"] = usuario.into();
        }
        // Campo em branco mantém a senha guardada; só o que for digitado substitui.
        let digitada = self.edtSenha.text(ui);
        let senha = if digitada.is_empty() { self.data.senha_original.clone() } else { digitada };
        if !senha.is_empty() {
            sv["password"] = senha.into();
        }
        Some(sv)
    }

    fn gravar(lista: &[Value]) -> Result<(), String> {
        let r = nucleo::chamar("POST", "/api/app/servers", json!({ "servers": lista }).to_string().into_bytes());
        if (200..300).contains(&r.status) {
            Ok(())
        } else {
            Err(r.json_value()["error"].as_str().map_or_else(|| format!("erro {}", r.status), str::to_owned))
        }
    }

    /// Grava o cadastro. Sem navegar fica na tela: é o que o "Salvar e testar" precisa.
    fn salvar(&mut self, ui: &mut Ui) -> bool {
        let Some(sv) = self.montar(ui) else { return false };
        let mut lista = estado::com(|e| e.servidores.clone());
        match self.data.editando {
            Some(i) if i < lista.len() => lista[i] = sv.clone(),
            _ => lista.push(sv.clone()),
        }
        self.recado(ui, "salvando...", false);
        if let Err(e) = Self::gravar(&lista) {
            self.recado(ui, &e, true);
            return false;
        }
        // Novo cadastro deixa de ser novo: um segundo Salvar não empilha outra cópia.
        if self.data.editando.is_none() {
            self.data.editando = Some(lista.len() - 1);
        }
        self.data.senha_original = sv["password"].as_str().unwrap_or("").to_owned();
        self.edtSenha.set_text(ui, "");
        self.dica_da_senha(ui);
        estado::recarregar();
        self.recado(ui, "", false);
        true
    }

    /// Testa ROTA A ROTA (quem sonda é o app), e depois uma chamada de verdade: alcançar
    /// não é entrar, e com senha errada a rota responde e a sessão não abre.
    fn sondar(&mut self, ui: &mut Ui) {
        let nome = self.edtNome.text(ui).trim().to_owned();
        if nome.is_empty() {
            self.recado(ui, "informe o nome", true);
            return;
        }
        self.recado(ui, "sondando...", false);
        let uri = format!("/api/app/route?server={}", nucleo::enc(&nome));
        let n2 = nome.clone();
        nucleo::pedir::<FraServidor>(ui, self.form.id, "GET", uri, Vec::new(), move |f, ui, r| {
            let j = r.json_value();
            if let Some(e) = j["error"].as_str() {
                f.recado(ui, &format!("falhou: {e}"), true);
                return;
            }
            for (i, rt) in j["routes"].as_array().cloned().unwrap_or_default().iter().enumerate() {
                if let Some(x) = f.data.rotas.get_mut(i) {
                    let ok = rt["ok"].as_bool().unwrap_or(false);
                    x.ok = Some(ok);
                    x.estado = if ok { format!("responde  ·  {} ms", rt["ms"].as_i64().unwrap_or(0)) } else { "não responde daqui".into() };
                }
            }
            f.pintar_rotas(ui);
            let Some(escolhida) = j["chosen"].as_str().map(str::to_owned) else {
                f.recado(ui, "nenhuma rota respondeu", true);
                return;
            };
            let uri = format!("/api/cameras?server={}", nucleo::enc(&n2));
            nucleo::pedir::<FraServidor>(ui, f.form.id, "GET", uri, Vec::new(), move |f, ui, r| match nucleo::json_ou_erro(&r) {
                Ok(c) => {
                    let n = c["cameras"].as_array().map_or(0, Vec::len);
                    f.recado(ui, &format!("{escolhida}  ·  {n} câmera(s)"), false);
                }
                Err((_, e)) => f.recado(ui, &format!("falhou: {e}"), true),
            });
        });
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraServidor {
    pub fn fraServidor_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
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
        navegar(ui, sender, Ir::Servidores);
    }

    /// A marca da tailnet e o resultado da sonda, que os `bindings` não põem.
    pub fn drRotas_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        let Some(r) = self.data.rotas.get(i).cloned() else { return };
        linhas::por(ui, sender, i, "edtUrl", "text", r.url.clone());
        linhas::por(ui, sender, i, "lblEstado", "text", r.estado.clone());
        if let Some(sw) = linhas::peca(ui, sender, i, "swTailscale") {
            let _ = ui.set_prop(sw, "checked", r.tailscale);
        }
        if let Some(e) = linhas::peca(ui, sender, i, "edtUrl") {
            let _ = ui.set_prop(e, "placeholder", if r.tailscale { "https://servidor.tailnet.ts.net" } else { "http://192.168.100.4:8554" });
        }
        if let Some(l) = linhas::peca(ui, sender, i, "lblEstado") {
            let _ = ui.set_prop(l, "color", match r.ok {
                Some(true) => "ok",
                Some(false) => "danger",
                None => "text_muted",
            });
        }
    }

    pub fn edtUrl_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let Some(i) = linhas::indice(ui, self.drRotas.id, sender) else { return };
        if let (Some(r), Some(t)) = (self.data.rotas.get_mut(i), args.text()) {
            r.url = t.to_owned();
        }
    }

    /// Só uma rota pode ser a da tailnet: são caminhos para o mesmo lugar.
    pub fn swTailscale_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let Some(i) = linhas::indice(ui, self.drRotas.id, sender) else { return };
        let ligado = matches!(args, EventArgs::Value(PropValue::Bool(true)));
        if self.data.rotas.get(i).is_some_and(|r| r.tailscale == ligado) {
            return;
        }
        for r in &mut self.data.rotas {
            r.tailscale = false;
        }
        if let Some(r) = self.data.rotas.get_mut(i) {
            r.tailscale = ligado;
        }
        self.pintar_rotas(ui);
    }

    pub fn btnRemover_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = linhas::indice(ui, self.drRotas.id, sender) else { return };
        if i < self.data.rotas.len() {
            self.data.rotas.remove(i);
        }
        if self.data.rotas.is_empty() {
            self.data.rotas.push(Rota::default());
        }
        self.pintar_rotas(ui);
    }

    pub fn btnNovaRota_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.data.rotas.push(Rota::default());
        self.pintar_rotas(ui);
    }

    pub fn btnSalvar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        if self.salvar(ui) {
            navegar(ui, sender, Ir::Servidores);
        }
    }

    /// Grava ANTES de sondar: a sonda pergunta ao cadastro, e testar sem gravar testava o
    /// que estava salvo antes.
    pub fn btnTestar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        if self.salvar(ui) {
            self.sondar(ui);
        }
    }

    pub fn btnExcluir_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = self.data.editando else { return };
        let mut lista = estado::com(|e| e.servidores.clone());
        if i < lista.len() {
            lista.remove(i);
        }
        match Self::gravar(&lista) {
            Ok(()) => {
                estado::recarregar();
                navegar(ui, sender, Ir::Servidores);
            }
            Err(e) => self.recado(ui, &e, true),
        }
    }
}
