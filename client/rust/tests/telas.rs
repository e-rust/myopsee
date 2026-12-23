//! As telas do app sem janela (`aylis::headless`), com um cadastro de mentira: a coluna
//! centrada na tela larga e os cliques dentro das linhas das listas.
//!
//! Um teste só abre o app: o cadastro vem do `MYOPSEE_DATA_DIR`, que é do processo inteiro.

use std::time::Duration;

use aylis::headless::Headless;
use aylis::prelude::*;
use myopsee_app::generated::principal::{Ir, navegar};

fn assentar(h: &mut Headless) {
    // As respostas do núcleo vêm de threads: um tempo de verdade para elas chegarem.
    for _ in 0..12 {
        std::thread::sleep(Duration::from_millis(25));
        h.advance(0.05);
    }
    h.settle();
}

fn ir(h: &mut Headless, para: Ir) {
    let form = h.form().unwrap();
    navegar(&mut h.ui, form, para);
    assentar(h);
}

fn achar(h: &Headless, caminho: &str) -> ComponentId {
    h.ui.find_path(caminho).unwrap_or_else(|| panic!("sem {caminho}"))
}

/// Clica em `peca` na linha `i` da lista, como o usuário.
fn clicar_na_linha(h: &mut Headless, lista: &str, i: usize, peca: &str) {
    let l = achar(h, lista);
    let id = VirtualList::part_named(&h.ui, l, i, peca).unwrap_or_else(|| panic!("sem {peca} na linha {i} de {lista}"));
    let r = h.ui.absolute_rect(id).unwrap();
    h.click_at(r.x + r.width / 2.0, r.y + r.height / 2.0);
    assentar(h);
}

fn despejar(ui: &Ui, id: ComponentId, nivel: usize, out: &mut String) {
    let r = ui.absolute_rect(id).unwrap_or_default();
    let v = ui.control(id).is_some_and(|c| c.visible());
    if !v {
        return;
    }
    out.push_str(&format!("{}{} {:.0} {:.0} {:.0} {:.0}\n", " ".repeat(nivel), ui.name(id).unwrap_or("-"), r.x, r.y, r.width, r.height));
    for &c in ui.children(id) {
        despejar(ui, c, nivel + 1, out);
    }
}

fn fotografar(h: &mut Headless, nome: &str) {
    // Para comparar duas versões: TELAS_DIR recebe a foto e a posição de cada controle.
    let Some(dir) = std::env::var_os("TELAS_DIR").map(std::path::PathBuf::from) else { return };
    for (w, a) in [(400.0, 800.0), (900.0, 700.0), (1600.0, 900.0)] {
        h.resize(w, a);
        assentar(h);
        h.leave();
        let mut s = String::new();
        despejar(&h.ui, h.form().unwrap(), 0, &mut s);
        std::fs::write(dir.join(format!("{nome}-{w}.txt")), s).unwrap();
        h.save_png(dir.join(format!("{nome}-{w}.png"))).unwrap();
    }
    h.resize(1600.0, 900.0);
    assentar(h);
}

fn visivel(h: &Headless, frame: &str) -> bool {
    h.ui.control(h.ui.find_path(&format!("frmPrincipal.{frame}")).unwrap()).unwrap().visible()
}

#[test]
fn listas_e_coluna() {
    let dir = std::env::temp_dir().join(format!("myopsee-telas-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cameras.json"), r#"[{"name":"Portao","url":"rtsp://127.0.0.1:9/a"},{"name":"Quintal","url":"rtsp://127.0.0.1:9/b","enabled":false}]"#).unwrap();
    std::fs::write(dir.join("servers.json"), r#"{"servers":[{"name":"Casa","user":"u","password":"p","routes":[{"url":"http://127.0.0.1:9"},{"url":"http://127.0.0.1:10","tailscale":true}]}]}"#).unwrap();
    // As preferências de antes do armazenamento do Aylis.
    std::fs::write(dir.join("myopsee-app.json"), r#"{"sempreAFrente":true}"#).unwrap();
    // SAFETY: o único teste que abre o app, antes de o app criar threads.
    unsafe { std::env::set_var("MYOPSEE_DATA_DIR", &dir) };

    let mut h = myopsee_app::app().unwrap().headless();
    h.resize(1600.0, 900.0);
    let form = h.form().unwrap();
    h.ui.fire(form, "on_show", &EventArgs::None);
    assentar(&mut h);
    assert_eq!(h.ui.get_prop(form, "topmost").unwrap(), PropValue::Bool(true), "a preferência antiga continua valendo");
    myopsee_app::estado::guardar_preferencia(&mut h.ui, "sempreAFrente", false.into());
    assert_eq!(myopsee_app::estado::preferencia(&h.ui, "sempreAFrente"), false, "a guardada de novo vence a antiga");
    fotografar(&mut h, "inicio");

    // As linhas: seção do servidor, o recado dele, seção do aparelho, as duas câmeras.
    clicar_na_linha(&mut h, "fraInicio.drLista", 3, "btnLado");
    assert!(visivel(&h, "frCamera"), "o editar da linha abre o cadastro da câmera");
    assert_eq!(h.ui.get_prop(achar(&h, "fraCamera.edtNome"), "text").unwrap(), PropValue::from("Portao"));
    fotografar(&mut h, "camera");

    ir(&mut h, Ir::Servidores);
    fotografar(&mut h, "servidores");
    clicar_na_linha(&mut h, "fraServidores.drLista", 0, "btnLado");
    assert!(visivel(&h, "frServidor"), "o editar da linha abre o cadastro do servidor");
    fotografar(&mut h, "servidor");
    // O remover da segunda rota: sobra uma linha.
    clicar_na_linha(&mut h, "fraServidor.drRotas", 1, "btnRemover");
    assert_eq!(VirtualList::visible(&h.ui, achar(&h, "fraServidor.drRotas")).len(), 1);

    ir(&mut h, Ir::Servidores);
    clicar_na_linha(&mut h, "fraServidores.drLista", 0, "crdItem");
    assert!(visivel(&h, "frCameras"), "o cartão do servidor abre as câmeras dele");
    fotografar(&mut h, "cameras");
    ir(&mut h, Ir::Parametros);
    fotografar(&mut h, "parametros");
    ir(&mut h, Ir::CamerasServ);
    fotografar(&mut h, "camerasserv");
    ir(&mut h, Ir::EditarCameraServ(None));
    fotografar(&mut h, "cameraserv");

    // Na tela larga, a coluna de 880 no meio.
    ir(&mut h, Ir::Inicio);
    for (nome, largura) in [("fraInicio.pnlTopo", 880.0), ("fraInicio.drLista", 856.0)] {
        let r = h.ui.absolute_rect(achar(&h, nome)).unwrap();
        assert_eq!((r.x, r.width), ((1600.0 - largura) / 2.0, largura), "{nome}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rotulo_do_dia() {
    assert_eq!(myopsee_app::texto::rotulo_dia("2026-11-09"), "seg, 09/11");
    assert_eq!(myopsee_app::texto::rotulo_dia("2024-02-29"), "qui, 29/02");
    assert!(myopsee_app::texto::rotulo_dia(&format!("{}", aylis::core::Date::today())).starts_with("hoje, "));
    assert_eq!(myopsee_app::texto::rotulo_dia("x"), "x");
}
