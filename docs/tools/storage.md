# Storage

**GUI:** Models > Storage · **Code:** `src/services/core/src/paths.rs`, `src/models/store.rs`, `common/storage.py`

One models folder for every tool. `MODELS_DIR` is read from the environment first, then the
repo's `.env`, else it is `<repo>/models`. A relative value is resolved inside the checkout.
Rust uses `local_llm_core::Repo::models_dir`; Python uses `common/storage.py`.

## Layout

```
MODELS_DIR/
  diffusion_models/  vae/  text_encoders/  checkpoints/  ...   ComfyUI folders, directly inside
  ollama/            # OLLAMA_MODELS
  huggingface/       # HF_HOME
  torch/             # TORCH_HOME (Demucs, ...)
  u2net/             # U2NET_HOME (rembg)
  kokoro/            # Kokoro TTS model + voices
  .trash_gui/        # items deleted from the Storage tab (undo window)
```

ComfyUI checkpoints sit directly in the folder so ComfyUI can use it as its models folder; the
other tools get their own subfolder. Every child process gets `MODELS_DIR`, `OLLAMA_MODELS`,
`HF_HOME`, `TORCH_HOME` and `U2NET_HOME` set (`paths::models_env`).

## Old stores

`paths::old_stores` knows where models used to live and the GUI offers to move them into the one
folder:

- `ComfyUI_windows_portable/ComfyUI/models` (ComfyUI)
- `workflows/comedy/models`, `comedy/models` and `<repo>/kokoro` (Kokoro)
- `~/.ollama/models` or `OLLAMA_MODELS` (`blobs/`, `manifests/`) (Ollama)
- the Hugging Face cache `hub/`, the torch hub and `~/.u2net` (rembg)
- a previous models folder, if `MODELS_DIR` was changed

Only the model stores of the shared caches are moved - tokens and settings stay where other
programs expect them.

## Safe delete and move

The Storage tab has dry-run previews for delete and move. Deleted items go to `.trash_gui` and
can be undone within the GUI session window (30 minutes). Deleting shared files or hard links
warns first. Duplicate detection uses size + sha256; files with the same hash can be
hard-linked into one copy instead of downloaded twice.

## Related

- [models.md](models.md) - the catalog and download queue.
- [../models-and-storage.md](../models-and-storage.md) - the longer guide.
