# Development

## Repo layout

See `AGENTS.md` for repository conventions. Key areas:

- `src/` - Rust workspace: the GUI package at the root plus `services/` (`core/`, `media/`, `mock/`, `tools/`)
- `common/` - shared Python helpers
- flow dirs - `workflows/img2video/`, `workflows/stickers/`, `workflows/comedy/`, `workflows/topvideos/`, etc.
- `models.json` - model catalog
- `config/` - LLM/MCP/router configs
- `.github/workflows/gui.yml` - GUI CI and release publishing

## Settings files

- General: `%APPDATA%\local-llm-gui\config.json` (theme, sounds, preferences, workspace registry, history).
- Per workspace: `<workspace>\.local-llm\workspace.json` (assets/exports folders, notes, editing mode).
- `LOCAL_LLM_GUI_CONFIG` overrides the general file path for isolated runs.

## Checks

Workspace:

```bat
cd src
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p local-llm-gui
```

Python (touched scripts):

```bat
ComfyUI_windows_portable\python_embeded\python.exe -m py_compile <files>
```

## Commits

- Commit feature-by-feature.
- Commit only your own changes.
- Follow `type(scope): summary` messages.
- Author/committer: `PXNX <PXNX@users.noreply.github.com>`.

## Releases

- Use `release.sh [patch|minor|major|X.Y.Z[-pre]]` on `main`.
- CI publishes the GitHub release when `src/Cargo.toml` has no release yet.
- Release assets should include the Windows exe; changelog notes come from `docs/releases/vX.Y.Z.md`.
