//! A tiny dependency-free HTTP server that answers the endpoints the GUI expects from Ollama
//! (`/api/tags`, `/api/generate`, ...) and ComfyUI (`/system_stats`, `/prompt`, ...).
//!
//! It exists so UI and end-to-end tests run with `MOCK_MODE=1` against real sockets instead of a
//! stubbed function, which catches wrong ports, paths and JSON shapes.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{Value, json};

/// What a request handler returns: status, content type and body.
pub type Reply = (u16, &'static str, String);

fn ok_json(v: Value) -> Reply {
    (200, "application/json", v.to_string())
}

fn not_found(path: &str) -> Reply {
    (404, "application/json", json!({ "error": format!("mock: no route for {path}") }).to_string())
}

/// A running mock server bound to one port.
pub struct MockServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl MockServer {
    /// Starts a server on `port` (0 picks a free one) and returns once it is accepting.
    pub fn start(port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::Builder::new()
            .name(format!("mock-{addr}"))
            .spawn(move || {
                while !flag.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            std::thread::spawn(move || {
                                let _ = serve_connection(stream);
                            });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => break,
                    }
                }
            })?;
        Ok(Self { addr, stop, handle: Some(handle) })
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Unblock `accept` with one throwaway connection so the loop notices the flag promptly.
        let _ = TcpStream::connect_timeout(&self.addr, Duration::from_millis(50));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();

    let mut length = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).ok()? == 0 {
            break;
        }
        if header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; length];
    if length > 0 {
        reader.read_exact(&mut body).ok()?;
    }
    Some(Request { method, path, body })
}

fn serve_connection(mut stream: TcpStream) -> std::io::Result<()> {
    let Some(req) = read_request(&mut stream) else { return Ok(()) };
    let (status, content_type, body) = route(&req.method, &req.path, &req.body);
    let head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        reason(status),
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "OK",
    }
}

/// Routes one request. Kept public so tests can check the payloads without sockets.
pub fn route(method: &str, raw_path: &str, body: &[u8]) -> Reply {
    let path = raw_path.split('?').next().unwrap_or(raw_path);
    match (method, path) {
        ("GET", "/api/version") => ok_json(json!({ "version": "0.0.0-mock" })),
        ("GET", "/api/tags") => ok_json(json!({ "models": ollama_models() })),
        ("GET", "/api/ps") => ok_json(json!({ "models": [ollama_models()[0].clone()] })),
        ("POST", "/api/show") => ok_json(json!({
            "license": "MIT",
            "modelfile": "FROM mock",
            "details": ollama_models()[0]["details"].clone(),
            "model_info": { "general.architecture": "llama", "general.parameter_count": 7_000_000_000u64 },
        })),
        ("POST", "/api/generate") => {
            let model = request_model(body);
            let mut out = String::new();
            for chunk in ["mock ", "response ", "from ", "local-llm"] {
                out.push_str(&json!({ "model": model, "response": chunk, "done": false }).to_string());
                out.push('\n');
            }
            out.push_str(&json!({ "model": model, "response": "", "done": true, "done_reason": "stop", "eval_count": 4 }).to_string());
            out.push('\n');
            (200, "application/x-ndjson", out)
        }
        ("POST", "/api/chat") => {
            let model = request_model(body);
            let mut out = String::new();
            for chunk in ["mock ", "chat"] {
                out.push_str(
                    &json!({ "model": model, "message": { "role": "assistant", "content": chunk }, "done": false }).to_string(),
                );
                out.push('\n');
            }
            out.push_str(&json!({ "model": model, "message": { "role": "assistant", "content": "" }, "done": true }).to_string());
            out.push('\n');
            (200, "application/x-ndjson", out)
        }
        ("POST", "/api/pull") => {
            let model = request_model(body);
            (200, "application/x-ndjson", format!("{}\n{}\n", json!({ "status": "pulling manifest" }), json!({ "status": "success", "model": model })))
        }
        ("POST", "/api/create") | ("POST", "/api/delete") | ("POST", "/api/interrupt") => (200, "application/json", "{}".into()),
        ("GET", "/api/embeddings") | ("POST", "/api/embeddings") => ok_json(json!({ "embedding": [0.1, 0.2, 0.3] })),
        ("GET", "/system_stats") => ok_json(json!({
            "system": {
                "os": "nt",
                "comfyui_version": "0.0.0-mock",
                "python_version": "3.12.0",
                "ram_total": 34_359_738_368u64,
                "ram_free": 17_179_869_184u64,
            },
            "devices": [{
                "name": "Mock GPU",
                "type": "cuda",
                "index": 0,
                "vram_total": 12_884_901_888u64,
                "vram_free": 8_589_934_592u64,
                "torch_vram_total": 12_884_901_888u64,
                "torch_vram_free": 8_589_934_592u64,
            }],
        })),
        ("GET", "/object_info") => ok_json(json!({
            "KSampler": { "input": { "required": {} }, "output": ["LATENT"] },
            "CheckpointLoaderSimple": { "input": { "required": {} }, "output": ["MODEL", "CLIP", "VAE"] },
        })),
        ("POST", "/prompt") => ok_json(json!({ "prompt_id": "mock-prompt", "number": 1, "node_errors": {} })),
        ("GET", "/queue") => ok_json(json!({ "queue_running": [], "queue_pending": [] })),
        ("GET", p) if p.starts_with("/history/") => {
            let id = p.trim_start_matches("/history/");
            ok_json(json!({ id: {
                "status": { "completed": true, "status_str": "success", "messages": [] },
                "outputs": {},
            }}))
        }
        ("GET", "/history") => ok_json(json!({})),
        ("GET", "/") => (200, "text/html", "<html><body><h1>Mock ComfyUI</h1></body></html>".into()),
        _ => not_found(path),
    }
}

fn request_model(body: &[u8]) -> String {
    serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|v| v.get("model").and_then(|m| m.as_str()).map(str::to_string))
        .unwrap_or_else(|| "mock:latest".into())
}

fn ollama_models() -> Vec<Value> {
    vec![
        json!({
            "name": "mock:latest",
            "model": "mock:latest",
            "modified_at": "2026-01-01T00:00:00Z",
            "size": 4_100_000_000u64,
            "digest": "0000000000000000000000000000000000000000000000000000000000000000",
            "details": {
                "parent_model": "",
                "format": "gguf",
                "family": "llama",
                "families": ["llama"],
                "parameter_size": "7B",
                "quantization_level": "Q4_K_M",
            },
        }),
        json!({
            "name": "mock-tiny:latest",
            "model": "mock-tiny:latest",
            "modified_at": "2026-01-02T00:00:00Z",
            "size": 640_000_000u64,
            "digest": "1111111111111111111111111111111111111111111111111111111111111111",
            "details": {
                "parent_model": "",
                "format": "gguf",
                "family": "qwen",
                "families": ["qwen"],
                "parameter_size": "0.5B",
                "quantization_level": "Q8_0",
            },
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(port: u16, path: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut text = String::new();
        s.read_to_string(&mut text).unwrap();
        let status: u16 = text.split_whitespace().nth(1).unwrap().parse().unwrap();
        let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
        (status, body)
    }

    fn post(port: u16, path: &str, body: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            s,
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut text = String::new();
        s.read_to_string(&mut text).unwrap();
        let status: u16 = text.split_whitespace().nth(1).unwrap().parse().unwrap();
        let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
        (status, body)
    }

    #[test]
    fn serves_ollama_tags_over_a_socket() {
        let server = MockServer::start(0).unwrap();
        let (status, body) = get(server.port(), "/api/tags");
        assert_eq!(status, 200);
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["models"][0]["name"], "mock:latest");
        assert_eq!(v["models"][1]["details"]["family"], "qwen");
    }

    #[test]
    fn generate_streams_ndjson_until_done() {
        let server = MockServer::start(0).unwrap();
        let (status, body) = post(server.port(), "/api/generate", r#"{"model":"mock-tiny:latest"}"#);
        assert_eq!(status, 200);
        let lines: Vec<Value> = body.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert!(lines.len() >= 2);
        assert_eq!(lines[0]["model"], "mock-tiny:latest");
        assert_eq!(lines.last().unwrap()["done"], true);
    }

    #[test]
    fn serves_comfy_system_stats_and_prompt() {
        let server = MockServer::start(0).unwrap();
        let (status, body) = get(server.port(), "/system_stats");
        assert_eq!(status, 200);
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["devices"][0]["name"], "Mock GPU");
        let (status, body) = post(server.port(), "/prompt", r#"{"prompt":{}}"#);
        assert_eq!(status, 200);
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["prompt_id"], "mock-prompt");
        let (status, body) = get(server.port(), "/history/mock-prompt");
        assert_eq!(status, 200);
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["mock-prompt"]["status"]["completed"], true);
    }

    #[test]
    fn unknown_routes_are_404() {
        let server = MockServer::start(0).unwrap();
        let (status, _) = get(server.port(), "/nope");
        assert_eq!(status, 404);
    }
}
