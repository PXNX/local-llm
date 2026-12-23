//! Runs the mock Ollama and ComfyUI services so the GUI can be driven in `MOCK_MODE=1` without
//! models, a GPU or the real servers. Ports come from `MOCK_OLLAMA_PORT` / `MOCK_COMFY_PORT`.

use std::time::Duration;

use local_llm_mock::MockServer;

fn port(key: &str, default: u16) -> u16 {
    std::env::var(key).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

fn main() {
    let ollama = port("MOCK_OLLAMA_PORT", 11434);
    let comfy = port("MOCK_COMFY_PORT", 8188);
    let servers = match (MockServer::start(ollama), MockServer::start(comfy)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) => {
            eprintln!("[mock] could not bind Ollama port {ollama}: {e}");
            std::process::exit(2);
        }
        (_, Err(e)) => {
            eprintln!("[mock] could not bind ComfyUI port {comfy}: {e}");
            std::process::exit(2);
        }
    };
    println!("[mock] Ollama     {}", servers.0.url());
    println!("[mock] ComfyUI    {}", servers.1.url());
    println!("[mock] running - set MOCK_MODE=1 and start the GUI");
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}
