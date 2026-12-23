# Mock Server

**Crate:** `local-llm-mock` (`src/services/mock/`) · **Code:** `src/services/mock/src/lib.rs`, `src/services/mock/src/main.rs`,
`src/servers.rs`, `src/sys.rs`

A tiny dependency-free HTTP server that answers the Ollama and ComfyUI endpoints the GUI calls,
so UI and end-to-end tests can run against real sockets without models, a GPU or the real
servers. Using real sockets catches wrong ports, paths and JSON shapes that a stubbed function
would hide.

## Running

```bat
cargo run -p local-llm-mock
```

Ports: `MOCK_OLLAMA_PORT` (default 11434) and `MOCK_COMFY_PORT` (default 8188). The binary prints
both URLs and stays up.

## Using it from the GUI

Set `MOCK_MODE=1` (also accepts `true`, `yes`, `on`). On start the GUI then spawns mock servers
itself - on the configured ports, or ephemeral ones when the ports are taken - and points
`LOCAL_LLM_OLLAMA_URL` / `LOCAL_LLM_COMFY_URL` at them. Those two variables are also how you
point the GUI at a mock server you started yourself. Combine with `LOCAL_LLM_GUI_CONFIG` to run
from a blank settings file without touching your real one.

## What it answers

- **Ollama:** `/api/version`, `/api/tags`, `/api/ps`, `/api/show`, `/api/generate`, `/api/chat`,
  `/api/pull`, `/api/create`, `/api/delete`, `/api/interrupt`, `/api/embeddings`.
- **ComfyUI:** `/system_stats`, `/object_info`, `/prompt`, `/queue`, `/history`,
  `/history/<id>` and `/`.

Unknown routes return a JSON 404 with the path. `route()` is public, so tests can check the
payloads without opening a socket. `MockServer::start(port)` binds `127.0.0.1` (`0` = free
port), and dropping it stops the server.
