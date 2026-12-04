# GUI guide

The GUI (`src/gui/`, Rust/egui) is the main control surface for flows, models, queue, and coding tools.

## Key pages

- **Start**: setup checklist, environment status, quick fixes.
- **Flows**: form-based inputs for each flow, preflight checks, Run/Add to queue.
- **Queue**: one active GPU job at a time, waiting queue reorder/remove, retry/duplicate, pause/resume, ETA, GPU/VRAM pressure, run history.
- **Models**: catalog status, downloads, verify, duplicates, storage overview, safe delete/move, model process manager.
- **Coding**: LLM provider routing, llama.cpp router controls, model benchmark, project prompt/MCP presets.
- **Settings**: env/config, model storage, MCP server manager, provider connection tests.

## Queue

- **Add to queue** keeps the settings snapshot for that run.
- **Pause/Resume**: queue hold and OS-level process suspend/resume on Windows.
- **Retry/Duplicate**: available from finished/failed runs.
- **Logs**: filter All/Warnings/Errors, copy error/all logs, open log file, actionable fix hints.

## Model process manager

The Models page includes a global process manager for common local model services:

- Ollama: start/stop/log
- ComfyUI: start/status
- llama.cpp router: refresh/start/load/unload/stop

## Safe storage operations

- Delete dialogs include dry-run, trash/undo, and shared/hard-link warnings.
- Move panel includes dry-run preview.
- Trash/undo keeps recently deleted items in `models/.trash_gui` for a GUI session window.
