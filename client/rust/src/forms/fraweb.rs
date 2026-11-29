//! Os eventos do form fraWeb: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// As páginas que o vmsserver serve (eventos, sintonia da detecção, cadastro de câmeras do
// servidor), as mesmas da interface web, num WebView. O que elas pedem a `/api/...` vai
// para o roteador do app (`paginas`), que encaminha ao servidor do escopo.

use crate::generated::FraWeb;
use crate::generated::principal::{Ir, navegar};
use crate::paginas;

#[derive(Default)]
pub struct Data {
    caminho: String,
}

impl FraWeb {
    /// Abre a página. Recarrega sempre (menos os eventos do mesmo trecho): voltando a ela
    /// o que interessa é o que está gravado agora, e não o estado deixado para trás.
    pub fn abrir(&mut self, ui: &mut Ui, titulo: &str, caminho: &str) {
        self.lblTitulo.set_text(ui, titulo);
        let eventos = caminho.starts_with("/ui/events");
        if eventos && self.data.caminho == caminho {
            return;
        }
        self.data.caminho = caminho.to_owned();
        match paginas::url(caminho) {
            Some(u) => {
                self.wvPagina.set_url(ui, "about:blank");
                self.wvPagina.set_url(ui, u);
            }
            None => self.wvPagina.set_html(ui, "<body style='background:#121212;color:#ffb4ab;font:14px Segoe UI;padding:24px'>não consegui abrir o servidor local das páginas</body>"),
        }
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraWeb {
    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::VoltarDaWeb);
    }

    /// O clique num evento volta por aqui. Não se confia no conteúdo: só `ms`, e só número.
    pub fn wvPagina_message(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let Some(texto) = args.text() else { return };
        let Ok(j) = serde_json::from_str::<serde_json::Value>(texto) else { return };
        if j["vms"].as_str() != Some("seek") {
            return;
        }
        let ms = j["ms"].as_i64().or_else(|| j["ms"].as_str().and_then(|s| s.parse().ok())).unwrap_or(0);
        if ms > 0 {
            navegar(ui, sender, Ir::Instante(ms));
        }
    }
}
