//! Os eventos da análise e o ensaio do detector de movimento.

use std::time::Instant;

use vms_core::http::{Request, Response};

use super::{ApiRouter, MS_PER_DAY};
use crate::analytics::probe::{probe_json, ProbeParams};
use crate::analytics::store::events_json;
use crate::analytics::{EventBox, EventKind};
use crate::config::{chave_zonas, set_setting};

fn num(req: &Request, k: &str, d: f64) -> f64 {
    req.param(k).trim().parse().unwrap_or(d)
}

impl ApiRouter {
    pub(super) fn events_route(&self, req: &Request) -> Response {
        let Some(cam) = self.known_camera(&req.param("camera")) else { return Response::error(404, "camera desconhecida") };
        let Some(ev) = self.d.events.as_ref().filter(|e| e.available()) else { return Response::error(503, "servidor sem analise de imagem") };
        let (from, to) = (req.param_i64("fromMs", 0), req.param_i64("toMs", 0));
        if from <= 0 || to <= from {
            return Response::error(400, "informe fromMs e toMs");
        }
        if to - from > 7 * MS_PER_DAY {
            return Response::error(400, "janela maior que 7 dias");
        }
        let k = req.param("kind");
        let kind = if k.trim().is_empty() {
            None
        } else {
            match EventKind::parse(&k) {
                Some(k) => Some(k),
                None => return Response::error(400, "kind invalido: use motion ou object"),
            }
        };
        let min = req.param_i64("minScorePct", 0) as f32 / 100.0;
        let lista = ev.query(&cam, from, to, &req.param("name").trim().to_lowercase(), kind, min, req.param_i64("limit", 0).max(0) as usize);
        Response::json(&events_json(&cam, from, to, &lista))
    }

    fn zonas_gravadas(&self, cam: &str) -> Vec<EventBox> {
        self.db().and_then(|db| db.query_string("SELECT value FROM setting WHERE key = ?", p![chave_zonas(cam)])).map(|v| EventBox::parse_lista(&v)).unwrap_or_default()
    }

    /// As zonas onde o movimento de uma câmera não conta.
    pub(super) fn zonas_get(&self, req: &Request) -> Response {
        let Some(cam) = self.known_camera(&req.param("camera")) else { return Response::error(404, "camera desconhecida") };
        let z = self.zonas_gravadas(&cam);
        Response::json(&serde_json::json!({ "camera": cam, "zones": z.iter().map(EventBox::to_json).collect::<Vec<_>>() }))
    }

    /// Grava as zonas de uma câmera (lista vazia apaga) e avisa a análise: vale na hora.
    pub(super) fn zonas_post(&self, req: &Request) -> Response {
        let Some(db) = self.db() else { return Response::error(503, "banco indisponivel") };
        let Some(o) = serde_json::from_slice::<serde_json::Value>(&req.body).ok().filter(|v| v.is_object()) else { return Response::error(400, "esperava um objeto JSON") };
        let Some(cam) = self.known_camera(o["camera"].as_str().unwrap_or("")) else { return Response::error(404, "camera desconhecida") };
        let Some(lista) = o["zones"].as_array() else { return Response::error(400, "informe zones: [{l,t,r,b}]") };
        let n = |z: &serde_json::Value, k: &str| z[k].as_f64().unwrap_or(0.0) as f32;
        let zonas: Vec<EventBox> = lista.iter().map(|z| EventBox::new(n(z, "l"), n(z, "t"), n(z, "r"), n(z, "b")).clamped()).filter(|z| !z.is_empty()).collect();
        let chave = chave_zonas(&cam);
        let r = if zonas.is_empty() {
            db.exec("DELETE FROM setting WHERE key = ?", p![chave]).map(|_| ())
        } else {
            set_setting(db, &chave, &EventBox::texto_lista(&zonas), self.d.clock.now_utc_ms())
        };
        if let Err(e) = r {
            return Response::error(500, &e.to_string());
        }
        let mut note = "gravado";
        if let Some(f) = self.on_analytics.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
            f();
            note = "ja esta valendo";
        }
        self.d.log.info("api", &format!("zonas ignoradas da camera {cam}: {}", zonas.len()));
        Response::json(&serde_json::json!({ "camera": cam, "saved": zonas.len(), "note": note }))
    }

    pub(super) fn motion_probe(&self, req: &Request) -> Response {
        let Some(cam) = self.known_camera(&req.param("camera")) else { return Response::error(404, "camera desconhecida") };
        let Some(probe) = &self.d.probe else { return Response::error(503, "servidor sem como decodificar video") };
        let (from, to) = (req.param_i64("fromMs", 0), req.param_i64("toMs", 0));
        if from <= 0 || to <= from {
            return Response::error(400, "informe fromMs e toMs");
        }
        let mut grid = num(req, "gridScale", 1.0);
        if grid <= 0.0 || grid > 1.0 {
            grid = 1.0;
        }
        let mut delta = req.param_i64("cellDelta", 0);
        if !(0..=255).contains(&delta) {
            delta = 0;
        }
        let p = ProbeParams {
            from_ms: from,
            to_ms: to,
            step_ms: req.param_i64("stepMs", 2000),
            threshold: num(req, "threshold", 0.006) as f32,
            scene: num(req, "sceneThreshold", 0.85) as f32,
            grid_scale: grid as f32,
            cell_delta: delta as i32,
            max_samples: req.param_i64("max", 0).max(0) as usize,
            grade_ms: req.param_i64("gradeMs", 0),
            // Sem `zones`, as gravadas da câmera; `zones=-`, nenhuma; senão, as que a
            // tela está experimentando (l,t,r,b;...).
            zonas: match req.param("zones").trim() {
                "" => self.zonas_gravadas(&cam),
                "-" => Vec::new(),
                z => EventBox::parse_lista(z),
            },
        };
        let t = Instant::now();
        let r = probe.run(&cam, &p);
        Response::json(&probe_json(&cam, &p, &r, t.elapsed().as_millis()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{local, router};
    use vms_core::http::Handler;

    #[test]
    fn sem_analise_responde_503() {
        let d = vms_core::testutil::TempDir::new("api-an");
        let (r, _db) = router("api-an", d.path(), &["cam"]);
        assert_eq!(r.handle(&local("GET", "/api/events?camera=cam&fromMs=1&toMs=2")).status, 503);
        assert_eq!(r.handle(&local("GET", "/api/motion/probe?camera=cam&fromMs=1&toMs=2")).status, 503);
        assert_eq!(r.handle(&local("GET", "/api/events?camera=x")).status, 404);
    }

    #[test]
    fn zonas_gravar_ler_apagar() {
        let d = vms_core::testutil::TempDir::new("api-zonas");
        let (r, db) = router("api-zonas", d.path(), &["Cam"]);
        let fired = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let f2 = fired.clone();
        r.on_analytics_mudou(move || f2.store(true, std::sync::atomic::Ordering::SeqCst));
        let vazio = r.handle(&local("GET", "/api/motion/zones?camera=cam")).json_value();
        assert_eq!(vazio["zones"].as_array().unwrap().len(), 0);
        let body = br#"{"camera":"cam","zones":[{"l":0.5,"t":0,"r":1.2,"b":0.25},{"l":0.3,"t":0.3,"r":0.3,"b":0.4}]}"#;
        let p = r.handle(&local("POST", "/api/motion/zones").with_body(body.to_vec())).json_value();
        assert_eq!(p["saved"], 1, "a vazia sai, a que passa da borda é cortada");
        assert!(fired.load(std::sync::atomic::Ordering::SeqCst));
        let g = r.handle(&local("GET", "/api/motion/zones?camera=CAM")).json_value();
        assert_eq!(g["zones"][0]["r"], 1.0);
        let cfg = crate::config::load_analytics(&crate::config::Settings::load(&db));
        assert_eq!(cfg.zonas_de("Cam").len(), 1);
        assert!(cfg.zonas_de("outra").is_empty());
        r.handle(&local("POST", "/api/motion/zones").with_body(br#"{"camera":"cam","zones":[]}"#.to_vec()));
        assert_eq!(db.query_i64("SELECT COUNT(*) FROM setting WHERE key LIKE 'analytics.zones.%'", vec![], -1), 0, "vazia apaga");
        assert_eq!(r.handle(&local("POST", "/api/motion/zones").with_body(br#"{"camera":"x","zones":[]}"#.to_vec())).status, 404);
        assert_eq!(r.handle(&local("DELETE", "/api/motion/zones")).status, 405);
    }
}
