//! Os eventos do form fraServidores: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// Os servidores cadastrados neste aparelho. Tocar entra no servidor; "editar" abre o
// cadastro dele.

use serde_json::{Value, json};

use crate::generated::FraServidores;
use crate::generated::fraservidor::rotas_de;
use crate::generated::principal::{Ir, navegar};
use crate::{estado, por_na_linha};

#[derive(Default)]
pub struct Data {
    nomes: Vec<String>,
    subs: Vec<String>,
}

impl FraServidores {
    /// A lista, do cadastro em memória.
    pub fn pintar(&mut self, ui: &mut Ui) {
        let servidores = estado::com(|e| e.servidores.clone());
        self.data.nomes = servidores.iter().map(|s| s["name"].as_str().unwrap_or("").to_owned()).collect();
        let linhas: Vec<Value> = servidores
            .iter()
            .map(|sv| {
                let rts = rotas_de(Some(sv));
                // Uma rota: o endereço, que é o que identifica. Mais de uma: quantas há.
                let sub = if rts.len() == 1 {
                    rts[0].0.clone()
                } else {
                    format!("{} rotas{}", rts.len(), if rts.iter().any(|r| r.1) { "  ·  tailscale" } else { "" })
                };
                json!({ "nome": sv["name"], "sub": sub })
            })
            .collect();
        self.data.subs = linhas.iter().map(|l| l["sub"].as_str().unwrap_or("").to_owned()).collect();
        self.lblVazio.set_visible(ui, linhas.is_empty());
        let _ = data_set(ui, self.cdsLista.id).load_json(&Value::Array(linhas));
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraServidores {
    pub fn btnVoltar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::Inicio);
    }

    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        por_na_linha(ui, sender, i, self.lblNome.id, "text", self.data.nomes.get(i).cloned().unwrap_or_default());
        por_na_linha(ui, sender, i, self.lblSub.id, "text", self.data.subs.get(i).cloned().unwrap_or_default());
    }

    /// Entrar num servidor é trocar o escopo e ir para as câmeras dele.
    pub fn crdItem_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = VirtualList::index_of(ui, self.drLista.id, sender) else { return };
        let Some(nome) = self.data.nomes.get(i).cloned() else { return };
        navegar(ui, sender, Ir::EntrarNoServidor(nome));
    }

    pub fn btnLado_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = VirtualList::index_of(ui, self.drLista.id, sender) else { return };
        navegar(ui, sender, Ir::EditarServidor(Some(i)));
    }

    pub fn btnNovo_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::EditarServidor(None));
    }
}
