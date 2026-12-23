# Models Manager

**GUI:** Models (navigation) · **Code:** `src/gui/src/app/models_page.rs`, `src/gui/src/models/`

Everything around the model files: what the app expects, what is on disk, what to download,
where it lives and which model servers are running. The page has four tabs (the last one is
remembered in the settings file): **Overview**, **Models**, **Storage**, **Processes**.

## Catalog

The catalog comes from `models.json`, embedded into the exe:

- `comfy` - ComfyUI weights (`id`, `group`, `used_by`, `dir`, `file`, `size`, `url`, `sha256`,
  optional `gated`, `note`, `params`, `ram_gb`, `vram_gb`).
- `ollama` - Ollama models (`model`, `group`, `used_by`, `size`, `suggested`, `params`, `ram_gb`,
  `vram_gb`).
- `local` - other files kept in a models subfolder (`dir`, `file`, ... e.g. Kokoro voices,
  `legacy_dir` for old locations).

For each entry the manager shows whether it is on disk and usable, and which flows use it.

## Downloads

The **Models** tab is a download queue: pick only what you need, pause/cancel, progress and
speed. Nothing is stored twice:

- a finished file gets a `<file>.done` marker (same convention as `download-models.sh`);
- a file already on disk under its upstream name or in another models folder is hard-linked;
- ComfyUI files and Ollama blobs with the same sha256 are hard-linked into one copy.

## Storage and processes

See [storage.md](storage.md) for the folder layout, old stores, trash/undo and safe delete/move.
The **Processes** tab is the model process manager: start/stop Ollama (with its log), start and
check ComfyUI, and refresh/start/load/unload/stop the llama.cpp router.

## Related files

- `models.json` - the manifest (also embedded in the GUI).
- `models/` - the default `MODELS_DIR`.
- `download-models.sh` - the shell downloader for ComfyUI models.
- `src/gui/src/models/download.rs` and `store.rs` - download queue and on-disk store.
