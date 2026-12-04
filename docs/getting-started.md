# Getting started

## Requirements

- Windows 10/11
- [Git for Windows](https://git-scm.com/download/win)
- winget
- NVIDIA GPU recommended for ComfyUI/LLM flows (RTX 2060 6 GB is the baseline target)

## Fresh clone

```bat
git clone https://github.com/PXNX/local-llm.git
cd local-llm
setup.bat
0-download-all.bat
```

`setup.bat` installs tools/config. `0-download-all.bat` downloads/resumes models (large, resumable).

## Run the GUI

- Download `local-llm.exe` from [GitHub Releases](https://github.com/PXNX/local-llm/releases).
- Or build locally:

```bat
cd src/gui
cargo build --release --locked
```

The exe is at `gui	arget
elease\local-llm.exe`. It can be placed next to the repo or will ask for the repo location.

## Model storage

All model data is routed through `MODELS_DIR` (`.env`, empty = `models\` in repo). Configure in GUI Settings > Model storage. See [Models and storage](models-and-storage.md).
