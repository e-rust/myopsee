//! Os eventos do form fraInicio: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

// A inicial: todas as câmeras que este aparelho alcança, de todas as origens, numa lista
// só — os servidores primeiro, o aparelho depois. Cada origem é buscada por conta própria
// e pinta quando chega: um servidor fora do ar segura a seção DELE, e não a tela.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::generated::principal::{Ir, navegar};
use crate::generated::FraInicio;
use crate::{coluna, estado, linhas, nucleo, texto};

/// Uma linha da lista: o cabeçalho de uma origem, uma câmera, ou um recado.
#[derive(Clone, Default)]
struct Linha {
    /// "secao", "camera", "vazio" ou "erro".
    tipo: &'static str,
    escopo: String,
    titulo: String,
    sub: String,
    conta: String,
    viva: bool,
    sabe: bool,
    servidor: bool,
}

impl Linha {
    fn recado(escopo: &str, tipo: &'static str, sub: &str) -> Linha {
        Linha { tipo, escopo: escopo.into(), sub: sub.into(), ..Default::default() }
    }

    fn altura(&self) -> f32 {
        match self.tipo {
            "secao" => 56.0,
            "camera" => 80.0,
            _ => 84.0,
        }
    }
}

#[derive(Default)]
pub struct Data {
    linhas: Vec<Linha>,
    /// A volta de cada pedido confere: uma resposta de antes de um "atualizar" não pinta.
    geracao: u64,
    /// A tela em grade (com as prévias) em vez da lista; guardado nas preferências.
    grade: bool,
    /// As câmeras da grade (as da lista, sem as seções e os recados).
    cams: Vec<Linha>,
    /// A última prévia de cada câmera (escopo, nome), em JPEG: o cartão que volta à vista
    /// ao rolar já aparece com ela.
    previas: HashMap<(String, String), Vec<u8>>,
    /// Prévias pedidas e ainda sem resposta: uma por câmera de cada vez.
    pedindo: HashSet<(String, String)>,
    /// Servidores sem a rota da prévia ao vivo (`/api/snapshot`, de antes dela): usam a
    /// miniatura do minuto anterior, pedida uma vez por minuto.
    sem_snapshot: HashSet<String>,
    minuto_pedido: HashMap<(String, String), i64>,
    /// Num servidor antigo, quanto antes de agora está a miniatura mais nova que existe.
    atraso: HashMap<(String, String), i64>,
    modo_lido: bool,
}

/// A prévia ao vivo de uma câmera; num servidor antigo, a miniatura de um minuto atrás,
/// recuando até a gravação já fechada (no máximo uma hora).
const PREVIA_ATRASO_MS: i64 = 60_000;
const PREVIA_ATRASO_MAX_MS: i64 = 3_600_000;
/// Cartão da grade: largura mínima de uma coluna e a altura da faixa do nome.
const GRADE_MIN_COLUNA: f32 = 280.0;
const GRADE_RODAPE: f32 = 44.0;

#[allow(non_snake_case)]
impl FraInicio {
    /// Monta a lista de novo: as seções primeiro, cada uma "carregando...".
    pub fn carregar(&mut self, ui: &mut Ui) {
        if !self.data.modo_lido {
            self.data.modo_lido = true;
            self.data.grade = estado::preferencia("inicio_grade").as_bool().unwrap_or(false);
            self.aplicar_modo(ui);
        }
        self.data.geracao += 1;
        let ger = self.data.geracao;
        let (servidores, com_cadastro) = estado::com(|e| (e.servidores.clone(), e.config.is_some()));
        let mut fontes: Vec<(String, String, bool)> = servidores
            .iter()
            .filter_map(|s| s["name"].as_str())
            .map(|n| (n.to_owned(), n.to_owned(), true))
            .collect();
        if com_cadastro {
            fontes.push((String::new(), "Neste aparelho".into(), false));
        }
        self.data.linhas.clear();
        if fontes.is_empty() {
            self.data.linhas.push(Linha::recado("", "vazio", "nada cadastrado ainda.\n\nO ícone de servidores, ali em cima, é por onde se aponta o app para um."));
        }
        for (escopo, titulo, servidor) in &fontes {
            self.data.linhas.push(Linha { tipo: "secao", escopo: escopo.clone(), titulo: titulo.clone(), servidor: *servidor, ..Default::default() });
            self.data.linhas.push(Linha::recado(escopo, "vazio", "carregando..."));
        }
        self.pintar(ui);
        for (escopo, _, servidor) in fontes {
            let rota = nucleo::api("/api/cameras", &escopo);
            nucleo::pedir::<FraInicio>(ui, self.form.id, "GET", rota, Vec::new(), move |f, ui, r| {
                if f.data.geracao == ger {
                    f.chegou(ui, &escopo, servidor, nucleo::json_ou_erro(&r));
                }
            });
        }
    }

    /// As câmeras de uma origem chegaram (ou o erro dela).
    fn chegou(&mut self, ui: &mut Ui, escopo: &str, servidor: bool, r: Result<Value, (u16, String)>) {
        let mut novas = Vec::new();
        let mut conta = String::new();
        match r {
            Ok(j) => {
                let cams = j["cameras"].as_array().cloned().unwrap_or_default();
                if !cams.is_empty() {
                    conta = cams.len().to_string();
                }
                if cams.is_empty() {
                    novas.push(Linha::recado(escopo, "vazio", "nenhuma câmera"));
                }
                for c in cams {
                    let nome = c["name"].as_str().unwrap_or("").to_owned();
                    // "sem sinal" só pode ser dito por quem OLHOU: o servidor sabe, o
                    // aparelho não. Sem a informação, não se inventa um estado.
                    let sabe = c["live"].is_boolean();
                    let viva = c["live"].as_bool().unwrap_or(false);
                    let sub = if sabe {
                        let arquivos = c["files"].as_i64().unwrap_or(0);
                        let prefixo = if arquivos > 0 { format!("{arquivos} arquivos  ·  {}  ·  ", texto::bytes(c["bytes"].as_f64().unwrap_or(0.0))) } else { String::new() };
                        format!("{prefixo}{}", if viva { "ao vivo" } else { "sem sinal" })
                    } else {
                        estado::url_da_camera(&nome)
                    };
                    novas.push(Linha { tipo: "camera", escopo: escopo.into(), titulo: nome, sub, viva, sabe, servidor, ..Default::default() });
                }
            }
            Err((_, m)) => novas.push(Linha::recado(escopo, "erro", &m)),
        }
        // A seção desta origem: o cabeçalho fica, o corpo troca.
        let Some(ini) = self.data.linhas.iter().position(|l| l.tipo == "secao" && l.escopo == escopo) else { return };
        self.data.linhas[ini].conta = conta;
        let fim = self.data.linhas[ini + 1..].iter().position(|l| l.tipo == "secao").map_or(self.data.linhas.len(), |p| ini + 1 + p);
        self.data.linhas.splice(ini + 1..fim, novas);
        self.pintar(ui);
    }

    /// As linhas no dataset da lista, com a altura de cada uma.
    fn pintar(&mut self, ui: &mut Ui) {
        let linhas: Vec<Value> = self
            .data
            .linhas
            .iter()
            .map(|l| json!({ "tipo": l.tipo, "escopo": l.escopo, "titulo": l.titulo, "sub": l.sub, "conta": l.conta, "viva": l.viva, "sabe": l.sabe, "servidor": l.servidor }))
            .collect();
        if let Err(e) = data_set(ui, self.cdsLista.id).load_json(&Value::Array(linhas)) {
            eprintln!("fraInicio: a lista não carregou: {e}");
        }
        let alturas: Vec<String> = self.data.linhas.iter().map(|l| l.altura().to_string()).collect();
        let _ = ui.set_prop(self.drLista.id, "sizes", PropValue::from(alturas.join(";")));
        // A grade: só as câmeras, de todas as origens, na mesma ordem.
        self.data.cams = self.data.linhas.iter().filter(|l| l.tipo == "camera").cloned().collect();
        let cams: Vec<Value> = self.data.cams.iter().map(|l| json!({ "escopo": l.escopo, "titulo": l.titulo })).collect();
        let _ = data_set(ui, self.cdsGrade.id).load_json(&Value::Array(cams));
    }

    /// Mostra a lista ou a grade (e liga as prévias só com a grade à vista).
    pub fn aplicar_modo(&mut self, ui: &mut Ui) {
        let g = self.data.grade;
        self.drLista.set_visible(ui, !g);
        self.drGrade.set_visible(ui, g);
        let _ = ui.set_prop(self.btnModo.id, "icon", PropValue::from(if g { "vms-lista" } else { "vms-grade" }));
        let _ = ui.set_prop(self.btnModo.id, "hint", PropValue::from(if g { "Ver em lista" } else { "Ver em grade" }));
        let _ = ui.set_prop(self.tmPrevias.id, "enabled", PropValue::from(g));
        self.ajustar_grade(ui);
        if g {
            self.pedir_previas(ui);
        }
    }

    /// Quantas colunas cabem (no celular em pé, duas) e a altura do cartão: a prévia em
    /// 16:9 mais a faixa do nome.
    fn ajustar_grade(&mut self, ui: &mut Ui) {
        // Pela coluna do form (a grade pode estar escondida, sem largura ainda): a mesma
        // conta do `coluna::ajustar`, menos as margens de 6 de cada lado.
        let tela = crate::tamanho(ui, self.form.id).0;
        if tela <= 0.0 {
            return;
        }
        let largura = tela.min(coluna::LARGURA) - 12.0;
        let colunas = ((largura / GRADE_MIN_COLUNA).floor() as i64).clamp(1, 6).max(if largura >= 320.0 { 2 } else { 1 });
        let celula = largura / colunas as f32;
        let altura = ((celula - 12.0) * 9.0 / 16.0 + GRADE_RODAPE + 12.0).round();
        let _ = ui.set_prop(self.drGrade.id, "columns", PropValue::Int(colunas));
        let _ = ui.set_prop(self.drGrade.id, "item_height", PropValue::Float(altura as f64));
    }

    /// A inicial está na tela? (O timer continua com ela escondida atrás de outra tela.)
    fn a_vista(&self, ui: &Ui) -> bool {
        let mut c = Some(self.drGrade.id);
        while let Some(id) = c {
            if ui.control(id).is_some_and(|cb| !cb.visible()) {
                return false;
            }
            c = ui.parent(id);
        }
        true
    }

    /// Pede a prévia das câmeras de servidor que estão à vista na grade.
    fn pedir_previas(&mut self, ui: &mut Ui) {
        if !self.data.grade || !self.a_vista(ui) {
            return;
        }
        let agora = texto::agora_ms();
        for i in VirtualList::visible(ui, self.drGrade.id) {
            let Some(l) = self.data.cams.get(i).cloned() else { continue };
            // A câmera do aparelho não tem servidor que gere a imagem.
            if !l.servidor {
                continue;
            }
            let chave = (l.escopo.clone(), l.titulo.clone());
            if self.data.pedindo.contains(&chave) {
                continue;
            }
            let uri = if self.data.sem_snapshot.contains(&l.escopo) {
                let atraso = self.data.atraso.get(&chave).copied().unwrap_or(PREVIA_ATRASO_MS);
                let min = (agora - atraso).div_euclid(60_000) * 60_000;
                if self.data.minuto_pedido.get(&chave) == Some(&min) {
                    continue;
                }
                self.data.minuto_pedido.insert(chave.clone(), min);
                format!("/api/thumb?camera={}&ms={min}", nucleo::enc(&l.titulo))
            } else {
                format!("/api/snapshot?camera={}", nucleo::enc(&l.titulo))
            };
            self.data.pedindo.insert(chave.clone());
            let ger = self.data.geracao;
            nucleo::pedir::<FraInicio>(ui, self.form.id, "GET", nucleo::api(&uri, &l.escopo), Vec::new(), move |f, ui, r| {
                f.data.pedindo.remove(&chave);
                if f.data.geracao != ger {
                    return;
                }
                let motivo = String::from_utf8_lossy(&r.body).into_owned();
                if r.status == 200 && !r.body.is_empty() {
                    f.data.previas.insert(chave.clone(), r.body);
                } else if r.status == 404 && motivo.contains("rota desconhecida") {
                    // Servidor de antes da prévia ao vivo: a miniatura do minuto passa a valer.
                    f.data.sem_snapshot.insert(chave.0.clone());
                    return;
                } else if r.status == 404 && f.data.sem_snapshot.contains(&chave.0) {
                    // A miniatura só existe para a gravação já fechada no disco (arquivos de
                    // alguns minutos): recua um minuto e tenta no próximo segundo, até achar.
                    let atraso = f.data.atraso.entry(chave.clone()).or_insert(PREVIA_ATRASO_MS);
                    *atraso = (*atraso + 60_000).min(PREVIA_ATRASO_MAX_MS);
                    return;
                } else if r.status == 404 {
                    // Fora do ar, ou sem imagem: o cartão diz que não há prévia.
                    f.data.previas.remove(&chave);
                } else {
                    return;
                }
                f.mostrar_previa(ui, &chave);
            });
        }
    }

    /// Põe a prévia guardada no cartão da câmera, se ele está à vista.
    fn mostrar_previa(&mut self, ui: &mut Ui, chave: &(String, String)) {
        let Some(i) = self.data.cams.iter().position(|l| l.escopo == chave.0 && l.titulo == chave.1) else { return };
        self.pintar_cartao(ui, i);
    }

    fn pintar_cartao(&mut self, ui: &mut Ui, i: usize) {
        let Some(l) = self.data.cams.get(i) else { return };
        let lista = self.drGrade.id;
        let peca = |ui: &Ui, id: ComponentId| VirtualList::part(ui, lista, i, id);
        let previa = self.data.previas.get(&(l.escopo.clone(), l.titulo.clone())).cloned();
        if let Some(img) = peca(ui, self.imgGrade.id) {
            if let Some(iv) = ui.get_mut::<ImageView>(img) {
                iv.set_picture(previa.clone().map(Image::encoded));
            }
            let _ = ui.set_prop(img, "visible", PropValue::from(previa.is_some()));
        }
        if let Some(sem) = peca(ui, self.lblSemPrevia.id) {
            let _ = ui.set_prop(sem, "visible", PropValue::from(previa.is_none()));
            let _ = ui.set_prop(sem, "text", PropValue::from(if l.servidor { "sem prévia" } else { "neste aparelho" }));
        }
        if let Some(nome) = peca(ui, self.lblNomeG.id) {
            let _ = ui.set_prop(nome, "text", PropValue::from(l.titulo.clone()));
        }
        if let Some(pin) = peca(ui, self.layPinG.id) {
            let _ = ui.set_prop(pin, "visible", PropValue::from(l.sabe));
        }
        if let Some(pin) = peca(ui, self.pinG.id) {
            let _ = ui.set_prop(pin, "fill", PropValue::from(if l.viva { "ok" } else { "border" }));
            let _ = ui.set_prop(pin, "stroke", PropValue::from(if l.viva { "#7EE2A82E" } else { "#8B919424" }));
        }
    }

    fn linha_de(&self, ui: &Ui, quem: ComponentId) -> Option<Linha> {
        linhas::indice(ui, self.drLista.id, quem).and_then(|i| self.data.linhas.get(i).cloned())
    }

    /// O cabeçalho de um servidor é a porta dele; o do aparelho cadastra câmera.
    fn secao(&mut self, ui: &mut Ui, sender: ComponentId) {
        let Some(l) = self.linha_de(ui, sender) else { return };
        if l.servidor {
            navegar(ui, sender, Ir::EntrarNoServidor(l.escopo));
        } else {
            navegar(ui, sender, Ir::EditarCamera(None));
        }
    }

    /// Alterna entre a lista (o padrão) e a grade com as prévias; a escolha fica guardada.
    pub fn btnModo_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.data.grade = !self.data.grade;
        estado::guardar_preferencia("inicio_grade", Value::Bool(self.data.grade));
        self.aplicar_modo(ui);
    }

    pub fn drGrade_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = sender;
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        self.pintar_cartao(ui, *i as usize);
    }

    /// O toque no cartão abre o ao vivo, como na lista.
    pub fn crdGrade_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(i) = VirtualList::index_of(ui, self.drGrade.id, sender) else { return };
        let Some(l) = self.data.cams.get(i).cloned() else { return };
        navegar(ui, sender, Ir::AbrirCamera { escopo: l.escopo, camera: l.titulo, historico: false });
    }

    /// Uma vez por segundo, a prévia de cada câmera à vista.
    pub fn tmPrevias_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.pedir_previas(ui);
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraInicio {
    pub fn fraInicio_resize(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        coluna::ajustar(ui, self.form.id, &[(self.pnlTopo.id, 0.0), (self.drLista.id, 12.0), (self.drGrade.id, 6.0)]);
        self.ajustar_grade(ui);
    }

    pub fn btnServidores_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        navegar(ui, sender, Ir::Servidores);
    }

    pub fn btnAtualizar_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        estado::recarregar();
        self.carregar(ui);
    }

    /// Cada linha mostra só o que ela é: a seção, o cartão ou o recado.
    pub fn drLista_bind(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(i)) = args else { return };
        let i = *i as usize;
        let Some(l) = self.data.linhas.get(i).cloned() else { return };
        let lista = sender;
        let mut por = |nome: &str, prop: &str, valor: PropValue| {
            if let Some(id) = linhas::peca(ui, lista, i, nome) {
                let _ = ui.set_prop(id, prop, valor);
            }
        };
        por("pnlSecao", "visible", (l.tipo == "secao").into());
        por("crdItem", "visible", (l.tipo == "camera").into());
        por("lblVazio", "visible", (l.tipo == "vazio" || l.tipo == "erro").into());
        por("lblVazio", "color", (if l.tipo == "erro" { "danger" } else { "text_muted" }).into());
        por("icoSecao", "icon", (if l.servidor { "vms-serv" } else { "vms-aparelho" }).into());
        por("btnSecao", "icon", (if l.servidor { "vms-dir" } else { "vms-mais" }).into());
        por("btnSecao", "hint", (if l.servidor { format!("Abrir {}", l.titulo) } else { "Cadastrar câmera".into() }).into());
        por("layPinEstado", "visible", l.sabe.into());
        por("pinEstado", "fill", (if l.viva { "ok" } else { "border" }).into());
        por("pinEstado", "stroke", (if l.viva { "#7EE2A82E" } else { "#8B919424" }).into());
        // Câmera de servidor tem histórico; a do aparelho, o editar.
        por("btnLado", "text", (if l.servidor { "histórico" } else { "editar" }).into());
        por("lblSecao", "text", l.titulo.clone().into());
        por("lblConta", "text", l.conta.clone().into());
        por("lblNome", "text", l.titulo.clone().into());
        por("lblSub", "text", l.sub.clone().into());
        por("lblVazio", "text", l.sub.clone().into());
    }

    pub fn pnlSecao_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.secao(ui, sender);
    }

    pub fn btnSecao_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        self.secao(ui, sender);
    }

    /// O toque abre o AO VIVO; o histórico fica no botão.
    pub fn crdItem_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(l) = self.linha_de(ui, sender) else { return };
        navegar(ui, sender, Ir::AbrirCamera { escopo: l.escopo, camera: l.titulo, historico: false });
    }

    pub fn btnLado_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let Some(l) = self.linha_de(ui, sender) else { return };
        if l.servidor {
            navegar(ui, sender, Ir::AbrirCamera { escopo: l.escopo, camera: l.titulo, historico: true });
        } else {
            navegar(ui, sender, Ir::EditarCamera(Some(l.titulo)));
        }
    }
}
