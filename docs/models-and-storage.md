# Models and storage

## Single model root

`MODELS_DIR` is the canonical model root. Empty means `models\` in the repo. GUI and scripts route model paths through this.

Typical layout:

- ComfyUI model dirs directly in `MODELS_DIR` (`checkpoints/`, `diffusion_models/`, `text_encoders/`, `vae/`, ...)
- `ollama/` for Ollama
- `huggingface/`, `torch/`, `u2net/`, `kokoro/`, `tts/` for other tools

## Model manager

The Models page provides:

- Catalog status and downloads
- Size on disk vs downloadable size
- Download only what a selected flow needs
- Verify sha256 for catalog models with known hashes
- Same-size duplicate heuristic and background content-hash duplicate scan
- Storage overview and old-store move offers

## Safe operations

- **Dry run**: available for delete and move operations.
- **Trash/undo**: file/path deletes can be moved to `models/.trash_gui` with GUI undo window.
- **Warnings**: shared/hard-linked/duplicate warnings shown before delete.
- **Permanent delete**: still available explicitly; use with care.

## Hash verification

- ComfyUI and local catalog models with `sha256` can be verified from the GUI.
- Content-hash duplicate scan computes sha256 for candidate duplicate files and groups exact matches.
