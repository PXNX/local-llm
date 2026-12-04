# Development

## Repo layout

See `AGENTS.md` for repository conventions. Key areas:

- `src/gui/` - Rust/egui GUI
- `common/` - shared Python helpers
- flow dirs - `workflows/img2video/`, `workflows/stickers/`, `workflows/comedy/`, `workflows/topvideos/`, etc.
- `models.json` - model catalog
- `config/` - LLM/MCP/router configs
- `.github/workflows/gui.yml` - GUI CI and release publishing

## Checks

GUI:

```bat
cd src/gui
cargo clippy --release --locked -- -D warnings
cargo test --release --locked
cargo build --release --locked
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

- Use `release.bat [patch|minor|major|X.Y.Z[-pre]]` (or equivalent release.sh flow) on `main`.
- CI publishes GitHub release when `src/gui/Cargo.toml` version has no existing release.
- Release assets should include the Windows exe; changelog notes come from `docs/releases/vX.Y.Z.md`.
