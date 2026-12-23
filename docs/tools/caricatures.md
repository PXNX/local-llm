# Caricatures / Objects

**GUI:** Studio > Create > *Caricatures* and *Objects* ·
**Python:** `workflows/caricatures/make_caricatures.py` ·
**Models:** FLUX.1 schnell (`FLUX1`) or Iris-3B (`iris3b-gguf-q4ks`), see `models.json`

Draw famous people (or yourself, from a photo) as flat 2D political-cartoon caricatures in
several expressions - or objects/buildings (S-400, refinery, Kremlin, oil tanker) in several
views/states. Optionally save transparent PNG cutouts and traced SVGs.

Pipeline per subject: optional vision-LLM description (for `--photo`), ComfyUI draw
(FLUX.1 schnell text-to-image for known names, img2img from the photo otherwise), rembg cutout
(`--cutout`), vtracer SVG (`--vectorize`).

## Inputs / outputs

- Input: names (`--who`), things (`--thing`), or one photo (`--photo`).
- Output folder: default `caricatures/out`.
- Output: `caricatures/out/<name>/<name>_<variant>_<seed>.png` (+ `_cutout.png`, `_cutout.svg`).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--who` | repeatable | famous person to draw |
| `--thing` | repeatable | object/building to draw |
| `--photo` | none | photo of a person to caricature |
| `--name` | photo file name | folder/file name for `--photo` |
| `--features` | empty | extra look hints added to the prompt |
| `--strength` | `0.75` | img2img strength for the photo |
| `--engine` | `flux1` | `flux1` or `iris3b` |
| `--variant` / `--expression` | engine defaults | repeatable expression/view |
| `--count` | engine default | variations per variant |
| `--cutout` | off | also save a transparent PNG |
| `--vectorize` | off | also trace an SVG |
| `--seed` | random | seed |
| `--out` | `caricatures/out` | output folder |

The GUI form (people/things lists, photo, features, built-in and custom variants, engine,
cutout/vectorize, seed, output) runs the Python script through ComfyUI's embedded Python.
