# Rust Tools

`src/services/tools/` contains `local-llm-tools`, a small Rust CLI for workflow services that benefit from
fast, dependency-light execution. The actual media work lives in `src/services/media/`; the CLI only parses
arguments and calls it, so the GUI runs exactly the same code.

## Crates

| Crate | Path | What it does |
|---|---|---|
| `local-llm-core` | `src/services/core/` | Repo + models folder resolution, `.env`, old model stores, `which`/run helpers, formatting |
| `local-llm-media` | `src/services/media/` | ffmpeg workflows: trim, merge, speed, transform, extract, compare, slideshow, QA, chapters, gallery, assets |
| `local-llm-tools` | `src/services/tools/` | The CLI (`clap`) and setup/admin commands |
| `local-llm-gui` | `src/` | egui desktop app (the workspace root package) |

## Commands

```bat
local-llm-tools.exe run <script> -- [args...]
local-llm-tools.exe start-comfyui
local-llm-tools.exe paths
local-llm-tools.exe trim --input in.mp4 --start 5 --duration 10 --out out
local-llm-tools.exe merge --input a.mp4 --input b.mp4 --reencode --out out
local-llm-tools.exe speed --input in.mp4 --speed 2 --out out
local-llm-tools.exe transform --input in.mp4 --width 1080 --height 1920 --fit cover --out out
local-llm-tools.exe extract --input in.mp4 --mode scene --contact-sheet --out out
local-llm-tools.exe compare --a before.mp4 --b after.mp4 --mode hstack --out out
local-llm-tools.exe slideshow --input shots --audio track.mp3 --out out
local-llm-tools.exe asset-scan --scan-dir assets --out assets/out
local-llm-tools.exe media-qa --input video.mp4 --out qa/out
local-llm-tools.exe chapters --input video.mp4 --out chapters/out
local-llm-tools.exe gallery --scan-dir assets/out --out gallery/out
```

```bat
cargo run --manifest-path src/Cargo.toml -p local-llm-tools -- asset-scan --scan-dir assets --out assets/out
```

## GUI/CLI integration

A flow that has a Rust implementation reports it (`Flow::rust_tool`) and the GUI runs
`local-llm-tools <command>` instead of the Python script. When the binary is not built yet, the flow
falls back to Python and the page shows a "Python (tools not built)" pill. Build it with
`cargo build -p local-llm-tools` from `src/`.

## Tests

```bat
cargo test --workspace --manifest-path src/Cargo.toml
ComfyUI_windows_portable\python_embeded\python.exe -m unittest discover -s tests -v
```
