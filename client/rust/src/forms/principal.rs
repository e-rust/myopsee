//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::estado::{self, Dia};
use crate::generated::{FraCamera, FraCameraServ, FraCameras, FraCamerasServ, FraDeteccao, FraDias, FraEventos, FraInicio, FraParametros, FraPlayer, FraServidor, FraServidores, FrmPrincipal};
use crate::nucleo;

/// Para onde as telas pedem para ir. Quem decide o que mostrar e o que avisar é a casca:
/// as telas não se conhecem.
pub enum Ir {
    /// A lista de tudo, sem servidor escolhido (e relida).
    Inicio,
    /// Recarrega a inicial sem sair dela.
    AtualizarInicio,
    Servidores,
    /// O cadastro de um servidor (`None`: novo).
    EditarServidor(Option<usize>),
    /// A lista de câmeras de um servidor.
    EntrarNoServidor(String),
    /// De volta à lista de câmeras, sem relê-la.
    VoltarCameras,
    /// Da lista de câmeras para trás: para onde se entrou no servidor.
    SairDoServidor,
    Parametros,
    /// O cadastro de uma câmera do aparelho (`None`: nova).
    EditarCamera(Option<String>),
    /// De volta à lista de onde se abriu a câmera (relida).
    VoltarParaLista,
    /// Uma câmera, de uma origem (`escopo`: servidor; vazio: o aparelho).
    AbrirCamera { escopo: String, camera: String, historico: bool },
    /// Os dias de gravação da câmera da tela (do ao vivo).
    DiasDoAoVivo,
    /// Uma gravação: o dia e, se houver, o instante.
    Gravacao { dia: Dia, ms: Option<i64> },
    /// Volta ao player sem reabrir (dos eventos).
    Player,
    /// De volta dos dias.
    VoltarDosDias,
    /// Do player, para trás.
    VoltarDoPlayer,
    /// Os eventos de um trecho da câmera (do player).
    Eventos { camera: String, escopo: String, de: i64, ate: i64 },
    /// A sintonia da detecção de movimento; `de`/`ate` zerados: o trecho padrão.
    Deteccao { camera: String, escopo: String, de: i64, ate: i64, volta: Volta },
    /// Volta da sintonia para onde ela foi aberta.
    VoltarDaDeteccao,
    /// O cadastro de câmeras do servidor em uso (relido).
    CamerasServ,
    /// Uma câmera do cadastro do servidor (`None`: nova).
    EditarCameraServ(Option<serde_json::Value>),
    /// Leva a reprodução a um instante (o clique num evento).
    Instante(i64),
    /// Liga ou desliga o sempre à frente.
    AlternarFrente,
}

/// Para onde volta a sintonia da detecção.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Volta {
    #[default]
    Cameras,
    Player,
}

/// As telas: um frame cada.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Tela {
    #[default]
    Inicio,
    Servidores,
    Servidor,
    Parametros,
    Cameras,
    Camera,
    Dias,
    Player,
    Eventos,
    CamerasServ,
    CameraServ,
    Deteccao,
}

/// O estado da navegação.
#[derive(Default)]
pub struct Data {
    tela: Tela,
    /// De onde se abriu a câmera: da inicial ou da lista de um servidor.
    lista_de_origem: Tela,
    /// De onde se entrou no servidor.
    origem_servidor: Tela,
    /// A lista de dias foi aberta de dentro do ao vivo.
    dias_veio_do_ao_vivo: bool,
    /// Há dia aberto no player (gravação).
    com_dia: bool,
    volta_deteccao: Volta,
    /// As telas de onde se voltou (o botão "avançar" do mouse refaz).
    adiante: Vec<Tela>,
    /// O voltar em curso veio do mouse: não esquece o caminho de avanço.
    voltando: bool,
    ultimo_extra: Option<std::time::Instant>,
}

/// Pede à casca para ir a outro lugar. `quem`: qualquer componente de qualquer tela.
pub fn navegar(ui: &mut Ui, quem: ComponentId, ir: Ir) {
    ui.with_form::<FrmPrincipal>(quem, move |p, ui| p.ir(ui, ir));
}

/// Roda `f` com o form `T` que está dentro do frame.
fn no_frame<T: 'static>(ui: &mut Ui, frame: ComponentId, f: impl FnOnce(&mut T, &mut Ui) + 'static) {
    if let Some(&raiz) = ui.children(frame).first() {
        ui.with_form::<T>(raiz, f);
    }
}

#[allow(non_snake_case)]
impl FrmPrincipal {
    fn frame(&self, t: Tela) -> ComponentId {
        match t {
            Tela::Inicio => self.frInicio.id,
            Tela::Servidores => self.frServidores.id,
            Tela::Servidor => self.frServidor.id,
            Tela::Parametros => self.frParametros.id,
            Tela::Cameras => self.frCameras.id,
            Tela::Camera => self.frCamera.id,
            Tela::Dias => self.frDias.id,
            Tela::Player => self.frPlayer.id,
            Tela::Eventos => self.frEventos.id,
            Tela::CamerasServ => self.frCamerasServ.id,
            Tela::CameraServ => self.frCameraServ.id,
            Tela::Deteccao => self.frDeteccao.id,
        }
    }

    /// Troca a tela. Sair do player pausa (e volta tocando, se tocava); a PTZ e a fala
    /// param com a troca, como na página.
    fn mostrar(&mut self, ui: &mut Ui, t: Tela) {
        let antes = self.data.tela;
        for x in [Tela::Inicio, Tela::Servidores, Tela::Servidor, Tela::Parametros, Tela::Cameras, Tela::Camera, Tela::Dias, Tela::Player, Tela::Eventos, Tela::CamerasServ, Tela::CameraServ, Tela::Deteccao] {
            let _ = ui.set_prop(self.frame(x), "visible", x == t);
        }
        self.data.tela = t;
        if antes == Tela::Player && t != Tela::Player {
            no_frame::<FraPlayer>(ui, self.frPlayer.id, |f, ui| f.sair(ui));
        } else if antes != Tela::Player && t == Tela::Player {
            no_frame::<FraPlayer>(ui, self.frPlayer.id, |f, ui| f.voltar(ui));
        }
    }

    /// Guarda de qual LISTA a câmera foi aberta (a inicial ou a de um servidor): é para
    /// ela que o voltar do player e dos dias leva. De qualquer outra tela, a inicial.
    fn marcar_origem(&mut self) {
        self.data.lista_de_origem = if self.data.tela == Tela::Cameras { Tela::Cameras } else { Tela::Inicio };
    }

    fn ir_inicio(&mut self, ui: &mut Ui) {
        estado::com(|e| e.serv_atual.clear());
        self.mostrar(ui, Tela::Inicio);
        no_frame::<FraInicio>(ui, self.frInicio.id, |f, ui| f.carregar(ui));
    }

    fn ir_servidores(&mut self, ui: &mut Ui) {
        self.mostrar(ui, Tela::Servidores);
        no_frame::<FraServidores>(ui, self.frServidores.id, |f, ui| f.pintar(ui));
    }

    fn ir_cameras(&mut self, ui: &mut Ui, recarregar: bool) {
        self.mostrar(ui, Tela::Cameras);
        if recarregar {
            no_frame::<FraCameras>(ui, self.frCameras.id, |f, ui| f.carregar(ui));
        }
    }

    /// Para onde vai cada pedido.
    pub fn ir(&mut self, ui: &mut Ui, ir: Ir) {
        if !self.data.voltando && !matches!(ir, Ir::AlternarFrente | Ir::AtualizarInicio) {
            self.data.adiante.clear();
        }
        match ir {
            Ir::Inicio => self.ir_inicio(ui),
            Ir::AtualizarInicio => no_frame::<FraInicio>(ui, self.frInicio.id, |f, ui| f.carregar(ui)),
            Ir::Servidores => self.ir_servidores(ui),
            Ir::EditarServidor(i) => {
                self.mostrar(ui, Tela::Servidor);
                no_frame::<FraServidor>(ui, self.frServidor.id, move |f, ui| f.editar(ui, i));
            }
            Ir::EntrarNoServidor(nome) => {
                self.data.origem_servidor = self.data.tela;
                estado::com(|e| e.serv_atual = nome.clone());
                self.mostrar(ui, Tela::Cameras);
                no_frame::<FraCameras>(ui, self.frCameras.id, move |f, ui| f.abrir(ui, &nome));
            }
            Ir::VoltarCameras => self.ir_cameras(ui, false),
            Ir::SairDoServidor => {
                if self.data.origem_servidor == Tela::Servidores {
                    self.ir_servidores(ui);
                } else {
                    self.ir_inicio(ui);
                }
            }
            Ir::Parametros => {
                if !estado::com_servidor() {
                    return;
                }
                self.mostrar(ui, Tela::Parametros);
                no_frame::<FraParametros>(ui, self.frParametros.id, |f, ui| f.abrir(ui));
            }
            Ir::EditarCamera(nome) => {
                estado::com(|e| e.serv_atual.clear());
                self.marcar_origem();
                self.mostrar(ui, Tela::Camera);
                no_frame::<FraCamera>(ui, self.frCamera.id, move |f, ui| f.editar(ui, nome.as_deref()));
            }
            Ir::VoltarParaLista => {
                if self.data.lista_de_origem == Tela::Inicio {
                    self.ir_inicio(ui);
                } else {
                    self.ir_cameras(ui, true);
                }
            }
            Ir::AbrirCamera { escopo, camera, historico } => {
                estado::com(|e| e.serv_atual = escopo);
                self.marcar_origem();
                self.data.dias_veio_do_ao_vivo = false;
                if historico {
                    self.mostrar(ui, Tela::Dias);
                    no_frame::<FraDias>(ui, self.frDias.id, move |f, ui| f.abrir(ui, &camera));
                } else {
                    self.data.com_dia = false;
                    self.mostrar(ui, Tela::Player);
                    no_frame::<FraPlayer>(ui, self.frPlayer.id, move |f, ui| f.ao_vivo(ui, &camera));
                }
            }
            Ir::DiasDoAoVivo => {
                self.data.dias_veio_do_ao_vivo = true;
                let camera = estado::com(|e| e.cam_atual.clone());
                self.mostrar(ui, Tela::Dias);
                no_frame::<FraDias>(ui, self.frDias.id, move |f, ui| f.abrir(ui, &camera));
            }
            Ir::Gravacao { dia, ms } => {
                self.data.dias_veio_do_ao_vivo = false;
                self.data.com_dia = true;
                let camera = estado::com(|e| e.cam_atual.clone());
                self.mostrar(ui, Tela::Player);
                no_frame::<FraPlayer>(ui, self.frPlayer.id, move |f, ui| f.abrir_dia(ui, &camera, dia, ms));
            }
            Ir::Player => self.mostrar(ui, Tela::Player),
            Ir::VoltarDosDias => {
                let t = if self.data.dias_veio_do_ao_vivo { Tela::Player } else { self.data.lista_de_origem };
                self.mostrar(ui, t);
            }
            Ir::VoltarDoPlayer => {
                let t = if self.data.com_dia { Tela::Dias } else { self.data.lista_de_origem };
                self.mostrar(ui, t);
            }
            Ir::Eventos { camera, escopo, de, ate } => {
                self.mostrar(ui, Tela::Eventos);
                no_frame::<FraEventos>(ui, self.frEventos.id, move |f, ui| f.abrir(ui, &camera, &escopo, de, ate));
            }
            Ir::Deteccao { camera, escopo, de, ate, volta } => {
                self.data.volta_deteccao = volta;
                self.mostrar(ui, Tela::Deteccao);
                no_frame::<FraDeteccao>(ui, self.frDeteccao.id, move |f, ui| f.abrir(ui, &camera, &escopo, de, ate));
            }
            Ir::VoltarDaDeteccao => {
                let t = if self.data.volta_deteccao == Volta::Player { Tela::Player } else { Tela::Cameras };
                self.mostrar(ui, t);
            }
            Ir::CamerasServ => {
                self.mostrar(ui, Tela::CamerasServ);
                no_frame::<FraCamerasServ>(ui, self.frCamerasServ.id, |f, ui| f.abrir(ui));
            }
            Ir::EditarCameraServ(cam) => {
                self.mostrar(ui, Tela::CameraServ);
                no_frame::<FraCameraServ>(ui, self.frCameraServ.id, move |f, ui| f.editar(ui, cam));
            }
            Ir::Instante(ms) => {
                self.data.com_dia = true;
                self.mostrar(ui, Tela::Player);
                no_frame::<FraPlayer>(ui, self.frPlayer.id, move |f, ui| f.ir_para_instante(ui, ms));
            }
            Ir::AlternarFrente => self.alternar_frente(ui),
        }
    }

    /// A janela acima das outras (Ctrl+T), lembrada entre uma abertura e outra.
    fn alternar_frente(&mut self, ui: &mut Ui) {
        let ligar = !self.form.topmost(ui);
        self.aplicar_frente(ui, ligar);
        estado::guardar_preferencia("sempreAFrente", ligar.into());
    }

    fn aplicar_frente(&mut self, ui: &mut Ui, ligar: bool) {
        self.form.set_topmost(ui, ligar);
        // A janela só lê o `topmost` ao ser criada: com ela aberta, quem muda o nível é o
        // comando (mudar só a propriedade pintava o botão e a janela não subia).
        ui.window_command(self.form.id, WindowCommand::SetTopmost(ligar));
        no_frame::<FraPlayer>(ui, self.frPlayer.id, move |f, ui| f.pintar_frente(ui, ligar));
    }

    /// O "voltar" da tela que está à vista: o mesmo da seta de cada uma.
    fn para_tras(&mut self, ui: &mut Ui) {
        let antes = self.data.tela;
        let ir = match antes {
            Tela::Inicio => return,
            Tela::Servidores => Ir::Inicio,
            Tela::Servidor => Ir::Servidores,
            Tela::Parametros => Ir::VoltarCameras,
            Tela::Cameras => Ir::SairDoServidor,
            Tela::Camera => Ir::VoltarParaLista,
            Tela::Dias => Ir::VoltarDosDias,
            Tela::Player => Ir::VoltarDoPlayer,
            Tela::Eventos => Ir::Player,
            Tela::CamerasServ => Ir::VoltarCameras,
            Tela::CameraServ => Ir::CamerasServ,
            Tela::Deteccao => Ir::VoltarDaDeteccao,
        };
        self.data.voltando = true;
        self.ir(ui, ir);
        self.data.voltando = false;
        if self.data.tela != antes {
            self.data.adiante.push(antes);
        }
    }

    /// O "avançar": desfaz o último voltar, sem recarregar a tela (ela guardou o que
    /// mostrava). Ir para outro lugar de outro jeito esquece o caminho de volta.
    fn para_frente(&mut self, ui: &mut Ui) {
        if let Some(t) = self.data.adiante.pop() {
            self.mostrar(ui, t);
        }
    }

    /// `on_intercept`: os botões laterais do mouse (voltar e avançar), em qualquer tela.
    pub fn eiMouse_intercept(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = sender;
        let EventArgs::Intercept(e) = args else { return Ok(()) };
        let EventArgs::Pointer(p) = &e.args else { return Ok(()) };
        if !matches!(p.button, PointerButton::Back | PointerButton::Forward) {
            return Ok(());
        }
        ui.cancel_event();
        // Um aperto só: o mesmo aperto pode chegar por mais de um componente.
        let agora = std::time::Instant::now();
        if self.data.ultimo_extra.is_some_and(|t| agora.duration_since(t).as_millis() < 150) {
            return Ok(());
        }
        self.data.ultimo_extra = Some(agora);
        if p.button == PointerButton::Back {
            self.para_tras(ui);
        } else {
            self.para_frente(ui);
        }
        Ok(())
    }

    /// `on_back`: a tecla Voltar do Android faz o mesmo que a seta da tela (e que o botão
    /// "voltar" do mouse). Na inicial não há para onde voltar: sem resposta, o Android faz o
    /// de sempre (o app vai para segundo plano).
    pub fn frmPrincipal_back(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (sender, args);
        if self.data.tela != Tela::Inicio {
            ui.reply("handled", true);
            self.para_tras(ui);
        }
        Ok(())
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    /// `on_key_down`: Ctrl+T, em qualquer tela, liga ou desliga o sempre à frente.
    pub fn frmPrincipal_key_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = sender;
        if let EventArgs::Key(k) = args {
            if k.modifiers.ctrl && !k.modifiers.alt && !k.modifiers.shift && k.key == Key::Char('t') {
                self.alternar_frente(ui);
            }
        }
        Ok(())
    }

    pub fn frmPrincipal_show(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        // A janela nasce normal; se da última vez ficou fixada, volta a ficar.
        let lembrado = estado::preferencia("sempreAFrente").as_bool() == Some(true);
        self.aplicar_frente(ui, lembrado);
        estado::recarregar();
        self.ir_inicio(ui);
    }

    /// `on_close_query`: sair fecha o player, o ao vivo e as sessões de comando.
    pub fn frmPrincipal_close_query(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (sender, args);
        no_frame::<FraPlayer>(ui, self.frPlayer.id, |f, ui| f.sair(ui));
        nucleo::encerrar();
        Ok(())
    }
}
