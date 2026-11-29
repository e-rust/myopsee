//! O núcleo do Myopsee: as câmeras do próprio app ao vivo e as gravações dos
//! servidores cadastrados.
//!
//! O app conecta nas câmeras com a MESMA sessão do servidor (`vms-core`), uma
//! por vez, e publica num anel em memória que a tela lê por `/api/live`.
//! Gravações, eventos, miniaturas e ao vivo de servidor são do vmsserver: o app
//! encaminha (`app::App`).
//!
//! Quem desenha a tela não mora aqui: no Windows é o app Aylis (`client/rust`),
//! que chama o roteador direto, sem HTTP; no Android, o WebView pelo 127.0.0.1.

pub mod app;
pub mod cameras;
pub mod live;
pub mod servers;
pub mod upstream;
