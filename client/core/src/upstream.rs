//! Encaminhar um pedido da página para o vmsserver. Atrás de uma porta
//! (`Upstream`): o app usa o HTTP do Aylis (`client/rust/src/rede.rs`), o teste
//! usa o cliente HTTP do `vms-core` contra um servidor de verdade em 127.0.0.1.

use std::time::Duration;

use vms_core::http::Response;

pub const MAX_ENCAMINHADO: usize = 8 * 1024 * 1024;

pub trait Upstream: Send + Sync {
    /// (status, cabeçalhos, corpo). Err = nem chegou resposta.
    fn send(&self, method: &str, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<Response, String>;
}

/// O cliente do `vms-core` (só http://).
pub struct PlainHttp;

impl Upstream for PlainHttp {
    fn send(&self, method: &str, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<Response, String> {
        let h: Vec<(&str, &str)> = headers.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        vms_core::http::fetch(method, url, &h, body, Duration::from_secs(30)).map_err(|e| e.to_string())
    }
}
