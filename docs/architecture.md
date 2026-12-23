# Architecture

local-llm is a Windows-first desktop app for local AI media workflows. The product is
`local-llm.exe`: the egui GUI built from `src/gui/` (package `local-llm-gui`, binary `local-llm`).
The same checkout holds the Python workflow scripts in `workflows/`, the model manifest
`models.json`, and the Rust workspace in `src/` that also builds the `local-llm-tools` CLI, the
shared media library and the mock server used by tests.

## Big picture

```mermaid
flowchart TD
    subgraph GUI["local-llm.exe - src/gui (local-llm-gui)"]
        App[App / pages]
        Forms[Flow forms]
        Queue[Job queue - jobs.rs]
        Editor[Editor suite]
        Models[Model manager]
        Control[Server control]
    end
    subgraph Rust["Rust workspace - src/"]
        Core[local-llm-core]
        Media[local-llm-media]
        Tools[local-llm-tools CLI]
        Mock[local-llm-mock]
    end
    Py["workflows/ Python scripts"]
    subgraph Services["Local services"]
        Comfy[ComfyUI + embedded Python]
        Ollama[Ollama :11434]
        Llama[llama.cpp router :8080]
    end
    Store[(MODELS_DIR)]
    App --> Forms
    Forms -->|Python flow| Py
    Forms -->|Flow::rust_tool| Tools
    Tools --> Media
    Media --> Core
    GUI --> Core
    Py --> Comfy
    Control --> Comfy
    Control --> Ollama
    Control --> Llama
    Models --> Store
    Py --> Store
    Comfy --> Store
    Mock -.->|"MOCK_MODE=1 replaces the URLs"| Services
```

## The GUI (`src/gui/`)

`src/gui/src/main.rs` only opens the window; `lib.rs` exposes the modules so tests can drive the
same code the product runs. The pages are the `Page` enum in `src/gui/src/config.rs`:

- **Home / Studio** - quick start, status, and every flow grouped by category
  (`Create`, `Edit Video`, `Publish`, `Tools`; see `FlowId::category` in `flows/mod.rs`).
- **Video Editor** - the editor suite (`app/editor_suite.rs`).
- **Queue** - running, waiting and finished runs (`app/queue_page.rs`).
- **Models** - catalog, downloads, storage and the model process manager
  (`app/models_page.rs`, `models/`).
- **Coding / LLM** - local coding profiles, the llama.cpp router and editor launch buttons
  (`app/coding_page.rs`, `coding.rs`).
- **Preferences / Setup** - general settings, workspaces, setup and maintenance
  (`app/preferences.rs`); **Settings** holds the advanced provider/model/runtime settings
  (`app/settings_page.rs`).

Flow forms live in `src/gui/src/flows/`, one module per flow plus `mod.rs` (the `Flow` trait,
`FlowId`, `Forms`, `Needs`). Their last state is saved in the general settings file.

## What ships in the exe

The GUI binary is self-contained for everything that does not need the checkout:

- **Docs** - every markdown file under `docs/` is embedded by `src/gui/build.rs` and shown on the
  Docs / Guides page (`docs.rs`, `markdown.rs`); each flow page links to its own guide.
- **Model catalog** - `models.json` is embedded and used when the checkout has no copy
  (`models/mod.rs`).
- **Icon and fonts** - the app icon is compiled in and the fonts are installed at startup.
- **Mock services** - `local-llm-mock` is linked in and started in-process with `MOCK_MODE=1`.

Python workflow scripts are not embedded: they run with ComfyUI's embedded Python and import
`common/` modules, model files and assets from the checkout, so the checkout is their home. The
release artifact ships `local-llm.exe` and `local-llm-tools.exe` together, because the Rust flows
call the tools binary.

## Rust workspace (`src/`)

| Crate | Package | Path | Role |
|---|---|---|---|
| core | `local-llm-core` | `src/core/` | Repo/model path resolution, `.env`, old model stores, process helpers (`proc`), small utilities |
| media | `local-llm-media` | `src/media/` | ffmpeg workflows as plain `Options` structs + `run(&Options)`, one module per tool |
| mock | `local-llm-mock` | `src/mock/` | Dependency-free HTTP server that answers Ollama and ComfyUI endpoints for tests |
| tools | `local-llm-tools` | `src/tools/` | The `local-llm-tools` CLI (clap) over `local-llm-media`, plus `run`, `start-comfyui`, `paths`, `setup`, `download-all`, `opencode-wrap`, `release` |
| gui | `local-llm-gui` | `src/gui/` | The desktop app; binary name `local-llm` |

The release profile (thin LTO, one codegen unit, stripped, abort on panic) is set once in
`src/Cargo.toml`; the GUI is the crate that ships.

## Where models live

There is exactly one models folder, `MODELS_DIR` (`.env`; a relative value is inside the
checkout, the default is `models/`):

- ComfyUI checkpoints sit **directly** inside it (`diffusion_models/`, `vae/`, `text_encoders/`,
  `checkpoints/`, ...), so ComfyUI can use it as its models folder.
- The other tools get subfolders: `ollama/`, `huggingface/`, `torch/`, `u2net/`, `kokoro/`.

`local_llm_core::paths::models_env` (and `common/storage.py` in Python) exports `MODELS_DIR`,
`OLLAMA_MODELS`, `HF_HOME`, `TORCH_HOME` and `U2NET_HOME` for every child process.
`paths::old_stores` lists the places models used to live so the GUI can offer to move them.
See [tools/storage.md](tools/storage.md).

## Settings files

Two files, nothing private in git:

- `%APPDATA%\local-llm-gui\config.json` - **general** settings: repo path, last page, every flow
  form, presets, prompt history, run history, workspaces, app preferences, benchmarks.
  `LOCAL_LLM_GUI_CONFIG` overrides the path (tests and `MOCK_MODE` runs).
- `<workspace>/.local-llm/workspace.json` - **per workspace**: assets/exports folders, notes,
  editing mode and per-workspace preference overrides.

See [tools/preferences.md](tools/preferences.md).

## How a flow runs

Every flow implements the `Flow` trait (`src/gui/src/flows/mod.rs`): title, blurb, script path,
optional `rust_tool`, `ui`, `args`, `needs`, `out_dir`.

1. The form validates its arguments and reports what it needs (`Needs`: env keys, models,
   servers) plus preflight warnings (missing models, disk space, estimated VRAM/RAM).
2. The job goes through `src/gui/src/jobs.rs`. One job runs at a time; the rest wait in the
   queue. Logs are parsed for progress, step timings feed the ETA, and when a run ends the GUI
   writes `<out_dir>/metadata.json` (settings, command, files written; newest run first).
3. The command is either:
   - a **Python** workflow: `ComfyUI_windows_portable/python_embeded/python.exe -s
     workflows/<flow>/<script>.py <args>`, or
   - a **native** command: when `Flow::rust_tool` returns a name and `local-llm-tools` is
     built, `local-llm-tools <name> <args>` runs the same `local_llm_media` code as the CLI.
     Without the binary the GUI falls back to the Python script and shows a
     "Python (tools not built)" pill.
4. Output goes to the flow's folder (`out_dir`, default `<flow>/out`) unless the form says
   otherwise.

## Servers

`src/gui/src/servers.rs` starts and stops **Ollama** and **ComfyUI** with the repo's low-VRAM
environment defaults and polls their ports. `src/gui/src/llamacpp.rs` runs the **llama.cpp
router** (`llama serve`, one GGUF, OpenAI-compatible port 8080) that Pi, T3 Code and OpenCode can
use. Base URLs come from `.env`/environment: `LOCAL_LLM_OLLAMA_URL` (default
`http://127.0.0.1:11434`) and `LOCAL_LLM_COMFY_URL` (default `http://127.0.0.1:8188`);
`LLAMA_CPP_URL`, `LLAMA_CPP_MODEL`, `LLAMA_CPP_EXE` and `LLAMA_CPP_CTX` configure the router.

With `MOCK_MODE=1` the GUI starts `local-llm-mock` servers instead and points the URL variables
at them, so UI tests exercise real sockets without models or a GPU. See
[tools/mock.md](tools/mock.md).

## Editor suite

`src/gui/src/app/editor_suite.rs` is the timeline editor behind the **Video Editor** page: a media
bin, monitor and inspector around a timeline of clips. It has three modes (`approval`, `auto`,
`assisted`). Its render is real: *Render timeline* collects the timeline's media files and
queues a `local-llm-tools merge` run as the Video Editor flow's job, writing `timeline-N.mp4`
into the workspace's exports folder. See [tools/editor.md](tools/editor.md).

## Release flow

1. `release.sh [patch|minor|major|X.Y.Z[-pre]]` bumps `src/gui/Cargo.toml` (and `Cargo.lock`),
   runs clippy, tests and a release build locally, then commits `chore(release): bump gui to
   vX.Y.Z`, tags `vX.Y.Z` and pushes.
2. `.github/workflows/gui.yml` builds the GUI on every push/PR that touches `src/**` or
   `models.json`. On `main`, a version without a GitHub release yet is published as `vX.Y.Z`
   (pre-release for a suffix) with `local-llm.exe` and the notes from
   `docs/releases/vX.Y.Z.md`. Releases are only published there, never uploaded by hand.

## Where to add things

**A new flow**
1. Python script in `workflows/<flow>/` (or a `src/media` module when it is pure ffmpeg).
2. A module in `src/gui/src/flows/` implementing `Flow`, plus a `FlowId` variant wired into
   `ALL`, `category`, `icon`, `Forms` (`get`, `get_mut`, `settings`, `set_settings` and the
   serde struct in `mod.rs`).
3. Models in `models.json` if it needs any.
4. A page in `docs/tools/<flow>.md` - the docs index maps `workflows/<flow>/` to it.

**A new media tool**
1. `src/media/src/<name>.rs` with `Options` + `run`, and `pub mod <name>;` in
   `src/media/src/lib.rs`.
2. A clap struct in `src/tools/src/cli.rs`, a `Cmd` variant in `src/tools/src/main.rs` and its
   `From` conversion.
3. Optionally `Flow::rust_tool` on a flow so the GUI runs it instead of Python.

**A new GUI page**
1. A `Page` variant in `src/gui/src/config.rs`.
2. A module under `src/gui/src/app/` with the page function.
3. A match arm in `App`'s page dispatch and, if it is a top-level page, a row in `nav`
   (`src/gui/src/app/mod.rs`).
4. Docs in `docs/`.
