//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/frainicio.rs"]
pub mod frainicio;

#[path = "../src/forms/fraservidores.rs"]
pub mod fraservidores;

#[path = "../src/forms/fraservidor.rs"]
pub mod fraservidor;

#[path = "../src/forms/fraparametros.rs"]
pub mod fraparametros;

#[path = "../src/forms/fracameras.rs"]
pub mod fracameras;

#[path = "../src/forms/fracamera.rs"]
pub mod fracamera;

#[path = "../src/forms/fradias.rs"]
pub mod fradias;

#[path = "../src/forms/fraplayer.rs"]
pub mod fraplayer;

#[path = "../src/forms/fraregua.rs"]
pub mod fraregua;

#[path = "../src/forms/fraptz.rs"]
pub mod fraptz;

#[path = "../src/forms/fraposicoes.rs"]
pub mod fraposicoes;

#[path = "../src/forms/fraeventos.rs"]
pub mod fraeventos;

#[path = "../src/forms/fracamerasserv.rs"]
pub mod fracamerasserv;

#[path = "../src/forms/fracameraserv.rs"]
pub mod fracameraserv;

#[path = "../src/forms/fradeteccao.rs"]
pub mod fradeteccao;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.frmPrincipal_show", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_show));
    ui.register_handler("frmPrincipal.frmPrincipal_close_query", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_close_query));
    ui.register_handler("frmPrincipal.frmPrincipal_back", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_back));
    ui.register_handler("frmPrincipal.frmPrincipal_key_down", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_key_down));
    ui.register_handler("frmPrincipal.eiMouse_intercept", aylis::prelude::instances::form_handler(FrmPrincipal::eiMouse_intercept));
    ui.register_form_class("fraInicio", FraInicio::bind);
    ui.register_handler("fraInicio.fraInicio_resize", aylis::prelude::instances::form_handler(FraInicio::fraInicio_resize));
    ui.register_handler("fraInicio.btnServidores_click", aylis::prelude::instances::form_handler(FraInicio::btnServidores_click));
    ui.register_handler("fraInicio.btnAtualizar_click", aylis::prelude::instances::form_handler(FraInicio::btnAtualizar_click));
    ui.register_handler("fraInicio.btnModo_click", aylis::prelude::instances::form_handler(FraInicio::btnModo_click));
    ui.register_handler("fraInicio.drLista_bind", aylis::prelude::instances::form_handler(FraInicio::drLista_bind));
    ui.register_handler("fraInicio.pnlSecao_click", aylis::prelude::instances::form_handler(FraInicio::pnlSecao_click));
    ui.register_handler("fraInicio.btnSecao_click", aylis::prelude::instances::form_handler(FraInicio::btnSecao_click));
    ui.register_handler("fraInicio.crdItem_click", aylis::prelude::instances::form_handler(FraInicio::crdItem_click));
    ui.register_handler("fraInicio.btnLado_click", aylis::prelude::instances::form_handler(FraInicio::btnLado_click));
    ui.register_handler("fraInicio.drGrade_bind", aylis::prelude::instances::form_handler(FraInicio::drGrade_bind));
    ui.register_handler("fraInicio.crdGrade_click", aylis::prelude::instances::form_handler(FraInicio::crdGrade_click));
    ui.register_handler("fraInicio.tmPrevias_timer", aylis::prelude::instances::form_handler(FraInicio::tmPrevias_timer));
    ui.register_form_class("fraServidores", FraServidores::bind);
    ui.register_handler("fraServidores.fraServidores_resize", aylis::prelude::instances::form_handler(FraServidores::fraServidores_resize));
    ui.register_handler("fraServidores.btnVoltar_click", aylis::prelude::instances::form_handler(FraServidores::btnVoltar_click));
    ui.register_handler("fraServidores.drLista_bind", aylis::prelude::instances::form_handler(FraServidores::drLista_bind));
    ui.register_handler("fraServidores.crdItem_click", aylis::prelude::instances::form_handler(FraServidores::crdItem_click));
    ui.register_handler("fraServidores.btnLado_click", aylis::prelude::instances::form_handler(FraServidores::btnLado_click));
    ui.register_handler("fraServidores.btnNovo_click", aylis::prelude::instances::form_handler(FraServidores::btnNovo_click));
    ui.register_form_class("fraServidor", FraServidor::bind);
    ui.register_handler("fraServidor.fraServidor_resize", aylis::prelude::instances::form_handler(FraServidor::fraServidor_resize));
    ui.register_handler("fraServidor.btnVoltar_click", aylis::prelude::instances::form_handler(FraServidor::btnVoltar_click));
    ui.register_handler("fraServidor.drRotas_bind", aylis::prelude::instances::form_handler(FraServidor::drRotas_bind));
    ui.register_handler("fraServidor.edtUrl_change", aylis::prelude::instances::form_handler(FraServidor::edtUrl_change));
    ui.register_handler("fraServidor.swTailscale_change", aylis::prelude::instances::form_handler(FraServidor::swTailscale_change));
    ui.register_handler("fraServidor.btnRemover_click", aylis::prelude::instances::form_handler(FraServidor::btnRemover_click));
    ui.register_handler("fraServidor.btnNovaRota_click", aylis::prelude::instances::form_handler(FraServidor::btnNovaRota_click));
    ui.register_handler("fraServidor.btnSalvar_click", aylis::prelude::instances::form_handler(FraServidor::btnSalvar_click));
    ui.register_handler("fraServidor.btnTestar_click", aylis::prelude::instances::form_handler(FraServidor::btnTestar_click));
    ui.register_handler("fraServidor.btnExcluir_click", aylis::prelude::instances::form_handler(FraServidor::btnExcluir_click));
    ui.register_form_class("fraParametros", FraParametros::bind);
    ui.register_handler("fraParametros.fraParametros_resize", aylis::prelude::instances::form_handler(FraParametros::fraParametros_resize));
    ui.register_handler("fraParametros.btnVoltar_click", aylis::prelude::instances::form_handler(FraParametros::btnVoltar_click));
    ui.register_handler("fraParametros.btnSalvar_click", aylis::prelude::instances::form_handler(FraParametros::btnSalvar_click));
    ui.register_handler("fraParametros.btnSenhaSalvar_click", aylis::prelude::instances::form_handler(FraParametros::btnSenhaSalvar_click));
    ui.register_handler("fraParametros.edtFiltro_change", aylis::prelude::instances::form_handler(FraParametros::edtFiltro_change));
    ui.register_handler("fraParametros.drLista_bind", aylis::prelude::instances::form_handler(FraParametros::drLista_bind));
    ui.register_handler("fraParametros.edtValor_change", aylis::prelude::instances::form_handler(FraParametros::edtValor_change));
    ui.register_form_class("fraCameras", FraCameras::bind);
    ui.register_handler("fraCameras.fraCameras_resize", aylis::prelude::instances::form_handler(FraCameras::fraCameras_resize));
    ui.register_handler("fraCameras.btnVoltar_click", aylis::prelude::instances::form_handler(FraCameras::btnVoltar_click));
    ui.register_handler("fraCameras.btnMenu_click", aylis::prelude::instances::form_handler(FraCameras::btnMenu_click));
    ui.register_handler("fraCameras.drLista_bind", aylis::prelude::instances::form_handler(FraCameras::drLista_bind));
    ui.register_handler("fraCameras.crdItem_click", aylis::prelude::instances::form_handler(FraCameras::crdItem_click));
    ui.register_handler("fraCameras.btnLado_click", aylis::prelude::instances::form_handler(FraCameras::btnLado_click));
    ui.register_handler("fraCameras.btnParametros_click", aylis::prelude::instances::form_handler(FraCameras::btnParametros_click));
    ui.register_handler("fraCameras.btnDeteccao_click", aylis::prelude::instances::form_handler(FraCameras::btnDeteccao_click));
    ui.register_handler("fraCameras.btnCamerasServidor_click", aylis::prelude::instances::form_handler(FraCameras::btnCamerasServidor_click));
    ui.register_form_class("fraCamera", FraCamera::bind);
    ui.register_handler("fraCamera.fraCamera_resize", aylis::prelude::instances::form_handler(FraCamera::fraCamera_resize));
    ui.register_handler("fraCamera.btnVoltar_click", aylis::prelude::instances::form_handler(FraCamera::btnVoltar_click));
    ui.register_handler("fraCamera.btnProcurar_click", aylis::prelude::instances::form_handler(FraCamera::btnProcurar_click));
    ui.register_handler("fraCamera.btnSalvar_click", aylis::prelude::instances::form_handler(FraCamera::btnSalvar_click));
    ui.register_handler("fraCamera.btnExcluir_click", aylis::prelude::instances::form_handler(FraCamera::btnExcluir_click));
    ui.register_form_class("fraDias", FraDias::bind);
    ui.register_handler("fraDias.fraDias_resize", aylis::prelude::instances::form_handler(FraDias::fraDias_resize));
    ui.register_handler("fraDias.btnVoltar_click", aylis::prelude::instances::form_handler(FraDias::btnVoltar_click));
    ui.register_handler("fraDias.drLista_bind", aylis::prelude::instances::form_handler(FraDias::drLista_bind));
    ui.register_handler("fraDias.crdItem_click", aylis::prelude::instances::form_handler(FraDias::crdItem_click));
    ui.register_form_class("fraPlayer", FraPlayer::bind);
    ui.register_handler("fraPlayer.fraPlayer_resize", aylis::prelude::instances::form_handler(FraPlayer::fraPlayer_resize));
    ui.register_handler("fraPlayer.pnlPalco_dblclick", aylis::prelude::instances::form_handler(FraPlayer::pnlPalco_dblclick));
    ui.register_handler("fraPlayer.pnlPalco_down", aylis::prelude::instances::form_handler(FraPlayer::pnlPalco_down));
    ui.register_handler("fraPlayer.pnlPalco_up", aylis::prelude::instances::form_handler(FraPlayer::pnlPalco_up));
    ui.register_handler("fraPlayer.pnlPalco_move", aylis::prelude::instances::form_handler(FraPlayer::pnlPalco_move));
    ui.register_handler("fraPlayer.pnlPalco_wheel", aylis::prelude::instances::form_handler(FraPlayer::pnlPalco_wheel));
    ui.register_handler("fraPlayer.pnlPalco_gesture", aylis::prelude::instances::form_handler(FraPlayer::pnlPalco_gesture));
    ui.register_handler("fraPlayer.btnVoltar_click", aylis::prelude::instances::form_handler(FraPlayer::btnVoltar_click));
    ui.register_handler("fraPlayer.btnFixar_click", aylis::prelude::instances::form_handler(FraPlayer::btnFixar_click));
    ui.register_handler("fraPlayer.btnTocar_click", aylis::prelude::instances::form_handler(FraPlayer::btnTocar_click));
    ui.register_handler("fraPlayer.btnVelocidade_click", aylis::prelude::instances::form_handler(FraPlayer::btnVelocidade_click));
    ui.register_handler("fraPlayer.btnSom_click", aylis::prelude::instances::form_handler(FraPlayer::btnSom_click));
    ui.register_handler("fraPlayer.btnHistorico_click", aylis::prelude::instances::form_handler(FraPlayer::btnHistorico_click));
    ui.register_handler("fraPlayer.btnEventos_click", aylis::prelude::instances::form_handler(FraPlayer::btnEventos_click));
    ui.register_handler("fraPlayer.btnFoto_click", aylis::prelude::instances::form_handler(FraPlayer::btnFoto_click));
    ui.register_handler("fraPlayer.btnExportar_click", aylis::prelude::instances::form_handler(FraPlayer::btnExportar_click));
    ui.register_handler("fraPlayer.tmrOcultar_timer", aylis::prelude::instances::form_handler(FraPlayer::tmrOcultar_timer));
    ui.register_handler("fraPlayer.tmrTiras_timer", aylis::prelude::instances::form_handler(FraPlayer::tmrTiras_timer));
    ui.register_handler("fraPlayer.btnVelItem_click", aylis::prelude::instances::form_handler(FraPlayer::btnVelItem_click));
    ui.register_handler("fraPlayer.edtExp_change", aylis::prelude::instances::form_handler(FraPlayer::edtExp_change));
    ui.register_handler("fraPlayer.btnExpSalvar_click", aylis::prelude::instances::form_handler(FraPlayer::btnExpSalvar_click));
    ui.register_handler("fraPlayer.btnExpCancelar_click", aylis::prelude::instances::form_handler(FraPlayer::btnExpCancelar_click));
    ui.register_handler("fraPlayer.dlgSalvarFoto_select", aylis::prelude::instances::form_handler(FraPlayer::dlgSalvarFoto_select));
    ui.register_handler("fraPlayer.dlgSalvarVideo_select", aylis::prelude::instances::form_handler(FraPlayer::dlgSalvarVideo_select));
    ui.register_form_class("fraRegua", FraRegua::bind);
    ui.register_handler("fraRegua.pnlRegua_dblclick", aylis::prelude::instances::form_handler(FraRegua::pnlRegua_dblclick));
    ui.register_handler("fraRegua.pnlRegua_down", aylis::prelude::instances::form_handler(FraRegua::pnlRegua_down));
    ui.register_handler("fraRegua.pnlRegua_up", aylis::prelude::instances::form_handler(FraRegua::pnlRegua_up));
    ui.register_handler("fraRegua.pnlRegua_move", aylis::prelude::instances::form_handler(FraRegua::pnlRegua_move));
    ui.register_handler("fraRegua.pnlRegua_wheel", aylis::prelude::instances::form_handler(FraRegua::pnlRegua_wheel));
    ui.register_handler("fraRegua.pnlRegua_gesture", aylis::prelude::instances::form_handler(FraRegua::pnlRegua_gesture));
    ui.register_form_class("fraPtz", FraPtz::bind);
    ui.register_handler("fraPtz.btnAbrir_click", aylis::prelude::instances::form_handler(FraPtz::btnAbrir_click));
    ui.register_handler("fraPtz.btnFalar_down", aylis::prelude::instances::form_handler(FraPtz::btnFalar_down));
    ui.register_handler("fraPtz.btnFalar_up", aylis::prelude::instances::form_handler(FraPtz::btnFalar_up));
    ui.register_handler("fraPtz.btnPreset_click", aylis::prelude::instances::form_handler(FraPtz::btnPreset_click));
    ui.register_handler("fraPtz.btnEditarPosicoes_click", aylis::prelude::instances::form_handler(FraPtz::btnEditarPosicoes_click));
    ui.register_handler("fraPtz.btnPosicoes_click", aylis::prelude::instances::form_handler(FraPtz::btnPosicoes_click));
    ui.register_handler("fraPtz.btnVelocidade_click", aylis::prelude::instances::form_handler(FraPtz::btnVelocidade_click));
    ui.register_handler("fraPtz.btnSeta_down", aylis::prelude::instances::form_handler(FraPtz::btnSeta_down));
    ui.register_handler("fraPtz.btnSeta_up", aylis::prelude::instances::form_handler(FraPtz::btnSeta_up));
    ui.register_handler("fraPtz.tmrTeto_timer", aylis::prelude::instances::form_handler(FraPtz::tmrTeto_timer));
    ui.register_handler("fraPtz.tmrTestar_timer", aylis::prelude::instances::form_handler(FraPtz::tmrTestar_timer));
    ui.register_handler("fraPtz.tmrFala_timer", aylis::prelude::instances::form_handler(FraPtz::tmrFala_timer));
    ui.register_handler("fraPtz.tmrFalaMsg_timer", aylis::prelude::instances::form_handler(FraPtz::tmrFalaMsg_timer));
    ui.register_form_class("fraPosicoes", FraPosicoes::bind);
    ui.register_handler("fraPosicoes.fraPosicoes_click", aylis::prelude::instances::form_handler(FraPosicoes::fraPosicoes_click));
    ui.register_handler("fraPosicoes.drLista_bind", aylis::prelude::instances::form_handler(FraPosicoes::drLista_bind));
    ui.register_handler("fraPosicoes.btnApagar_click", aylis::prelude::instances::form_handler(FraPosicoes::btnApagar_click));
    ui.register_handler("fraPosicoes.btnGuardar_click", aylis::prelude::instances::form_handler(FraPosicoes::btnGuardar_click));
    ui.register_handler("fraPosicoes.btnFechar_click", aylis::prelude::instances::form_handler(FraPosicoes::btnFechar_click));
    ui.register_handler("fraPosicoes.btnNova_click", aylis::prelude::instances::form_handler(FraPosicoes::btnNova_click));
    ui.register_handler("fraPosicoes.tmrDesarmar_timer", aylis::prelude::instances::form_handler(FraPosicoes::tmrDesarmar_timer));
    ui.register_form_class("fraEventos", FraEventos::bind);
    ui.register_handler("fraEventos.fraEventos_resize", aylis::prelude::instances::form_handler(FraEventos::fraEventos_resize));
    ui.register_handler("fraEventos.btnVoltar_click", aylis::prelude::instances::form_handler(FraEventos::btnVoltar_click));
    ui.register_handler("fraEventos.segFiltro_change", aylis::prelude::instances::form_handler(FraEventos::segFiltro_change));
    ui.register_handler("fraEventos.drEventos_bind", aylis::prelude::instances::form_handler(FraEventos::drEventos_bind));
    ui.register_handler("fraEventos.crdEv_click", aylis::prelude::instances::form_handler(FraEventos::crdEv_click));
    ui.register_form_class("fraCamerasServ", FraCamerasServ::bind);
    ui.register_handler("fraCamerasServ.fraCamerasServ_resize", aylis::prelude::instances::form_handler(FraCamerasServ::fraCamerasServ_resize));
    ui.register_handler("fraCamerasServ.btnVoltar_click", aylis::prelude::instances::form_handler(FraCamerasServ::btnVoltar_click));
    ui.register_handler("fraCamerasServ.btnNova_click", aylis::prelude::instances::form_handler(FraCamerasServ::btnNova_click));
    ui.register_handler("fraCamerasServ.drCams_bind", aylis::prelude::instances::form_handler(FraCamerasServ::drCams_bind));
    ui.register_handler("fraCamerasServ.crdCam_click", aylis::prelude::instances::form_handler(FraCamerasServ::crdCam_click));
    ui.register_form_class("fraCameraServ", FraCameraServ::bind);
    ui.register_handler("fraCameraServ.fraCameraServ_resize", aylis::prelude::instances::form_handler(FraCameraServ::fraCameraServ_resize));
    ui.register_handler("fraCameraServ.btnVoltar_click", aylis::prelude::instances::form_handler(FraCameraServ::btnVoltar_click));
    ui.register_handler("fraCameraServ.btnSalvar_click", aylis::prelude::instances::form_handler(FraCameraServ::btnSalvar_click));
    ui.register_handler("fraCameraServ.btnProcurar_click", aylis::prelude::instances::form_handler(FraCameraServ::btnProcurar_click));
    ui.register_handler("fraCameraServ.drRotas_bind", aylis::prelude::instances::form_handler(FraCameraServ::drRotas_bind));
    ui.register_handler("fraCameraServ.btnRemoverRota_click", aylis::prelude::instances::form_handler(FraCameraServ::btnRemoverRota_click));
    ui.register_handler("fraCameraServ.edtRotaUrl_change", aylis::prelude::instances::form_handler(FraCameraServ::edtRotaUrl_change));
    ui.register_handler("fraCameraServ.edtRotaUsuario_change", aylis::prelude::instances::form_handler(FraCameraServ::edtRotaUsuario_change));
    ui.register_handler("fraCameraServ.edtRotaSenha_change", aylis::prelude::instances::form_handler(FraCameraServ::edtRotaSenha_change));
    ui.register_handler("fraCameraServ.edtRotaTransporte_change", aylis::prelude::instances::form_handler(FraCameraServ::edtRotaTransporte_change));
    ui.register_handler("fraCameraServ.btnNovaRota_click", aylis::prelude::instances::form_handler(FraCameraServ::btnNovaRota_click));
    ui.register_form_class("fraDeteccao", FraDeteccao::bind);
    ui.register_handler("fraDeteccao.btnVoltar_click", aylis::prelude::instances::form_handler(FraDeteccao::btnVoltar_click));
    ui.register_handler("fraDeteccao.cbCamera_change", aylis::prelude::instances::form_handler(FraDeteccao::cbCamera_change));
    ui.register_handler("fraDeteccao.btnAnalisar_click", aylis::prelude::instances::form_handler(FraDeteccao::btnAnalisar_click));
    ui.register_handler("fraDeteccao.tbLimiar_change", aylis::prelude::instances::form_handler(FraDeteccao::tbLimiar_change));
    ui.register_handler("fraDeteccao.tbCena_change", aylis::prelude::instances::form_handler(FraDeteccao::tbCena_change));
    ui.register_handler("fraDeteccao.tbDelta_change", aylis::prelude::instances::form_handler(FraDeteccao::tbDelta_change));
    ui.register_handler("fraDeteccao.segGrade_change", aylis::prelude::instances::form_handler(FraDeteccao::segGrade_change));
    ui.register_handler("fraDeteccao.segPasso_change", aylis::prelude::instances::form_handler(FraDeteccao::segPasso_change));
    ui.register_handler("fraDeteccao.btnAplicar_click", aylis::prelude::instances::form_handler(FraDeteccao::btnAplicar_click));
    ui.register_handler("fraDeteccao.pnlCurva_down", aylis::prelude::instances::form_handler(FraDeteccao::pnlCurva_down));
    ui.register_handler("fraDeteccao.pnlCaixa_down", aylis::prelude::instances::form_handler(FraDeteccao::pnlCaixa_down));
    ui.register_handler("fraDeteccao.pnlCaixa_up", aylis::prelude::instances::form_handler(FraDeteccao::pnlCaixa_up));
    ui.register_handler("fraDeteccao.pnlCaixa_move", aylis::prelude::instances::form_handler(FraDeteccao::pnlCaixa_move));
    ui.register_handler("fraDeteccao.btnZonas_click", aylis::prelude::instances::form_handler(FraDeteccao::btnZonas_click));
    ui.register_handler("fraDeteccao.btnLimparZonas_click", aylis::prelude::instances::form_handler(FraDeteccao::btnLimparZonas_click));
}
