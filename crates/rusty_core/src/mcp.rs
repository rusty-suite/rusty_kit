//! Connecteur IA local : serveur MCP (Model Context Protocol, transport HTTP « streamable »
//! en réponses JSON) qui laisse un agent (Claude Code, goose, n8n…) utiliser les outils
//! d'une application, sous les yeux de l'utilisateur.
//!
//! Sécurité (le connecteur donne la main sur l'application) :
//! - écoute sur `127.0.0.1` seulement ; une connexion qui ne vient pas de ce PC est refusée ;
//! - jeton aléatoire de 256 bits (`Authorization: Bearer …`, voir `new_token`), comparé
//!   en temps constant ; l'application le garde chiffré (`secret`) et peut le renouveler ;
//! - en-têtes `Host` et `Origin` vérifiés : une page web ne peut pas viser le serveur
//!   local (attaque par rebinding DNS, exigence de la spécification MCP) ;
//! - requêtes limitées (1 Mo, JSON-RPC 2.0 strict, pas de lot) ;
//! - les outils sont fournis par l'application (`ToolHost`) : rien d'autre n'est exposé,
//!   ni fichiers ni commandes ; l'application valide chaque argument.
//!
//! L'application décide de démarrer le connecteur (désactivé par défaut) et l'arrête
//! quand elle veut (`Server::stop`, aussi à la destruction).

use serde_json::{json, Value};
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Version du protocole annoncée.
pub const PROTOCOL_VERSION: &str = "2025-03-26";
/// Taille maximale d'une requête (octets).
const MAX_BODY: usize = 1 << 20;

/// Outil proposé à l'agent.
#[derive(Debug, Clone)]
pub struct Tool {
    pub name: String,
    pub description: String,
    /// Schéma JSON des arguments.
    pub input_schema: Value,
}

/// Ce que l'application expose. `call` renvoie le texte de la réponse, ou une erreur
/// lisible par l'agent.
pub trait ToolHost: Send + Sync {
    fn tools(&self) -> Vec<Tool>;
    fn call(&self, name: &str, args: &Value) -> Result<String, String>;
}

/// Connecteur en marche.
pub struct Server {
    port: u16,
    token: String,
    stop: Arc<AtomicBool>,
    calls: Arc<AtomicU64>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/mcp", self.port)
    }

    /// Jeton à donner à l'agent (jamais écrit dans le journal).
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Appels d'outils reçus depuis le démarrage (voyant d'activité).
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::Relaxed)
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Jeton aléatoire (256 bits, hexadécimal).
pub fn new_token() -> std::io::Result<String> {
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// Égalité en temps constant (le temps de réponse ne renseigne pas sur le jeton).
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Démarre le connecteur sur `127.0.0.1:port` (`0` : port libre choisi par le système)
/// avec le jeton `token` (au moins 32 caractères, voir `new_token`).
pub fn start(host: Arc<dyn ToolHost>, name: &str, version: &str, port: u16, token: &str) -> std::io::Result<Server> {
    if token.len() < 32 {
        return Err(std::io::Error::other("token too short"));
    }
    let server = tiny_http::Server::http(("127.0.0.1", port)).map_err(|e| std::io::Error::other(e.to_string()))?;
    let port = server.server_addr().to_ip().map(|a| a.port()).ok_or_else(|| std::io::Error::other("address"))?;
    let token = token.to_string();
    let (stop, calls) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)));
    let ctx = Context { host, name: name.to_string(), version: version.to_string(), port, token: token.clone(), calls: calls.clone() };
    let flag = stop.clone();
    let thread = std::thread::Builder::new().name("mcp".into()).spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            match server.recv_timeout(Duration::from_millis(200)) {
                Ok(Some(req)) => ctx.handle(req),
                Ok(None) => {}
                Err(e) => {
                    log::warn!("Connecteur IA : {e}");
                    break;
                }
            }
        }
    })?;
    log::info!("Connecteur IA démarré sur 127.0.0.1:{port}");
    Ok(Server { port, token, stop, calls, thread: Some(thread) })
}

struct Context {
    host: Arc<dyn ToolHost>,
    name: String,
    version: String,
    port: u16,
    token: String,
    calls: Arc<AtomicU64>,
}

/// Refus ou erreur HTTP sans détail exploitable.
fn status(code: u16) -> tiny_http::Response<std::io::Empty> {
    tiny_http::Response::empty(code)
}

impl Context {
    fn header<'a>(req: &'a tiny_http::Request, name: &'static str) -> Option<&'a str> {
        req.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str())
    }

    /// Contrôles d'accès ; `Err(code HTTP)` si la requête est refusée.
    fn check(&self, req: &tiny_http::Request) -> Result<(), u16> {
        if !req.remote_addr().is_some_and(|a| a.ip().is_loopback()) {
            return Err(403);
        }
        let host_ok = Self::header(req, "Host").is_some_and(|h| h == format!("127.0.0.1:{}", self.port) || h == format!("localhost:{}", self.port));
        let origin_ok = Self::header(req, "Origin").is_none_or(|o| {
            let o = o.trim_end_matches('/');
            o == format!("http://127.0.0.1:{}", self.port) || o == format!("http://localhost:{}", self.port)
        });
        if !host_ok || !origin_ok {
            return Err(403);
        }
        let auth = Self::header(req, "Authorization").and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
        if !same(auth.trim().as_bytes(), self.token.as_bytes()) {
            return Err(401);
        }
        if req.url().split('?').next() != Some("/mcp") {
            return Err(404);
        }
        if *req.method() != tiny_http::Method::Post {
            // Pas de flux d'événements (GET) : réponses JSON seulement.
            return Err(405);
        }
        Ok(())
    }

    fn handle(&self, mut req: tiny_http::Request) {
        if let Err(code) = self.check(&req) {
            let _ = req.respond(status(code));
            return;
        }
        if req.body_length().is_some_and(|n| n > MAX_BODY) {
            let _ = req.respond(status(413));
            return;
        }
        let mut body = Vec::new();
        if req.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body).is_err() || body.len() > MAX_BODY {
            let _ = req.respond(status(413));
            return;
        }
        match self.answer(&body) {
            Some(v) => {
                let header = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).expect("en-tête valide");
                let _ = req.respond(tiny_http::Response::from_string(v.to_string()).with_header(header));
            }
            // Notification : pas de réponse attendue.
            None => {
                let _ = req.respond(status(202));
            }
        }
    }

    /// Réponse JSON-RPC à un message (None pour une notification).
    fn answer(&self, body: &[u8]) -> Option<Value> {
        let msg: Value = match serde_json::from_slice(body) {
            Ok(v) => v,
            Err(_) => return Some(error(Value::Null, -32700, "parse error")),
        };
        if !msg.is_object() || msg.get("jsonrpc") != Some(&json!("2.0")) {
            return Some(error(Value::Null, -32600, "invalid request"));
        }
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        // Sans identifiant : notification, aucune réponse.
        let id = msg.get("id").cloned()?;
        let params = msg.get("params").cloned().unwrap_or(json!({}));
        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": self.name, "version": self.version },
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({
                "tools": self.host.tools().iter().map(|t| json!({ "name": t.name, "description": t.description, "inputSchema": t.input_schema })).collect::<Vec<_>>()
            })),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                if !self.host.tools().iter().any(|t| t.name == name) {
                    Err((-32602, format!("unknown tool: {name}")))
                } else {
                    self.calls.fetch_add(1, Ordering::Relaxed);
                    log::info!("Connecteur IA : outil {name}");
                    // Erreur d'outil : rendue comme résultat (`isError`), lisible par l'agent.
                    Ok(match self.host.call(name, &args) {
                        Ok(text) => json!({ "content": [{ "type": "text", "text": text }] }),
                        Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
                    })
                }
            }
            _ => Err((-32601, format!("method not found: {method}"))),
        };
        Some(match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err((code, m)) => error(id, code, &m),
        })
    }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;
    impl ToolHost for Echo {
        fn tools(&self) -> Vec<Tool> {
            vec![Tool { name: "echo".into(), description: "Repeat".into(), input_schema: json!({"type": "object"}) }]
        }
        fn call(&self, _name: &str, args: &Value) -> Result<String, String> {
            args.get("text").and_then(Value::as_str).map(str::to_string).ok_or_else(|| "text missing".into())
        }
    }

    fn post(port: u16, token: Option<&str>, origin: Option<&str>, body: &str) -> (u16, String) {
        let mut req = ureq::post(&format!("http://127.0.0.1:{port}/mcp")).set("Content-Type", "application/json");
        if let Some(t) = token {
            req = req.set("Authorization", &format!("Bearer {t}"));
        }
        if let Some(o) = origin {
            req = req.set("Origin", o);
        }
        match req.send_string(body) {
            Ok(r) => (r.status(), r.into_string().unwrap_or_default()),
            Err(ureq::Error::Status(c, r)) => (c, r.into_string().unwrap_or_default()),
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn tokens_are_random_and_compared_safely() {
        let (a, b) = (new_token().unwrap(), new_token().unwrap());
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
        assert!(same(b"abc", b"abc") && !same(b"abc", b"abd") && !same(b"abc", b"ab"));
    }

    #[test]
    fn protocol_round_trip_and_access_checks() {
        assert!(start(Arc::new(Echo), "test", "1.0", 0, "short").is_err(), "jeton trop court refusé");
        let mut s = start(Arc::new(Echo), "test", "1.0", 0, &new_token().unwrap()).unwrap();
        let (port, token) = (s.port(), s.token().to_string());
        // Sans jeton, mauvais jeton, origine d'une page web : refusés.
        assert_eq!(post(port, None, None, "{}").0, 401);
        assert_eq!(post(port, Some("bad"), None, "{}").0, 401);
        assert_eq!(post(port, Some(&token), Some("https://evil.example"), "{}").0, 403);
        // Nom d'hôte étranger (rebinding DNS) : refusé même avec le bon jeton.
        let r = ureq::post(&format!("http://127.0.0.1:{port}/mcp")).set("Host", &format!("evil.example:{port}")).set("Authorization", &format!("Bearer {token}")).send_string("{}");
        assert!(matches!(r, Err(ureq::Error::Status(403, _))));
        // Initialisation, liste et appel d'outil.
        let (c, b) = post(port, Some(&token), None, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
        assert_eq!(c, 200);
        assert!(b.contains(PROTOCOL_VERSION));
        assert_eq!(post(port, Some(&token), None, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).0, 202);
        let (_, b) = post(port, Some(&token), Some(&format!("http://localhost:{port}")), r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        assert!(b.contains(r#""name":"echo""#));
        let (_, b) = post(port, Some(&token), None, r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hi"}}}"#);
        assert!(b.contains(r#""text":"hi""#) && !b.contains("isError"));
        let (_, b) = post(port, Some(&token), None, r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"echo","arguments":{}}}"#);
        assert!(b.contains(r#""isError":true"#));
        let (_, b) = post(port, Some(&token), None, r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"rm","arguments":{}}}"#);
        assert!(b.contains("-32602"), "outil inconnu refusé");
        // JSON invalide, lot, trop gros : refusés proprement.
        assert!(post(port, Some(&token), None, "not json").1.contains("-32700"));
        assert!(post(port, Some(&token), None, "[]").1.contains("-32600"));
        assert_eq!(post(port, Some(&token), None, &"x".repeat(MAX_BODY + 10)).0, 413);
        assert_eq!(s.calls(), 2);
        s.stop();
        assert!(ureq::get(&format!("http://127.0.0.1:{port}/mcp")).timeout(Duration::from_millis(500)).call().is_err(), "arrêté");
    }
}
