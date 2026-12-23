# local-llm-tools CLI

**Crate:** `local-llm-tools` (`src/services/tools/`) · **Media code:** `src/services/media/` · **Entry:** `src/services/tools/src/main.rs`

The Rust command-line surface for the same media workflows the GUI runs, plus repo and
maintenance commands. Build it from `src/`:

```bat
cargo build -p local-llm-tools
```

The binary is `src/target/<profile>/local-llm-tools.exe` (the GUI looks for it there).

## Media subcommands

Each one maps to a `local_llm_media::<module>::Options` struct and `run()`:

| Command | Module | What it does |
|---|---|---|
| `trim` | `media/trim.rs` | cut by start/end or duration |
| `merge` | `media/merge.rs` | join videos in order |
| `speed` | `media/speed.rs` | speed, reverse, boomerang |
| `transform` | `media/transform.rs` | resize, crop, rotate, flip, pad |
| `extract` | `media/extract.rs` | frames and contact sheet |
| `compare` | `media/compare.rs` | side by side or stacked |
| `slideshow` | `media/slideshow.rs` | images to video |
| `social` | `media/social.rs` | social presets with captions/title/brand |
| `overlay` | `media/overlay.rs` | text, logo, watermark |
| `adjust` | `media/adjust.rs` | color, fades, vignette, grayscale |
| `audio-mix` | `media/audio.rs` | voiceover + music + SFX, ducking |
| `media-qa` | `media/qa.rs` | probe and write a QA report |
| `chapters` | `media/chapters.rs` | chapters from scenes and silences |
| `gallery` | `media/gallery.rs` | HTML gallery + JSON manifest |
| `asset-scan` | `media/assets.rs` | tag, hash and manifest assets |
| `editor-mcp` | `tools/editor_mcp.rs` | MCP over stdio editing an editor project (see [editor-mcp.md](editor-mcp.md)) |

Without `--out`, the media commands write to `workflows/<command>/out` relative to the working
directory; the GUI always passes its own `<flow>/out` folder.

## Repo and admin commands

| Command | What it does |
|---|---|
| `run <script> [args...]` | run a workflow Python script with ComfyUI's embedded Python, from the repo root, with the model env set |
| `start-comfyui [--gui]` | start ComfyUI with the repo's model environment (`--gui` = no pause at the end) |
| `paths` | print the resolved repo, models folder, Python, ComfyUI, Ollama/HF/torch model folders |
| `setup` | install dependencies and ComfyUI (winget, Pi, OpenCode 2, ComfyUI portable, custom nodes) |
| `download-all` | pull the Ollama models and run `download-models.sh` for the ComfyUI models |
| `opencode-wrap [model]` | run the opencode-wrap server (`opencode-wrap/server.ts` with bun) |
| `release [bump]` | run `release.sh` with `patch`/`minor`/`major`/`X.Y.Z` |

## Examples

```bat
local-llm-tools paths
local-llm-tools run workflows/trim/trim_video.py --input in.mp4 --duration 5
local-llm-tools trim --input in.mp4 --start 5 --duration 10 --out trim/out
local-llm-tools media-qa --input final.mp4 --strict --out qa/out
local-llm-tools asset-scan --scan-dir workflows --hash --out assets/out
local-llm-tools gallery --scan-dir assets/out --title "My assets"
```

## GUI integration

A flow that has a native implementation reports it through `Flow::rust_tool`
(`src/flows/mod.rs`); the GUI then runs `local-llm-tools <command>` instead of the
Python script. When the binary is not built the flow falls back to Python and the page shows a
"Python (tools not built)" pill. The CLI and GUI call the same `local_llm_media` code, so a
workflow behaves the same no matter where it was started.
