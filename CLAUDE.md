# CLAUDE.md

The same rules, spelled out for every agent, live in `AGENTS.md` - keep both in sync.

## Models for agents

- **Orchestrator: Opus 5.5** (`claude-opus-5-5`). The main session plans, splits the work, makes the design
  decisions, reviews what comes back and writes the final changes where judgment matters.
- **Subagents: Haiku 5.5** (`claude-haiku-5-5`). Spawn every execution helper with `model: "haiku"`: searches,
  file sweeps, mechanical edits, running builds/tests/linters, testers and verifiers. Give each one a narrow,
  self-contained task and ask for a short result.
- Only fall back to Opus for a subagent when Haiku has failed at the task or it needs real design judgment.

## Repo essentials

- **One models folder.** Every model lives in `MODELS_DIR` (`.env`; relative = inside the repo; default
  `models/`). ComfyUI folders sit directly in it, other tools in subfolders: `ollama/`, `huggingface/`,
  `torch/`, `u2net/`, `kokoro/`. Never download into another place. Resolve it with `common/storage.py`
  (Python, `import common` routes HF/torch/rembg) or `local_llm_core::Repo` (Rust).
- `models.json` is the model manifest for the GUI (also embedded into the exe).
- **Rust workspace** in `src/`: the GUI package (`local-llm-gui`, Rust/egui app) at the root and four
  crates under `src/services/`: `core` (paths, models, process helpers), `media` (ffmpeg
  workflows: trim, merge, speed, transform, extract, compare, slideshow, QA, chapters, gallery, assets),
  `mock` (test HTTP server), `tools` (the `local-llm-tools` CLI). Check with
  `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked`
  from `src/`.
- **Two settings files.** The general one is `%APPDATA%\local-llm-gui\config.json` (app-wide preferences,
  workspace registry, history). Every workspace also keeps `.local-llm/workspace.json` in its own folder
  (assets/exports dirs, notes, editing mode).
- Flows are Python scripts in `workflows/` run with ComfyUI's embedded Python
  (`ComfyUI_windows_portable/python_embeded/python.exe`); there is no system Python. Pure ffmpeg work lives in
  `src/services/media` and runs through `local-llm-tools`.
- Releases (semver): `release.sh [patch|minor|major|X.Y.Z[-pre]]` bumps `src/Cargo.toml`, builds the exe
  locally with the release profile (clippy, tests, build), then tags `vX.Y.Z` and pushes. Only
  `.github/workflows/gui.yml` publishes the GitHub release: every push to main whose `src/Cargo.toml` version
  has no release yet gets one (tagged there if needed) - never upload one by hand.
- Line endings follow `.gitattributes` (`.bat` CRLF, everything else LF).
- Commit messages: `type(scope): what it does`, types `feat`, `fix`, `refactor`, `docs`, `chore`, e.g.
  `fix(comedy): keep saved characters between sketches`; author and committer `PXNX <PXNX@users.noreply.github.com>`.
