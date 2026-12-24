# Working in this repository

Same rules as `CLAUDE.md`, spelled out for every agent (OpenCode, Codex, Pi, Claude). Keep the two in sync.

## Concurrent sessions

Other agent sessions may be working in this same checkout at the same time and may edit the same files you are editing.

- Only commit your own changes. Stage files (or hunks) explicitly, e.g. `git add <file>` or `git add -p`, never `git add -A` / `git add .` / `git commit -a`.
- Before committing, review `git diff --staged` and make sure every staged line is yours. If a file contains both your edits and someone else's, stage only your hunks.
- Do not revert, reformat, stash, or "clean up" changes you did not make (no `git stash`, `git checkout -- <file>`, `git restore`, or `git reset --hard` on files touched by others).
- If an unexpected change blocks your work (e.g. breaks the build), mention it to the user instead of fixing or discarding it yourself.

## Where things live

| Area | Path | Notes |
|---|---|---|
| Rust workspace | `src/` | `src/Cargo.toml`: the GUI package (`local-llm-gui`) at the root, plus four crates under `src/services/`: `core` (repo/model paths, process helpers), `media` (ffmpeg workflows), `mock` (test HTTP server), `tools` (the `local-llm-tools` CLI). |
| Models (all tools) | `models/` = `MODELS_DIR` | ComfyUI checkpoints directly inside; `ollama/`, `huggingface/`, `torch/`, `u2net/`, `kokoro/` for the other tools. Resolve it with `common/storage.py` or `local_llm_core::Repo`. |
| Model manifest | `models.json` | Model list for the GUI, also embedded into the exe. |
| GUI | `src/` (Rust/egui) | Pages in `src/app/`, one module per flow in `src/flows/`, servers in `servers.rs`, llama.cpp router in `llamacpp.rs`, model store in `models/`. |
| GUI settings | `%APPDATA%\local-llm-gui\config.json` | The **general** settings file. Each workspace also keeps `.local-llm/workspace.json` inside its own folder. |
| Flow scripts | `workflows/` | Python + ComfyUI graphs, run with ComfyUI's embedded Python. Flows that are plain ffmpeg work are in `src/services/media` instead. |
| Shared Python | `common/` | `storage.py` (paths, routes HF/torch/rembg), `console_run.py`, `llm.py`, `log.py`. |
| Agent configs | `config/` | `llama-models.ini`, `opencode*.json`, `pi-*.{md,json,ts}`, `*.Modelfile`. |
| Entry points | `release.sh`, `download-models.sh` | The GUI is the product; the CLI is `local-llm-tools` from `src/services/tools/`. There are no `.bat` launchers any more. |
| ComfyUI | `ComfyUI_windows_portable/` | Local install, not tracked in git. |
| Release CI | `.github/workflows/gui.yml` | Builds and publishes on every new `src/Cargo.toml` version on `main`. |

## Videos

- A video request is a rough idea plus optional predefined characters; the agent does the rest. Follow the `cartoon-studio` skill (`.opencode/skills/cartoon-studio/SKILL.md`, mirrored in `.claude/skills/`).
- `examples/cartoons/studio.py` is the pipeline: `new "<idea>" [--title ...] [--characters "Name: look; ..."] [--portrait]` -> `check` -> `prepare` -> `stills` (read the PNGs) -> `make` (60 fps render + voice/intonation/music/SFX mix + verify) -> commit. `cartoon_15.py` is the reference script.
- Every short keeps the optimizations: 60 fps, acting faces from the real spoken lines, keyframed poses/gestures, punctuation intonation, emotion tags, scene-mood music, action-matched SFX from the CC0 packs, 3+ distinct characters, longer conversational lines. Never ask the user for story/design details - decide and verify visually.
- 3D films (Blender + Three.js) follow `examples/lilith/`; Blender and Node live under `C:\dev\tools` (not on PATH).

Conventions:

- Every model download goes into `MODELS_DIR`. Never download into another place; the folders models used to live in are listed in `local_llm_core::paths::old_stores` so the GUI can offer to move them.
- Python is only ever `ComfyUI_windows_portable/python_embeded/python.exe`, there is no system Python.
- Check the workspace with `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` from `src/`.
- New flow = Python script in `workflows/<flow>/` (or a `src/services/media` module when it is pure ffmpeg) + a page in `src/flows/`, plus an entry in `models.json` when models are involved.
- Releases go through `release.sh [patch|minor|major|X.Y.Z[-pre]]`; never upload a GitHub release by hand.
- Line endings follow `.gitattributes` (`.bat` CRLF, everything else LF).

## Committing

- Commit your own changes yourself, feature by feature: as soon as one self-contained piece of work is done (a new flow, a GUI page, a wired-up crate), commit it before starting the next. Do not collect a whole task into one big commit at the end, and do not leave finished work uncommitted.
- Each commit should build on its own and have a message that says what that feature does, in the form `type(scope): what it does`, e.g. `fix(comedy): keep saved characters between sketches`.
  - Types: `feat` (new behaviour), `fix` (broken behaviour repaired), `refactor` (same behaviour, different code), `docs` (README, `AGENTS.md`, `CLAUDE.md`, comments), `chore` (build, deps, batch files, config, releases, cleanup).
  - Scopes: the area of the repo - a flow folder (`comedy`, `img2video`, `stickers`, `characters`, `caricatures`, `vectorize`, `soundfx`, `topvideos`), `gui`, `core`, `media`, `tools`, `coding`, `models`, `common`, `config`, `release`, `ci`, `deps`, `docs`.
  - Lowercase after the colon, no trailing period, imperative ("add", "fix", "drop"), one line. Put the *why* in the body when it is not obvious.
- Author and committer are `PXNX <PXNX@users.noreply.github.com>` (`git config --local user.name/user.email`). Never let another identity leak into history; if a commit shows the wrong author, rewrite it instead of leaving it.
- The rules from "Concurrent sessions" still apply to every one of these commits.
