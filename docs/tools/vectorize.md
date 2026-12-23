# Vectorize

**GUI:** Studio > Create > *Vectorize* · **Python:** `workflows/vectorize/trace_svg.py` ·
**Models:** none (vtracer runs locally)

Trace a PNG/JPG raster image into an SVG: color regions with curve-fitted outlines, similar to
vectorizer.ai or Vector Magic. Fully local, no ComfyUI or Ollama.

## Inputs / outputs

- Input: one image.
- Output: by default `<input>.svg` next to the input; `--out` picks a file, `--out-dir` a folder
  (`<input name>.svg` inside it).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `image` | required | image to trace |
| `--style` | `photo` | `photo`, `logo` or `sketch` (vtracer curve-fitting presets) |
| `--mode` | `color` | `color` or `bw` |
| `--out` | none | output `.svg` file |
| `--out-dir` | none | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\vectorize\trace_svg.py sticker.png --style logo --out sticker.svg
```

The GUI form (image, style, mode, output) runs the Python script. Caricatures and Characters can
also write SVGs as part of their own runs.
