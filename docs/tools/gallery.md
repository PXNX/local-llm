# Gallery Export

**GUI:** Studio > Publish > *Gallery Export* · **Rust:** `src/services/media/src/gallery.rs` ·
**Python:** `workflows/gallery/make_gallery.py` · **CLI:** `local-llm-tools gallery` ·
**Models:** none

Scan a folder of media and write a browsable, self-contained HTML gallery with thumbnails and
previews, plus a JSON manifest.

## Inputs / outputs

- Input: a folder to scan (images, videos, audio, other files).
- Output folder: default `gallery/out`.
- Outputs: `gallery.html` and `gallery_manifest.json`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--scan-dir` | required | folder with media/assets |
| `--title` | `Asset Gallery` | page title |
| `--limit` | `500` | maximum items |
| `--out` | empty | output folder |

The GUI and the Python script default to title `Asset Gallery` and limit `500`; the Rust
`Options` defaults are `local-llm gallery` and `200`.

## Example

```bat
local-llm-tools gallery --scan-dir assets/out --title "My assets" --out gallery/out
```

The GUI form (scan folder, title, limit, output folder) runs the native tool when it is built,
the Python script otherwise.
