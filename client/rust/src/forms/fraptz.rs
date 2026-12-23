//! Os eventos do form fraPtz: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;
use aylis::prelude::handles::ColorRef;

// A PTZ e a fala, num canto do vídeo.
//
// Botão que se segura: apertar manda andar, soltar manda parar. A câmera anda até
// mandarem parar, então a parada vem no soltar, no sair do botão e num teto de tempo.
// A tela não sabe se a câmera fala ONVIF ou DVRIP: a rota é a mesma.

use std::time::{Duration, Instant};

use serde_json::Value;

use crate::fala::Microfone;
use crate::generated::{FraPlayer, FraPtz};
use crate::{estado, nucleo};

/// As esperas entre uma pergunta e outra "esta câmera se move?": a sessão ainda está
/// conectando quando a tela abre. Passado pouco mais de um minuto, não é demora.
const ESPERAS_PTZ_MS: [u64; 7] = [0, 1000, 2000, 4000, 8000, 16000, 30000];
const TETO_PTZ_MS: f64 = 8000.0;
/// O teto de quem anda em passo (ONVIF que anda um tiquinho por comando).
const TETO_PTZ_PASSO_MS: f64 = 20000.0;
const PTZ_REPETE_MS: u64 = 50;
/// Os presets do DVRIP são números: quatro, que é o que cabe na largura do teclado.
const PRESETS_DVRIP: usize = 4;
/// Toque curto liga e fica; segurar fala enquanto segura.
const FALA_SEGURAR_MS: u128 = 400;
/// Fechado, o frame só tem os dois botões; aberto, o teclado inteiro.
const ALTURA_FECHADO: f32 = 48.0;
const ALTURA_ABERTO: f32 = 300.0;

#[derive(Default)]
pub struct Data {
    camera: String,
    escopo: String,
    tentativa: usize,
    via: String,
    presets: Vec<(String, String)>,
    /// Qual montagem da tira é a atual: resposta atrasada de outra desiste.
    montagem: u64,
    andando: bool,
    esticou: bool,
    params: String,
    vel: i64,
    // A fala.
    microfone: Option<Microfone>,
    falando: bool,
    enviando: bool,
    fim: bool,
    aperto: Option<Instant>,
    ligou_no_aperto: bool,
}

impl FraPtz {
    fn uri(&self, params: &str) -> String {
        nucleo::api(&format!("/api/ptz?camera={}{params}", nucleo::enc(&self.data.camera)), &self.data.escopo)
    }

    /// Um pedido à PTZ numa thread, depois de `atraso_ms`; a resposta volta aqui.
    fn pedir(&self, ui: &Ui, params: &str, atraso_ms: u64, f: impl FnOnce(&mut FraPtz, &mut Ui, Value) + Send + 'static) {
        let uri = self.uri(params);
        let poster = ui.poster();
        let raiz = self.form.id;
        let _ = std::thread::Builder::new().name("ptz".into()).spawn(move || {
            if atraso_ms > 0 {
                std::thread::sleep(Duration::from_millis(atraso_ms));
            }
            let j = nucleo::chamar("GET", &uri, Vec::new()).json_value();
            poster.post(move |ui| {
                ui.with_form::<FraPtz>(raiz, move |p, ui| f(p, ui, j));
            });
        });
    }

    fn player(&self, ui: &mut Ui, f: impl FnOnce(&mut FraPlayer, &mut Ui) + 'static) {
        ui.with_form::<FraPlayer>(self.form.id, f);
    }

    fn tamanho(&self, ui: &mut Ui, aberto: bool) {
        self.player(ui, move |p, ui| p.ajustar_ptz(ui, if aberto { ALTURA_ABERTO } else { ALTURA_FECHADO }));
    }

    // ----------------------------------------------------- entrar e sair

    /// Ao vivo de uma câmera: pergunta, várias vezes, se ela se move; só então mostra os
    /// controles. Prometer botão que não faz nada é pior do que não ter botão.
    pub fn entrar(&mut self, ui: &mut Ui, camera: &str, escopo: &str) {
        self.parar_tudo(ui);
        self.data.camera = camera.to_owned();
        self.data.escopo = escopo.to_owned();
        self.data.tentativa = 0;
        self.data.montagem += 1;
        if self.data.vel == 0 {
            self.data.vel = estado::preferencia(ui, "ptzVel").as_i64().filter(|v| [350, 700, 1000].contains(v)).unwrap_or(1000);
        }
        self.pintar_velocidade(ui);
        self.form.set_visible(ui, false);
        self.btnFalar.set_visible(ui, false);
        self.alternar(ui, Some(false));
        self.layPresets.set_visible(ui, false);
        self.btnPosicoes.set_visible(ui, false);
        self.tmrTestar.set_interval(ui, 1.0);
        self.tmrTestar.set_enabled(ui, true);
    }

    /// Gravação, ou outra tela: tudo some e para.
    pub fn sair(&mut self, ui: &mut Ui) {
        self.parar_tudo(ui);
        self.data.camera.clear();
        self.form.set_visible(ui, false);
    }

    /// Para o movimento e a fala (trocar de tela com o botão apertado deixaria a câmera
    /// girando, e com o microfone aberto, falando sem saber).
    pub fn parar_tudo(&mut self, ui: &mut Ui) {
        self.tmrTestar.set_enabled(ui, false);
        self.parar(ui);
        self.fala_parar(ui);
        self.player(ui, |p, ui| p.fechar_posicoes(ui));
    }

    /// Abre ou fecha o teclado; fechar para o movimento em curso.
    fn alternar(&mut self, ui: &mut Ui, abrir: Option<bool>) {
        let mostrar = abrir.unwrap_or(!self.pnlCorpo.visible(ui));
        if !mostrar {
            self.parar(ui);
            self.player(ui, |p, ui| p.fechar_posicoes(ui));
        }
        self.pnlCorpo.set_visible(ui, mostrar);
        self.btnAbrir.set_checked(ui, mostrar);
        if mostrar {
            self.ajustar_altura(ui);
        } else {
            self.tamanho(ui, false);
        }
    }

    fn testar(&mut self, ui: &mut Ui) {
        let cam = self.data.camera.clone();
        if cam.is_empty() {
            return;
        }
        self.pedir(ui, "&acao=testar", 0, move |p, ui, j| {
            if p.data.camera != cam {
                return;
            }
            if j["ok"].as_bool() == Some(true) {
                p.form.set_visible(ui, true);
                p.tamanho(ui, false);
                // O `via` diz qual protocolo atendeu: lista de presets ou números.
                let via = j["via"].as_str().unwrap_or("").to_owned();
                p.montar_presets(ui, via);
                p.ver_se_tem_fala(ui);
                return;
            }
            p.data.tentativa += 1;
            if let Some(&espera) = ESPERAS_PTZ_MS.get(p.data.tentativa) {
                p.tmrTestar.set_interval(ui, espera as f64);
                p.tmrTestar.set_enabled(ui, true);
            }
        });
    }

    // --------------------------------------------------------- andar

    pub fn parar(&mut self, ui: &mut Ui) {
        self.tmrTeto.set_enabled(ui, false);
        self.data.esticou = false;
        if !self.data.andando {
            return;
        }
        self.data.andando = false;
        self.pedir(ui, "&acao=parar", 0, |_, _, _| {});
    }

    fn andar(&mut self, ui: &mut Ui, pan: f64, tilt: f64, zoom: f64) {
        if self.data.andando {
            return;
        }
        self.data.andando = true;
        self.data.esticou = false;
        // Milésimos, e não decimal: sem ponto nem vírgula para errar na query.
        let params = format!("&acao=mover&pan={}&tilt={}&zoom={}", (pan * 1000.0).round() as i64, (tilt * 1000.0).round() as i64, (zoom * 1000.0).round() as i64);
        self.data.params = params.clone();
        self.pedir(ui, &params, 0, |p, ui, r| p.repetir(ui, r));
        self.tmrTeto.set_interval(ui, TETO_PTZ_MS);
        self.tmrTeto.set_enabled(ui, true);
    }

    /// Câmera ONVIF que anda em PASSO: segurar manda de novo, um depois do outro.
    fn repetir(&mut self, ui: &mut Ui, r: Value) {
        if !self.data.andando || r["via"].as_str() != Some("onvif") {
            return;
        }
        if !self.data.esticou {
            self.data.esticou = true;
            self.tmrTeto.set_enabled(ui, false);
            self.tmrTeto.set_interval(ui, TETO_PTZ_PASSO_MS);
            self.tmrTeto.set_enabled(ui, true);
        }
        let params = self.data.params.clone();
        self.pedir(ui, &params, PTZ_REPETE_MS, |p, ui, r| p.repetir(ui, r));
    }

    fn pintar_velocidade(&mut self, ui: &mut Ui) {
        let v = self.data.vel;
        self.btnLenta.set_checked(ui, v == 350);
        self.btnMedia.set_checked(ui, v == 700);
        self.btnRapida.set_checked(ui, v == 1000);
    }

    // ------------------------------------------------------- presets

    /// A tira de posições. ONVIF lista (com nome); DVRIP só aceita "vá para o número N".
    fn montar_presets(&mut self, ui: &mut Ui, via: String) {
        self.data.montagem += 1;
        let minha = self.data.montagem;
        self.data.via = via.clone();
        self.layPresets.set_visible(ui, false);
        if via == "onvif" {
            self.pedir(ui, "&acao=presets", 0, move |p, ui, j| {
                if minha != p.data.montagem {
                    return;
                }
                // Câmera que não sabe LISTAR não sabe guardar nem apagar: sem tira.
                if j["ok"].as_bool() != Some(true) {
                    p.btnPosicoes.set_visible(ui, false);
                    p.layPresets.set_visible(ui, false);
                    p.player(ui, |pl, ui| pl.fechar_posicoes(ui));
                    return;
                }
                let lista: Vec<(String, String)> = j["presets"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|x| {
                        let tok = x["token"].as_str().unwrap_or("").to_owned();
                        let nome = x["nome"].as_str().filter(|n| !n.is_empty()).map_or_else(|| tok.clone(), str::to_owned);
                        (tok, nome)
                    })
                    .collect();
                p.pintar_presets(ui, lista.clone());
                p.player(ui, move |pl, ui| pl.posicoes_mudaram(ui, lista));
            });
            return;
        }
        let lista = (1..=PRESETS_DVRIP).map(|i| (i.to_string(), i.to_string())).collect();
        self.pintar_presets(ui, lista);
    }

    /// Os botões da tira: um por posição (até 12), com o nome cortado em 6 letras e o
    /// nome inteiro na dica. Os que sobram ficam escondidos.
    fn pintar_presets(&mut self, ui: &mut Ui, lista: Vec<(String, String)>) {
        let botoes = [
            self.btnPreset1, self.btnPreset2, self.btnPreset3, self.btnPreset4, self.btnPreset5, self.btnPreset6,
            self.btnPreset7, self.btnPreset8, self.btnPreset9, self.btnPreset10, self.btnPreset11, self.btnPreset12,
        ];
        for (i, b) in botoes.iter().enumerate() {
            match lista.get(i) {
                Some((_, nome)) => {
                    b.set_text(ui, nome.chars().take(6).collect::<String>());
                    b.set_hint(ui, nome.as_str());
                    b.set_visible(ui, true);
                }
                None => b.set_visible(ui, false),
            }
        }
        self.data.presets = lista;
        // O lápis fecha a tira: com ele ela nunca fica vazia, e o P sempre serve.
        self.btnPosicoes.set_visible(ui, true);
        self.ajustar_altura(ui);
    }

    /// A tira tem 4 botões por linha (as posições e o lápis); o teclado cresce com ela.
    fn linhas_presets(&self, ui: &Ui) -> usize {
        if !self.layPresets.visible(ui) {
            return 0;
        }
        (self.data.presets.len().min(12) + 1).div_ceil(4)
    }

    fn ajustar_altura(&mut self, ui: &mut Ui) {
        let linhas = self.linhas_presets(ui);
        let presets = if linhas == 0 { 0.0 } else { linhas as f64 * 28.0 + 6.0 };
        self.layPresets.set_height(ui, (linhas as f64 * 28.0).max(0.0));
        let corpo = 136.0 + 32.0 + presets;
        self.pnlCorpo.set_height(ui, corpo);
        if self.pnlCorpo.visible(ui) {
            let altura = (corpo + 6.0 + 30.0 + 12.0 + 8.0) as f32;
            self.player(ui, move |p, ui| p.ajustar_ptz(ui, altura));
        }
    }

    /// Guardar ou apagar, pedido pelo diálogo das posições.
    pub fn mexer_posicao(&mut self, ui: &mut Ui, op: &str, valor: &str, nome: &str) {
        let mut params = format!("&acao=preset&op={op}");
        if !valor.is_empty() {
            params.push_str(&format!("&n={}", nucleo::enc(valor)));
        }
        let nome = nome.to_owned();
        self.pedir(ui, &params, 0, move |p, ui, j| {
            if j["ok"].as_bool() != Some(true) {
                let m = format!("não deu certo: {}", j["error"].as_str().or(j["motivo"].as_str()).unwrap_or("sem resposta"));
                eprintln!("[ptz] {nome}: {m}");
                p.player(ui, move |pl, ui| pl.recado_posicoes(ui, m));
                return;
            }
            // No ONVIF a lista é da câmera e acabou de mudar; no DVRIP os números são os
            // mesmos quatro.
            if p.data.via == "onvif" {
                let via = p.data.via.clone();
                p.montar_presets(ui, via);
            }
        });
    }

    // --------------------------------------------------------- a fala

    fn ver_se_tem_fala(&mut self, ui: &mut Ui) {
        let cam = self.data.camera.clone();
        let uri = nucleo::api(&format!("/api/fala?camera={}&acao=testar", nucleo::enc(&cam)), &self.data.escopo);
        nucleo::pedir::<FraPtz>(ui, self.form.id, "GET", uri, Vec::new(), move |p, ui, r| {
            if p.data.camera == cam {
                p.btnFalar.set_visible(ui, r.json_value()["ok"].as_bool() == Some(true));
            }
        });
    }

    fn fala_aviso(&mut self, ui: &mut Ui, m: &str) {
        eprintln!("[fala] {m}");
        self.lblFalaMsg.set_text(ui, m);
        self.pnlFalaMsg.set_visible(ui, true);
        // Tempo de ler uma frase inteira; mensagem nova reinicia a conta.
        self.tmrFalaMsg.set_enabled(ui, false);
        self.tmrFalaMsg.set_enabled(ui, true);
    }

    fn marcar_fala(&mut self, ui: &mut Ui, on: bool) {
        self.btnFalar.set_checked(ui, on);
        self.btnFalar.set_text(ui, if on { "Falando" } else { "Falar" });
        // Falando: a cor da interação, a mesma da faixa na régua.
        self.btnFalar.set_fill(ui, ColorRef::token(if on { "interacao" } else { "" }));
        self.btnFalar.set_text_color(ui, ColorRef::token(if on { "#2E0A3F" } else { "" }));
    }

    fn fala_ligar(&mut self, ui: &mut Ui) {
        if self.data.falando || self.data.camera.is_empty() {
            return;
        }
        match Microfone::abrir() {
            Ok(m) => {
                self.data.microfone = Some(m);
                self.data.falando = true;
                self.data.fim = false;
                self.data.enviando = false;
                self.marcar_fala(ui, true);
                self.tmrFala.set_enabled(ui, true);
            }
            Err(e) => self.fala_aviso(ui, &format!("microfone: {e}")),
        }
    }

    fn fala_pedir(&self, ui: &Ui, acao: &str, corpo: Vec<u8>, f: impl FnOnce(&mut FraPtz, &mut Ui, Value) + Send + 'static) {
        let uri = nucleo::api(&format!("/api/fala?camera={}&acao={acao}", nucleo::enc(&self.data.camera)), &self.data.escopo);
        let metodo = if corpo.is_empty() { "GET" } else { "POST" };
        nucleo::pedir::<FraPtz>(ui, self.form.id, metodo, uri, corpo, move |p, ui, r| f(p, ui, r.json_value()));
    }

    /// Um POST de cada vez: dois no ar podem chegar fora de ordem, e áudio fora de ordem
    /// é pior que áudio atrasado. O que se junta enquanto um está no ar vai no seguinte.
    fn fala_despachar(&mut self, ui: &mut Ui) {
        let Some(m) = self.data.microfone.as_mut() else { return };
        m.captar();
        if self.data.enviando || self.data.fim {
            return;
        }
        let pcm = m.tirar();
        if pcm.is_empty() {
            return;
        }
        self.data.enviando = true;
        self.fala_pedir(ui, "enviar", pcm, |p, ui, j| {
            p.data.enviando = false;
            // Parou enquanto este estava no ar: o fechar sai só agora.
            if p.data.fim {
                p.fala_pedir(ui, "fechar", Vec::new(), |_, _, _| {});
                return;
            }
            if j["ok"].as_bool() != Some(true) {
                p.fala_parar(ui);
                let m = j["motivo"].as_str().or(j["error"].as_str()).unwrap_or("a câmera não aceitou o áudio").to_owned();
                p.fala_aviso(ui, &m);
            }
        });
    }

    fn fala_parar(&mut self, ui: &mut Ui) {
        if !self.data.falando {
            return;
        }
        self.data.falando = false;
        self.data.fim = true;
        self.data.microfone = None;
        self.tmrFala.set_enabled(ui, false);
        self.marcar_fala(ui, false);
        // Com um envio no ar, quem manda o fechar é a resposta dele.
        if !self.data.enviando {
            self.fala_pedir(ui, "fechar", Vec::new(), |_, _, _| {});
        }
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraPtz {
    pub fn btnAbrir_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.alternar(ui, None);
    }

    /// Pelo aperto, e não pelo clique: senão o "segurar para falar" não existiria.
    pub fn btnFalar_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.data.aperto = Some(Instant::now());
        self.data.ligou_no_aperto = !self.data.falando;
        if !self.data.falando {
            self.fala_ligar(ui);
        }
    }

    /// Toque curto que ligou: fica ligado. Segurou, ou tocou em quem já falava: desliga.
    pub fn btnFalar_up(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let Some(t) = self.data.aperto.take() else { return };
        let segurou = t.elapsed().as_millis() >= FALA_SEGURAR_MS;
        if segurou || !self.data.ligou_no_aperto {
            self.fala_parar(ui);
        }
    }

    /// O lápis no fim da tira: o diálogo das posições.
    pub fn btnEditarPosicoes_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let via = self.data.via.clone();
        let lista = (via == "onvif").then(|| self.data.presets.clone());
        self.player(ui, move |p, ui| p.abrir_posicoes(ui, via, lista));
        if self.data.via == "onvif" {
            let via = self.data.via.clone();
            self.montar_presets(ui, via);
        }
    }

    /// Uma posição da tira: o `tag` do botão é o número dela na lista (1 a 12).
    pub fn btnPreset_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let i = match ui.get_prop(sender, "tag") {
            Ok(PropValue::Int(t)) if t >= 1 => (t - 1) as usize,
            _ => return,
        };
        let Some((valor, nome)) = self.data.presets.get(i).cloned() else { return };
        self.pedir(ui, &format!("&acao=preset&n={}", nucleo::enc(&valor)), 0, move |_, _, j| {
            if j["ok"].as_bool() != Some(true) {
                eprintln!("[ptz] preset {nome}: {}", j["error"].as_str().or(j["motivo"].as_str()).unwrap_or("sem resposta"));
            }
        });
    }

    /// O P abre e fecha a tira de presets.
    pub fn btnPosicoes_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let v = self.layPresets.visible(ui);
        self.layPresets.set_visible(ui, !v);
        self.ajustar_altura(ui);
    }

    /// A velocidade escolhida, em milésimos do máximo, lembrada entre aberturas.
    pub fn btnVelocidade_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let v = match ui.get_prop(sender, "tag") {
            Ok(PropValue::Int(t)) => t,
            _ => return,
        };
        self.data.vel = v;
        estado::guardar_preferencia(ui, "ptzVel", v.into());
        self.pintar_velocidade(ui);
    }

    pub fn btnSeta_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = args;
        let tag = match ui.get_prop(sender, "tag") {
            Ok(PropValue::Int(t)) => t,
            _ => return,
        };
        // Lida no APERTO: trocar a velocidade entre um movimento e outro vale no próximo.
        let v = self.data.vel as f64 / 1000.0;
        let (pan, tilt, zoom) = match tag {
            1 => (-1.0, 1.0, 0.0),
            2 => (0.0, 1.0, 0.0),
            3 => (1.0, 1.0, 0.0),
            4 => (-1.0, 0.0, 0.0),
            6 => (1.0, 0.0, 0.0),
            9 => (-1.0, -1.0, 0.0),
            10 => (0.0, -1.0, 0.0),
            11 => (1.0, -1.0, 0.0),
            7 => (0.0, 0.0, 1.0),
            8 => (0.0, 0.0, -1.0),
            _ => return,
        };
        self.andar(ui, pan * v, tilt * v, zoom * v);
    }

    pub fn btnSeta_up(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.parar(ui);
    }

    /// O teto: se o soltar do botão se perder, alguém tem de parar a câmera.
    pub fn tmrTeto_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.parar(ui);
    }

    pub fn tmrTestar_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.tmrTestar.set_enabled(ui, false);
        self.testar(ui);
    }

    pub fn tmrFala_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.fala_despachar(ui);
    }

    pub fn tmrFalaMsg_timer(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        self.tmrFalaMsg.set_enabled(ui, false);
        self.pnlFalaMsg.set_visible(ui, false);
    }
}
