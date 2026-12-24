//! Myopsee: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[path = "../generated/mod.rs"]
pub mod generated;
/// O decodificador de vídeo: FFmpeg no desktop, MediaCodec no Android.
pub mod decod;
pub mod exportar;
mod rede;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados.
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    generated::register(&mut app.ui);
    icones::registrar(&mut app.ui);
    Ok(app)
}

/// O tamanho real de um controle, depois do layout (largura, altura). O `width` e o
/// `height` do controle são os do projeto: com `align` (client, contents...) quem decide
/// o tamanho é o layout, e só o retângulo calculado diz quanto ele tem.
pub fn tamanho(ui: &aylis::prelude::Ui, id: aylis::prelude::ComponentId) -> (f32, f32) {
    ui.absolute_rect(id).map_or((0.0, 0.0), |r| (r.width, r.height))
}

// =====================================================================================
// Os ícones da interface: os mesmos <symbol> da página antiga (traço de 24 × 24).

pub mod icones {
    use aylis::prelude::Ui;

    /// (nome, traço, preenchimento). Retângulos e círculos viraram caminho.
    const ICONES: &[(&str, &str, &str)] = &[
        ("vms-serv", "M5 4h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM5 13h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2zM6.8 7.5h.4M6.8 16.5h.4", ""),
        ("vms-aparelho", "M8.5 2.5h7A2.5 2.5 0 0 1 18 5v14a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 6 19V5a2.5 2.5 0 0 1 2.5-2.5zM10.5 18.5h3", ""),
        ("vms-mov", "M14.3 12a2.3 2.3 0 1 1-4.6 0a2.3 2.3 0 1 1 4.6 0zM8.1 8.1a5.5 5.5 0 0 0 0 7.8M15.9 15.9a5.5 5.5 0 0 0 0-7.8M5.3 5.3a9.5 9.5 0 0 0 0 13.4M18.7 18.7a9.5 9.5 0 0 0 0-13.4", ""),
    ];

    pub fn registrar(ui: &mut Ui) {
        for (nome, traco, cheio) in ICONES {
            if let Err(e) = ui.register_icon_svg(nome, traco, cheio, 24.0) {
                eprintln!("ícone {nome}: {e}");
            }
        }
    }
}

// =====================================================================================
// O núcleo (`myopsee::app::App`) dentro do processo: a tela chama o roteador direto,
// sem HTTP. O que demora (encaminhar ao servidor, a sonda das rotas) vai numa thread e
// volta à tela por `post`.

pub mod nucleo {
    use std::sync::{Arc, OnceLock};

    use aylis::prelude::{ComponentId, Ui};
    use myopsee::app::{App, AppDeps};
    use vms_core::clock::{Clock, SystemClock};
    use vms_core::http::{Handler, Request, Response};
    use vms_core::log::{ConsoleLogger, SharedLogger};

    static APP: OnceLock<Arc<App>> = OnceLock::new();

    /// A pasta do cadastro (Documentos, como sempre; `MYOPSEE_DATA_DIR` troca).
    pub fn pasta() -> std::path::PathBuf {
        std::env::var_os("MYOPSEE_DATA_DIR")
            .map(std::path::PathBuf::from)
            .or_else(|| aylis::platform::known_folder(aylis::core::KnownFolder::Documents))
            .unwrap_or_else(|| ".".into())
    }

    /// O roteador do app, criado na primeira vez.
    pub fn app() -> &'static Arc<App> {
        APP.get_or_init(|| {
            let log: SharedLogger = if cfg!(debug_assertions) { Arc::new(ConsoleLogger) } else { vms_core::log::null() };
            let clock: Arc<dyn Clock> = Arc::new(SystemClock);
            let dir = pasta();
            log.info("main", &format!("cadastro em {}", dir.display()));
            App::new(AppDeps {
                dir,
                log: log.clone(),
                clock: clock.clone(),
                upstream: Arc::new(crate::rede::HttpAylis),
                starter: myopsee::live::default_starter(log, clock),
            })
        })
    }

    /// Fecha o ao vivo e as sessões de comando (sair).
    pub fn encerrar() {
        if let Some(a) = APP.get() {
            a.encerrar();
        }
    }

    /// Uma chamada ao roteador, na thread de quem chama.
    pub fn chamar(metodo: &str, uri: &str, corpo: Vec<u8>) -> Response {
        app().handle(&Request::new(metodo, uri).with_body(corpo))
    }

    /// A chamada numa thread; a resposta volta à tela, para o form `T` de `quem`.
    pub fn pedir<T: 'static>(ui: &Ui, quem: ComponentId, metodo: &str, uri: String, corpo: Vec<u8>, f: impl FnOnce(&mut T, &mut Ui, Response) + Send + 'static) {
        let poster = ui.poster();
        let metodo = metodo.to_owned();
        let _ = std::thread::Builder::new().name("pedido".into()).spawn(move || {
            let r = chamar(&metodo, &uri, corpo);
            poster.post(move |ui| {
                ui.with_form::<T>(quem, move |t, ui| f(t, ui, r));
            });
        });
    }

    /// Codifica um valor para a query.
    pub fn enc(s: &str) -> String {
        let mut o = String::new();
        for b in s.bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                o.push(b as char);
            } else {
                o.push_str(&format!("%{b:02X}"));
            }
        }
        o
    }

    /// O escopo na URL: com servidor, tudo vai para ele.
    pub fn api(caminho: &str, escopo: &str) -> String {
        if escopo.is_empty() {
            return caminho.to_owned();
        }
        format!("{caminho}{}server={}", if caminho.contains('?') { "&" } else { "?" }, enc(escopo))
    }

    /// O corpo de uma resposta, ou o erro com a mensagem certa: um 401 vem como
    /// `{"error": ...}` e a lista vazia mentiria que o servidor não tem nada.
    pub fn json_ou_erro(r: &Response) -> Result<serde_json::Value, (u16, String)> {
        let j = r.json_value();
        let erro = j.get("error").and_then(|e| e.as_str()).map(str::to_owned);
        if (200..300).contains(&r.status) && erro.is_none() {
            return Ok(j);
        }
        let mut m = erro.unwrap_or_else(|| format!("erro {}", r.status));
        if r.status == 401 || r.status == 403 {
            m = "o servidor recusou o usuário ou a senha".into();
        }
        Err((r.status, m))
    }
}

// =====================================================================================
// O que as telas dividem: os servidores cadastrados, o cadastro do aparelho, o escopo
// em uso e as preferências que a página guardava no localStorage.

pub mod estado {
    use std::cell::RefCell;

    use aylis::core::storage;
    use aylis::prelude::Ui;
    use serde_json::Value;

    /// Um dia gravado.
    #[derive(Clone, Debug, Default)]
    pub struct Dia {
        pub dia: String,
        pub inicio_ms: i64,
        pub fim_ms: i64,
    }

    #[derive(Default)]
    pub struct Estado {
        /// Qual servidor está valendo; vazio = as câmeras deste aparelho.
        pub serv_atual: String,
        pub servidores: Vec<Value>,
        /// O cadastro do aparelho (`None`: sem cadastro).
        pub config: Option<Vec<Value>>,
        pub cam_atual: String,
    }

    thread_local! {
        static ESTADO: RefCell<Estado> = RefCell::new(Estado::default());
    }

    pub fn com<R>(f: impl FnOnce(&mut Estado) -> R) -> R {
        ESTADO.with(|e| f(&mut e.borrow_mut()))
    }

    pub fn serv_atual() -> String {
        com(|e| e.serv_atual.clone())
    }

    pub fn com_servidor() -> bool {
        com(|e| !e.serv_atual.is_empty())
    }

    /// O endereço de uma câmera do aparelho, do cadastro em memória.
    pub fn url_da_camera(nome: &str) -> String {
        com(|e| {
            e.config
                .as_ref()
                .and_then(|c| c.iter().find(|x| x["name"].as_str() == Some(nome)))
                .and_then(|x| x["url"].as_str())
                .unwrap_or("")
                .to_owned()
        })
    }

    /// Lê os servidores e o cadastro do aparelho (as rotas do próprio app).
    pub fn recarregar() {
        let s = crate::nucleo::chamar("GET", "/api/app/servers", Vec::new());
        let servidores = s.json_value().get("servers").and_then(Value::as_array).cloned().unwrap_or_default();
        let c = crate::nucleo::chamar("GET", "/api/app/cameras", Vec::new());
        let config = (c.status == 200).then(|| {
            let j = c.json_value();
            j.as_array().cloned().or_else(|| j.get("cameras").and_then(Value::as_array).cloned()).unwrap_or_default()
        });
        com(|e| {
            e.servidores = servidores;
            e.config = config;
        });
    }

    // -------------------------------------------------------------- preferências

    /// Uma preferência do app, no armazenamento do Aylis; a de antes dele vem do
    /// `myopsee-app.json`, até ser guardada de novo.
    pub fn preferencia(ui: &Ui, chave: &str) -> Value {
        let ler = |t: String| serde_json::from_str::<Value>(&t).ok();
        storage::get(ui, chave)
            .and_then(ler)
            .or_else(|| std::fs::read_to_string(crate::nucleo::pasta().join("myopsee-app.json")).ok().and_then(ler)?.get(chave).cloned())
            .unwrap_or(Value::Null)
    }

    pub fn guardar_preferencia(ui: &mut Ui, chave: &str, valor: Value) {
        let _ = storage::set(ui, chave, &valor.to_string());
    }
}

// =====================================================================================
// Textos: hora local, duração, bytes, o rótulo do dia.

pub mod texto {
    use aylis::core::Date;
    use vms_core::clock::{local_from_utc_ms, local_offset_ms, unix_ms};

    pub fn agora_ms() -> i64 {
        unix_ms()
    }

    pub fn hhmmss(ms: i64) -> String {
        let d = local_from_utc_ms(ms);
        format!("{:02}:{:02}:{:02}", d.hour, d.minute, d.second)
    }

    pub fn hhmm(ms: i64) -> String {
        let d = local_from_utc_ms(ms);
        format!("{:02}:{:02}", d.hour, d.minute)
    }

    pub fn duracao(ms: i64) -> String {
        let m = (ms as f64 / 60000.0).round() as i64;
        if m < 60 { format!("{m}min") } else { format!("{}h {}min", m / 60, m % 60) }
    }

    pub fn bytes(n: f64) -> String {
        if n > 1e9 {
            format!("{:.1} GB", n / 1e9)
        } else if n > 1e6 {
            format!("{:.0} MB", n / 1e6)
        } else {
            format!("{:.0} kB", n / 1e3)
        }
    }

    /// A meia-noite local do dia de `ms`, em ms UTC.
    pub fn meia_noite(ms: i64) -> i64 {
        let off = local_offset_ms(ms);
        let local = ms + off;
        let dia = local.div_euclid(86_400_000) * 86_400_000;
        dia - local_offset_ms(dia - off)
    }

    /// "hoje, 10/11" ou "seg, 09/11", de um "2026-11-09".
    pub fn rotulo_dia(dia: &str) -> String {
        const SEMANA: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
        let Some(d) = Date::parse_iso(dia) else { return dia.to_owned() };
        // 1970-01-01 foi uma quinta-feira.
        let semana = SEMANA[(d.to_days() + 4).rem_euclid(7) as usize];
        format!("{}, {:02}/{:02}", if d == Date::today() { "hoje" } else { semana }, d.day(), d.month())
    }
}

/// Põe uma propriedade na peça `peca` (do modelo, pelo acesso tipado) da linha `i` da lista.
pub fn por_na_linha(ui: &mut aylis::prelude::Ui, lista: aylis::prelude::ComponentId, i: usize, peca: aylis::prelude::ComponentId, prop: &str, valor: impl Into<aylis::prelude::PropValue>) {
    if let Some(id) = aylis::prelude::VirtualList::part(ui, lista, i, peca) {
        let _ = ui.set_prop(id, prop, valor.into());
    }
}

/// A coluna dos menus na tela larga (o `max_width` dos forms): até 880 px, no meio.
pub const COLUNA: f32 = 880.0;

// =====================================================================================
// O player: busca fragmentos .vms pelo roteador, decodifica com o FFmpeg e entrega os
// quadros à tela no ritmo do relógio. A mesma lógica do player.js:
//
//   tempoDeApresentação = (sample.wallMs - baseMs) / velocidade
//
// O relógio é o do sistema, e o áudio (G.711) é agendado contra ele. Ao vivo, atraso
// acima de 1,5 s puxa a âncora para o mais novo.

pub mod motor {
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use aylis::media::{AudioPlayer, AudioSource};
    use aylis::prelude::Image;
    use crate::decod::{self, Decodificador, Falha};
    use vms_core::emenda::Emenda;
    use vms_core::media::{AudioCodec, VideoCodec};
    use vms_core::vms::{Header, VmsReader};

    const ALVO_BUFFER_MS: i64 = 6000;
    const MAX_DESVIO_MS: i64 = 60000;
    const ATRASO_MAX_AO_VIVO_MS: i64 = 1500;
    const MAX_GAP_AUDIO_MS: i64 = 500;

    /// O que o player conta à tela.
    pub enum Evento {
        /// Um quadro para mostrar, e o instante dele.
        Quadro { imagem: Image, largura: u32, altura: u32, ms: i64 },
        Aviso(String),
        Erro(String),
        Codec(String),
        SemSinal(String),
        Reancorado(i64),
    }

    pub type Entrega = Arc<dyn Fn(Evento) + Send + Sync>;

    #[derive(Clone, Copy)]
    struct Ctl {
        tocando: bool,
        velocidade: f64,
        mudo: bool,
        parar: bool,
        /// Pediu para retomar: a âncora vai para onde parou.
        reancorar: bool,
    }

    struct Comum {
        ctl: Mutex<Ctl>,
        mudou: Condvar,
        parar: AtomicBool,
    }

    /// Uma sessão de reprodução (uma câmera, ao vivo ou a partir de um instante). Saltar é
    /// abrir outra; soltar esta para tudo.
    pub struct Tocador {
        comum: Arc<Comum>,
        pub ao_vivo: bool,
    }

    impl Drop for Tocador {
        fn drop(&mut self) {
            self.comum.parar.store(true, Ordering::SeqCst);
            if let Ok(mut c) = self.comum.ctl.lock() {
                c.parar = true;
            }
            self.comum.mudou.notify_all();
        }
    }

    impl Tocador {
        pub fn ao_vivo(camera: &str, escopo: &str, velocidade: f64, mudo: bool, entrega: Entrega) -> Tocador {
            Self::abrir(camera, escopo, None, velocidade, mudo, entrega)
        }

        pub fn gravacao(camera: &str, escopo: &str, ms: i64, velocidade: f64, mudo: bool, entrega: Entrega) -> Tocador {
            Self::abrir(camera, escopo, Some(ms), velocidade, mudo, entrega)
        }

        fn abrir(camera: &str, escopo: &str, ms: Option<i64>, velocidade: f64, mudo: bool, entrega: Entrega) -> Tocador {
            let comum = Arc::new(Comum {
                ctl: Mutex::new(Ctl { tocando: true, velocidade, mudo, parar: false, reancorar: false }),
                mudou: Condvar::new(),
                parar: AtomicBool::new(false),
            });
            let (tx, rx) = sync_channel::<Pedaco>(2);
            let (c1, c2) = (comum.clone(), comum.clone());
            let (cam, esc) = (camera.to_owned(), escopo.to_owned());
            let e1 = entrega.clone();
            let _ = std::thread::Builder::new().name("player-rede".into()).spawn(move || buscar(c1, cam, esc, ms, tx, e1));
            let _ = std::thread::Builder::new().name("player".into()).spawn(move || tocar(c2, ms, rx, entrega));
            Tocador { comum, ao_vivo: ms.is_none() }
        }

        fn mexer(&self, f: impl FnOnce(&mut Ctl)) {
            if let Ok(mut c) = self.comum.ctl.lock() {
                f(&mut c);
            }
            self.comum.mudou.notify_all();
        }

        pub fn tocando(&self) -> bool {
            self.comum.ctl.lock().map(|c| c.tocando).unwrap_or(false)
        }

        pub fn pausar(&self) {
            self.mexer(|c| c.tocando = false);
        }

        pub fn retomar(&self) {
            self.mexer(|c| {
                if !c.tocando {
                    c.tocando = true;
                    c.reancorar = true;
                }
            });
        }

        pub fn set_velocidade(&self, v: f64) {
            self.mexer(|c| {
                c.velocidade = v;
                c.reancorar = true;
            });
        }

        pub fn set_mudo(&self, m: bool) {
            self.mexer(|c| c.mudo = m);
        }
    }

    // ------------------------------------------------------------------ a rede

    enum Pedaco {
        Fragmento { bytes: Vec<u8>, descontinuidade: bool },
        Fim,
    }

    fn buscar(comum: Arc<Comum>, camera: String, escopo: String, ms: Option<i64>, tx: SyncSender<Pedaco>, entrega: Entrega) {
        let mut cursor = String::new();
        let mut cursor_live = "0".to_owned();
        let mut sem_sinal = false;
        while !comum.parar.load(Ordering::SeqCst) {
            let uri = match ms {
                None => format!("/api/live?camera={}&cursor={}", crate::nucleo::enc(&camera), crate::nucleo::enc(&cursor_live)),
                Some(ms) if cursor.is_empty() => format!("/api/media?camera={}&fromMs={ms}", crate::nucleo::enc(&camera)),
                Some(_) => format!("/api/media?camera={}&cursor={}", crate::nucleo::enc(&camera), crate::nucleo::enc(&cursor)),
            };
            let r = crate::nucleo::chamar("GET", &crate::nucleo::api(&uri, &escopo), Vec::new());
            if comum.parar.load(Ordering::SeqCst) {
                return;
            }
            let cur = r.header("X-Vms-Cursor").map(str::to_owned);
            let descontinuidade = r.header("X-Vms-Discontinuity") == Some("1");
            if ms.is_none() {
                if let Some(c) = cur {
                    cursor_live = c;
                }
                if r.status == 204 {
                    // A câmera não está publicando: o que estiver na tela é passado.
                    if r.header("X-Vms-Live") == Some("0") && !sem_sinal {
                        sem_sinal = true;
                        entrega(Evento::SemSinal("camera fora do ar".into()));
                    }
                    std::thread::sleep(Duration::from_millis(500));
                    continue;
                }
                if !(200..300).contains(&r.status) {
                    entrega(Evento::Erro(format!("live {}", r.status)));
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
                sem_sinal = false;
            } else {
                if !(200..300).contains(&r.status) {
                    entrega(Evento::Erro(format!("media {}", r.status)));
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
                cursor = cur.unwrap_or_default();
                if r.body.is_empty() {
                    let _ = tx.send(Pedaco::Fim);
                    return;
                }
            }
            if r.body.is_empty() {
                continue;
            }
            if tx.send(Pedaco::Fragmento { bytes: r.body, descontinuidade }).is_err() {
                return;
            }
            if ms.is_some() && cursor.is_empty() {
                let _ = tx.send(Pedaco::Fim);
                return;
            }
        }
    }

    // ------------------------------------------------------------- os samples

    #[derive(Clone)]
    struct Sample {
        video: bool,
        keyframe: bool,
        wall_ms: i64,
        dados: Vec<u8>,
    }

    /// Os samples de um fragmento, com o relógio de parede de cada um (a mesma regra do
    /// vmsreader.js: âncora da trilha + (pts - primeiro pts) / escala, por bloco).
    fn ler(bytes: Vec<u8>) -> Option<(Header, Vec<Sample>)> {
        let mut r = VmsReader::from_bytes(bytes);
        if !r.read_header() {
            return None;
        }
        let h = r.header().clone();
        let escalas = [if h.video.timescale > 0 { h.video.timescale } else { 1000 } as f64, {
            let a = &h.audio;
            (if a.timescale > 0 { a.timescale } else if a.sample_rate > 0 { a.sample_rate } else { 1000 }) as f64
        }];
        let mut fora = Vec::new();
        while let Some(b) = r.read_next_block() {
            let ancoras = [if b.video_anchor_ms != 0 { b.video_anchor_ms } else { b.start_unix_ms }, if b.audio_anchor_ms != 0 { b.audio_anchor_ms } else { b.start_unix_ms }];
            let mut primeiro: [Option<i64>; 2] = [None, None];
            for s in &b.samples {
                let t = s.track_id as usize;
                if t > 1 {
                    continue;
                }
                let p0 = *primeiro[t].get_or_insert(s.pts);
                let wall = ancoras[t] + (((s.pts - p0) as f64) * 1000.0 / escalas[t]).round() as i64;
                let Some(d) = b.sample_data(s) else { continue };
                fora.push(Sample { video: t == 0, keyframe: s.is_video_keyframe(), wall_ms: wall, dados: d.to_vec() });
            }
        }
        Some((h, fora))
    }

    fn nome_codec(h: &Header) -> String {
        let v = match h.video.codec {
            VideoCodec::H264 => "h264",
            VideoCodec::H265 => "hevc",
            VideoCodec::Mjpeg => "mjpeg",
            VideoCodec::None => "-",
        };
        format!("{v} {}x{}", h.video.width, h.video.height)
    }

    // ---------------------------------------------------------------- o áudio

    /// A fila de PCM que o dispositivo lê. Vazia, toca silêncio.
    struct FilaAudio {
        fila: Arc<Mutex<VecDeque<f32>>>,
        taxa: u32,
    }

    impl AudioSource for FilaAudio {
        fn sample_rate(&self) -> u32 {
            self.taxa
        }
        fn channels(&self) -> u16 {
            1
        }
        fn read(&mut self, out: &mut Vec<f32>) -> bool {
            let n = (self.taxa / 50) as usize;
            if let Ok(mut f) = self.fila.lock() {
                let k = f.len().min(n);
                out.extend(f.drain(..k));
                out.extend(std::iter::repeat_n(0.0, n - k));
            }
            true
        }
        fn seek(&mut self, _seconds: f64) {}
    }

    struct Audio {
        _player: AudioPlayer,
        fila: Arc<Mutex<VecDeque<f32>>>,
        ultimo_ms: i64,
    }

    fn g711(dados: &[u8], u: bool) -> Vec<f32> {
        dados
            .iter()
            .map(|&b| if u { vms_core::g711::ulaw_to_linear(b) } else { vms_core::g711::alaw_to_linear(b) } as f32 / 32768.0)
            .collect()
    }

    // ------------------------------------------------------------- a reprodução

    /// Quantas falhas seguidas (a menos de 2 s uma da outra) antes de desistir do fluxo.
    const MAX_RECUPERACOES: u32 = 3;
    /// Samples seguidos sem quadro nenhum: o decodificador não está entregando.
    const MAX_SEM_QUADRO: u32 = 30;
    /// A partir desta velocidade, a gravação toca só os keyframes.
    const VEL_SO_CHAVES: f64 = 8.0;
    /// Sem nenhum quadro na tela há este tempo, o atrasado aparece mesmo assim.
    const MAX_SEM_EXIBIR_MS: u64 = 250;
    /// Atrasado mais que isto, o relógio recomeça no quadro.
    const MAX_ATRASO_MS: u64 = 1000;

    /// Erro de decodificação não é o fim da reprodução (a regra do player.js): a
    /// primeira falha costuma ser trecho gravado com defeito, e reabrir do próximo
    /// keyframe pula o GOP ruim; da segunda na sessão em diante o suspeito é o MOTOR, e
    /// vai-se para o software; falha que se repete depressa é o fluxo inteiro, e aí se
    /// desiste DIZENDO por quê.
    struct Recuperacao {
        na_sessao: u32,
        rajada: u32,
        ultima: Option<Instant>,
    }

    impl Recuperacao {
        fn nova() -> Recuperacao {
            Recuperacao { na_sessao: 0, rajada: 0, ultima: None }
        }

        /// Reabre o decodificador depois de uma falha (ou devolve `None`, desistindo).
        fn falhou(&mut self, f: Falha, h: &Header, atual: bool, entrega: &Entrega) -> Option<Box<dyn Decodificador>> {
            let agora = Instant::now();
            self.rajada = if self.ultima.is_some_and(|t| agora - t < Duration::from_secs(2)) { self.rajada + 1 } else { 1 };
            self.ultima = Some(agora);
            self.na_sessao += 1;
            let v = &h.video;
            if self.rajada > MAX_RECUPERACOES {
                entrega(Evento::Erro(format!(
                    "este aparelho não decodificou {}{}. Uma resolução menor nesta câmera resolve.  [{}]",
                    nome_codec(h),
                    if atual { ", nem em software" } else { "" },
                    f.texto()
                )));
                return None;
            }
            let software = !atual && decod::tem_software() && (self.na_sessao >= 2 || matches!(f, Falha::Motor(_)));
            let software = if software {
                // Anotado: as próximas aberturas deste formato já começam no software.
                decod::marcar_software(v);
                entrega(Evento::Aviso("o decodificador de hardware recusou; tentando em software".into()));
                true
            } else {
                entrega(Evento::Aviso("trecho ilegível; seguindo do próximo keyframe".into()));
                atual
            };
            match decod::abrir(v, software) {
                Ok(d) => Some(d),
                // Sem software para este formato: segue no hardware e deixa a contagem
                // levar ao recado final, que é melhor que uma tela muda.
                Err(_) if software => decod::abrir(v, false).ok(),
                Err(e) => {
                    entrega(Evento::Erro(e));
                    None
                }
            }
        }
    }

    fn tocar(comum: Arc<Comum>, ms_inicial: Option<i64>, rx: Receiver<Pedaco>, entrega: Entrega) {
        let ao_vivo = ms_inicial.is_none();
        let mut header: Option<Header> = None;
        let mut dec: Option<Box<dyn Decodificador>> = None;
        // Quadro que falta não deixa a tela cinza: os seguintes se apoiam na última imagem.
        let mut emenda: Option<Emenda> = None;
        let mut rec = Recuperacao::nova();
        let mut sem_quadro = 0u32;
        let mut esperando_chave = true;
        let mut pend: VecDeque<Sample> = VecDeque::new();
        // O vídeo desde o último keyframe, para o decodificador de software recomeçar dele
        // quando o hardware recusa (sem isto, a tela esperava o keyframe seguinte: ~4 s na
        // câmera Isis).
        let mut gop: Vec<Sample> = Vec::new();
        let mut fim = false;
        // O relógio.
        let mut base_ms = ms_inicial.unwrap_or(0);
        let mut base_inst = Instant::now();
        let mut ultimo_ms = base_ms;
        let mut exibido_ms = 0i64;
        let mut exibido_inst = Instant::now();
        // Na gravação rápida (8x, 16x), só os keyframes vão ao decodificador.
        let mut so_chaves = false;
        let mut ancorado = false;
        let mut audio: Option<Audio> = None;

        loop {
            if comum.parar.load(Ordering::SeqCst) {
                return;
            }
            // Mais fragmentos: sem esperar quando há o que tocar; esperando quando não há.
            loop {
                let resto = pend.back().map_or(0, |s| s.wall_ms - ultimo_ms);
                if fim || (!pend.is_empty() && resto >= ALVO_BUFFER_MS && !ao_vivo) {
                    break;
                }
                let p = if pend.is_empty() {
                    match rx.recv_timeout(Duration::from_millis(200)) {
                        Ok(p) => p,
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => break,
                        Err(_) => return,
                    }
                } else {
                    match rx.try_recv() {
                        Ok(p) => p,
                        Err(TryRecvError::Empty) => break,
                        Err(_) => {
                            fim = true;
                            break;
                        }
                    }
                };
                match p {
                    Pedaco::Fim => fim = true,
                    Pedaco::Fragmento { bytes, descontinuidade } => {
                        let Some((h, samples)) = ler(bytes) else {
                            entrega(Evento::Erro("fragmento ilegível".into()));
                            continue;
                        };
                        // Arquivo novo pode trocar de resolução e até de codec: decodificador novo.
                        if header.is_none() || (descontinuidade && header.as_ref().is_some_and(|x| x.video != h.video)) {
                            dec = match decod::abrir(&h.video, false) {
                                Ok(d) => Some(d),
                                Err(e) => {
                                    entrega(Evento::Erro(format!("{}: {e}", nome_codec(&h))));
                                    None
                                }
                            };
                            emenda = Some(Emenda::nova(h.video.codec, &h.video.extradata));
                            esperando_chave = true;
                            rec = Recuperacao::nova();
                            sem_quadro = 0;
                            let sw = if dec.as_ref().is_some_and(|d| d.software()) { " (sw)" } else { "" };
                            entrega(Evento::Codec(format!("{}{sw}", nome_codec(&h))));
                            header = Some(h);
                        }
                        pend.extend(samples);
                        // Os do fragmento vêm bloco a bloco: em ordem de parede.
                        pend.make_contiguous().sort_by_key(|s| s.wall_ms);
                    }
                }
            }
            if pend.is_empty() {
                if fim {
                    return;
                }
                continue;
            }
            let ctl = comum.ctl.lock().map(|c| *c).unwrap_or(Ctl { tocando: false, velocidade: 1.0, mudo: true, parar: true, reancorar: false });
            if ctl.parar {
                return;
            }
            if !ctl.tocando {
                if let Ok(g) = comum.ctl.lock() {
                    let _ = comum.mudou.wait_timeout(g, Duration::from_millis(250));
                }
                continue;
            }
            if ctl.reancorar {
                if let Ok(mut c) = comum.ctl.lock() {
                    c.reancorar = false;
                }
                base_ms = ultimo_ms;
                base_inst = Instant::now();
            }
            // A âncora nasce no primeiro sample: ao vivo, nele; na gravação, no pedido,
            // a não ser que o que chegou esteja longe demais dele.
            if !ancorado {
                ancorado = true;
                let primeiro = pend.front().map_or(base_ms, |s| s.wall_ms);
                if ao_vivo {
                    base_ms = primeiro;
                } else if (primeiro - base_ms).abs() > MAX_DESVIO_MS {
                    base_ms = primeiro;
                    entrega(Evento::Reancorado(primeiro));
                }
                base_inst = Instant::now();
                ultimo_ms = base_ms;
            }
            // Ao vivo não se assiste atrasado.
            if ao_vivo {
                if let Some(novo) = pend.iter().rev().find(|s| s.video).map(|s| s.wall_ms) {
                    if novo - ultimo_ms >= ATRASO_MAX_AO_VIVO_MS {
                        base_ms = novo;
                        base_inst = Instant::now();
                    }
                }
            }
            let Some(s) = pend.pop_front() else { continue };
            let vel = ctl.velocidade.max(0.01);
            let devido = base_inst + Duration::from_secs_f64(((s.wall_ms - base_ms).max(0) as f64) / 1000.0 / vel);
            let agora = Instant::now();
            if s.video {
                // A 8x e 16x nenhum decodificador dá conta de todos os quadros (16x de um
                // HEVC 1440p a 25 q/s são 400 q/s; o PC fazia uns 275, o celular bem menos):
                // só os keyframes, um a cada um ou dois segundos de vídeo, como o avanço
                // rápido dos DVRs. Ao voltar para baixo, os quadros comuns recomeçam no
                // keyframe seguinte.
                let rapido = !ao_vivo && vel >= VEL_SO_CHAVES;
                if rapido != so_chaves {
                    so_chaves = rapido;
                    if !rapido {
                        esperando_chave = true;
                    }
                }
                if so_chaves && !s.keyframe {
                    continue;
                }
                let Some(d) = dec.as_mut() else { continue };
                if esperando_chave {
                    if !s.keyframe {
                        continue;
                    }
                    esperando_chave = false;
                }
                // Só no hardware: no software não há para onde trocar.
                if s.keyframe || d.software() {
                    gop.clear();
                }
                if !d.software() {
                    gop.push(s.clone());
                }
                let dados = match emenda.as_mut() {
                    Some(e) => e.passar(&s.dados),
                    None => std::borrow::Cow::Borrowed(s.dados.as_slice()),
                };
                let falha = match d.alimentar(&dados, s.wall_ms) {
                    Ok(Some(q)) => {
                        sem_quadro = 0;
                        Ok(q)
                    }
                    Ok(None) => {
                        sem_quadro += 1;
                        if sem_quadro <= MAX_SEM_QUADRO {
                            continue;
                        }
                        Err(Falha::Trecho(format!("{MAX_SEM_QUADRO} amostras sem nenhum quadro")))
                    }
                    Err(f) => Err(f),
                };
                let q = match falha {
                    Ok(q) => q,
                    Err(f) => {
                        sem_quadro = 0;
                        esperando_chave = true;
                        let atual = d.software();
                        dec = header.as_ref().and_then(|h| rec.falhou(f, h, atual, &entrega));
                        if let (Some(d), Some(h)) = (&dec, &header) {
                            let sw = if d.software() { " (sw)" } else { "" };
                            entrega(Evento::Codec(format!("{}{sw}", nome_codec(h))));
                            // Do hardware para o software: o mesmo GOP de novo, já (os quadros
                            // vencidos são decodificados e não aparecem). Só nessa troca: GOP
                            // estragado repetido no mesmo motor falharia de novo.
                            if !atual && d.software() {
                                for x in gop.drain(..).rev() {
                                    pend.push_front(x);
                                }
                            }
                        }
                        gop.clear();
                        continue;
                    }
                };
                // O instante é o do QUADRO (o MediaCodec devolve com atraso), e não o do
                // sample que acabou de entrar.
                let devido = base_inst + Duration::from_secs_f64(((q.ms - base_ms).max(0) as f64) / 1000.0 / vel);
                // O relógio não anda para trás: trecho repetido na virada de bloco não volta.
                if exibido_ms != 0 && q.ms <= exibido_ms {
                    continue;
                }
                // Atrasado e com outro quadro já vencido logo atrás: este não aparece.
                let proximo_vencido = pend.iter().find(|x| x.video && (x.keyframe || !so_chaves)).is_some_and(|x| base_inst + Duration::from_secs_f64(((x.wall_ms - base_ms).max(0) as f64) / 1000.0 / vel) <= agora);
                // Mas não para sempre: quando o decodificador não acompanha a velocidade,
                // todo quadro chega atrasado com outro vencido atrás, e a tela ficava sem
                // nenhum (o 8x e o 16x pareciam parados).
                let sem_exibir = exibido_inst.elapsed() >= Duration::from_millis(MAX_SEM_EXIBIR_MS);
                if devido < agora && proximo_vencido && !sem_exibir {
                    ultimo_ms = q.ms;
                    continue;
                }
                // Muito para trás: o relógio recomeça neste quadro, em vez de perseguir o
                // atraso descartando tudo.
                if agora.saturating_duration_since(devido) > Duration::from_millis(MAX_ATRASO_MS) {
                    base_ms = q.ms;
                    base_inst = agora;
                }
                if devido > agora {
                    esperar(&comum, devido - agora);
                    if comum.parar.load(Ordering::SeqCst) {
                        return;
                    }
                }
                ultimo_ms = q.ms;
                exibido_ms = q.ms;
                exibido_inst = Instant::now();
                let (w, h) = (q.largura, q.altura);
                entrega(Evento::Quadro { imagem: Image::bgra(w, h, q.bgra), largura: w, altura: h, ms: q.ms });
            } else {
                let a = header.as_ref().map(|h| h.audio.clone()).unwrap_or_default();
                let u = match a.codec {
                    AudioCodec::G711U => true,
                    AudioCodec::G711A => false,
                    _ => continue,
                };
                // Mudo, ou fora de 1x (o original não esticava o som): não toca.
                if ctl.mudo || (vel - 1.0).abs() > 0.01 {
                    audio = None;
                    continue;
                }
                if devido > agora + Duration::from_millis(1000) {
                    esperar(&comum, devido - agora - Duration::from_millis(1000));
                }
                if audio.is_none() {
                    let fila = Arc::new(Mutex::new(VecDeque::new()));
                    let taxa = if a.sample_rate > 0 { a.sample_rate } else { 8000 };
                    match AudioPlayer::start(Box::new(FilaAudio { fila: fila.clone(), taxa }), None) {
                        Ok(p) => {
                            p.play();
                            audio = Some(Audio { _player: p, fila, ultimo_ms: 0 });
                        }
                        Err(e) => {
                            entrega(Evento::Aviso(format!("sem saída de áudio: {e}")));
                            if let Ok(mut c) = comum.ctl.lock() {
                                c.mudo = true;
                            }
                            continue;
                        }
                    }
                }
                if let Some(au) = audio.as_mut() {
                    let pcm = g711(&s.dados, u);
                    if let Ok(mut f) = au.fila.lock() {
                        // Buraco de gravação recomeça a emenda, em vez de empilhar atraso.
                        if (s.wall_ms - au.ultimo_ms).abs() > MAX_GAP_AUDIO_MS || f.len() > 8000 {
                            f.clear();
                        }
                        f.extend(pcm.iter().copied());
                    }
                    au.ultimo_ms = s.wall_ms + (1000 * pcm.len() as i64) / 8000;
                }
            }
        }
    }

    /// Dorme até `d`, acordando se mandarem parar, pausar ou trocar a velocidade.
    fn esperar(comum: &Comum, d: Duration) {
        if let Ok(g) = comum.ctl.lock() {
            let _ = comum.mudou.wait_timeout(g, d);
        }
    }
}

// =====================================================================================
// A fala: o microfone deste computador no alto-falante da câmera. Daqui sai o PCM de 16
// bits, 8 kHz, mono, um POST de cada vez (a conversão para A-law e o ritmo ficam com
// quem fala com a câmera).

pub mod fala {
    use aylis::media::capture::AudioInput;

    /// 48 kHz estéreo → 8 kHz mono: 6 quadros de 2 canais por amostra.
    const GRUPO: usize = 12;

    pub struct Microfone {
        entrada: AudioInput,
        tap: aylis::media::Tap,
        /// O começo de um grupo que ainda não completou (fica para a próxima vez).
        resto: Vec<f32>,
        pendente: Vec<i16>,
    }

    impl Microfone {
        pub fn abrir() -> Result<Microfone, String> {
            let entrada = AudioInput::open("")?;
            let tap = entrada.tap();
            Ok(Microfone { entrada, tap, resto: Vec::new(), pendente: Vec::new() })
        }

        /// Tudo o que o microfone já entregou (o ponto de escuta é 48 kHz estéreo), em 8 kHz
        /// mono pela média de cada grupo de 6 quadros. Pelo que CHEGOU, e não pelo relógio:
        /// o `take` completa com silêncio o que ainda não veio, e o microfone entrega aos
        /// blocos e no relógio dele — pedir pelo tempo decorrido punha um buraco de silêncio
        /// a cada envio (o áudio picotado na câmera).
        pub fn captar(&mut self) {
            let _ = &self.entrada;
            let mut buf = Vec::new();
            self.tap.drain(&mut buf);
            if buf.is_empty() {
                return;
            }
            self.resto.extend_from_slice(&buf);
            let inteiros = self.resto.len() / GRUPO * GRUPO;
            for grupo in self.resto[..inteiros].chunks_exact(GRUPO) {
                let v = (grupo.iter().sum::<f32>() / GRUPO as f32).clamp(-1.0, 1.0);
                self.pendente.push(if v < 0.0 { (v * 32768.0) as i16 } else { (v * 32767.0) as i16 });
            }
            self.resto.drain(..inteiros);
        }

        /// O PCM juntado (16 bits LE), no máximo o último segundo.
        pub fn tirar(&mut self) -> Vec<u8> {
            let n = self.pendente.len();
            let ini = n.saturating_sub(8000);
            let out = self.pendente[ini..].iter().flat_map(|s| s.to_le_bytes()).collect();
            self.pendente.clear();
            out
        }
    }
}

/// Android: a NativeActivity carrega a biblioteca e chama esta função.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: aylis::platform::android::AndroidApp) {
    // O cadastro (servers.json, cameras.json...) na pasta do app: sem isto o núcleo
    // procuraria "Documentos" e cairia na raiz do processo, onde não se grava.
    if std::env::var_os("MYOPSEE_DATA_DIR").is_none()
        && let Some(dir) = android.internal_data_path()
        && std::fs::create_dir_all(&dir).is_ok()
    {
        // SAFETY: no começo do `android_main`, antes das threads do app.
        unsafe { std::env::set_var("MYOPSEE_DATA_DIR", &dir) };
    }
    aylis::run_android(android, app);
}

/// Navegador: a página chama esta função depois de carregar o WebAssembly.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn aylis_start() {
    aylis::run_web(app);
}
