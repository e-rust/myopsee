//! Os pedidos do app ao vmsserver, pelo HTTP do Aylis (proxy do sistema, https com os
//! certificados do sistema — o `system_roots` do projeto — e conexões reaproveitadas).

use aylis::prelude::HttpRequest;
use aylis::providers::net::http_blocking;
use myopsee::upstream::{MAX_ENCAMINHADO, Upstream};
use vms_core::http::Response;

/// Servidor fora do ar falha logo; a resposta grande numa rede lenta tem tempo de chegar.
const CONECTAR_MS: u32 = 8_000;
const TOTAL_MS: u32 = 120_000;

pub struct HttpAylis;

impl Upstream for HttpAylis {
    fn send(&self, method: &str, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<Response, String> {
        let mut p = HttpRequest::new(method, url);
        p.headers = headers.to_vec();
        p.body = body.to_vec();
        p.connect_timeout_ms = CONECTAR_MS;
        p.timeout_ms = TOTAL_MS;
        p.max_response_bytes = MAX_ENCAMINHADO as u64;
        // O servidor da rede de casa atende em http.
        p.allow_http = true;
        let r = http_blocking(p).map_err(|e| explicar(&e))?;
        let tipo = r.header("Content-Type").unwrap_or("").to_owned();
        let mut resp = Response::new(r.status, &tipo, r.body);
        resp.headers = r.headers.into_iter().filter(|(k, _)| !k.eq_ignore_ascii_case("Content-Type") && !k.eq_ignore_ascii_case("Content-Length")).collect();
        Ok(resp)
    }
}

/// O erro em palavras: parte dele vem do sistema ou da biblioteca, em inglês.
fn explicar(e: &str) -> String {
    let m = e.to_ascii_lowercase();
    let tem = |ps: &[&str]| ps.iter().any(|p| m.contains(p));
    let motivo = if tem(&["prazo esgotado"]) {
        "o servidor demorou demais para responder"
    } else if tem(&["host not found", "lookup address", "os error 11001"]) {
        "o nome do servidor nao foi encontrado"
    } else if tem(&["conectou no prazo", "refused", "connection failed", "unreachable", "os error 10061", "os error 10060", "os error 10051", "os error 10065"]) {
        "nao consegui conectar (o servidor esta desligado ou a porta esta errada?)"
    } else if tem(&["certificate", "tls"]) {
        "falha no certificado https do servidor"
    } else if tem(&["reset", "aborted", "closed", "os error 10054", "os error 10053"]) {
        "a conexao caiu"
    } else {
        return e.to_owned();
    };
    format!("{motivo} ({e})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// Um servidor de uma resposta só; devolve o endereço e o pedido que chegou.
    fn servidor(resposta: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let (mut tudo, mut b) = (Vec::new(), [0u8; 4096]);
            while !tudo.ends_with(b"corpo") && !(tudo.starts_with(b"GET") && tudo.ends_with(b"\r\n\r\n")) {
                let n = s.read(&mut b).unwrap();
                if n == 0 {
                    break;
                }
                tudo.extend_from_slice(&b[..n]);
            }
            s.write_all(resposta).unwrap();
            String::from_utf8_lossy(&tudo).into_owned()
        });
        (url, t)
    }

    #[test]
    fn leva_e_traz() {
        let (url, t) = servidor(b"HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nX-Vms-Next: 7\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");
        let r = HttpAylis.send("POST", &format!("{url}/api/x?a=1"), &[("Authorization".into(), "Basic abc".into())], b"corpo").unwrap();
        assert_eq!((r.status, r.content_type.as_str(), r.body.as_slice()), (404, "application/json", &b"{}"[..]), "o erro do servidor é resposta");
        assert!(r.headers.iter().any(|(k, v)| k.eq_ignore_ascii_case("X-Vms-Next") && v == "7"));
        let pedido = t.join().unwrap();
        assert!(pedido.starts_with("POST /api/x?a=1 HTTP/1.1") && pedido.to_ascii_lowercase().contains("authorization: basic abc"), "{pedido}");
    }

    #[test]
    fn erros_em_palavras() {
        let porta = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let e = HttpAylis.send("GET", &format!("http://127.0.0.1:{porta}/"), &[], b"").err().unwrap();
        assert!(e.starts_with("nao consegui conectar"), "{e}");
        let e = HttpAylis.send("GET", "http://nao-existe.invalid/", &[], b"").err().unwrap();
        assert!(e.starts_with("o nome do servidor nao foi encontrado"), "{e}");
    }
}
