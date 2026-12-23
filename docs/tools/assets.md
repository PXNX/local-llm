# Asset Library / Tagger

**GUI:** Studio > Tools > *Asset Library / Tagger* · **Rust:** `src/services/media/src/assets.rs` ·
**Python:** `workflows/assets/scan_assets.py` · **CLI:** `local-llm-tools asset-scan` ·
**Models:** none

Scan output folders, collect file metadata and inferred tags, optionally hash files to find
exact duplicates, and write JSON/CSV/Markdown manifests.

## Inputs / outputs

- Input: one or more folders (empty = repo root); optional extension filters.
- Output folder: default `assets/out`.
- Outputs: `assets_manifest.json`, `assets_manifest.csv`, `assets_manifest.md`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--scan-dir` | repeatable, empty = root | folders to scan |
| `--ext` | repeatable | only these extensions, e.g. `.mp4` or `png` |
| `--limit` | `0` | max files (`0` = all) |
| `--hash` | off | compute sha256 for duplicate detection |
| `--hash-limit-mb` | `512` | skip hashing larger files |
| `--out` | empty | output folder |

Tags come from the extension (video, audio, image, captions, json) and from keywords in the
file name (thumbnail, storyboard, qa_report, brand, character, scene, ...).

## Example

```bat
local-llm-tools asset-scan --scan-dir workflows --ext .mp4 --hash --out assets/out
```

The GUI form (scan dirs, extensions, limit, hash, hash limit, output folder) runs the native
tool when it is built, the Python script otherwise.
