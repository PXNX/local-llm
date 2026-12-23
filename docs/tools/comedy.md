# Comedy Sketch

**GUI:** Studio > Create > *Comedy sketch* · **Python:** `workflows/comedy/make_comedy.py` ·
**Helpers:** `writer.py`, `cast.py`, `voice.py`, `timeline.py`, `scene.py`, `render.py`, `sound.py`, `score.py`, `library.py`, `face.py`, `face_rig.py` ·
**Models:** LLM, TTS (Kokoro by default), optional FLUX.1 for missing drawings

Political comedy cartoon sketches in freeonis style: an LLM writes the sketch, the caricature
and object flows provide the cast, a local TTS speaks the lines, and everything is animated as a
cutout cartoon - talking squash & stretch, wide shots and close-ups, entrances, jumps, falls,
drones hitting refineries, explosions, subtitles and an end card.

Pipeline: `write` (LLM -> editable `script.json`) -> `cast` (existing drawings, missing ones
drawn with FLUX.1 in ComfyUI, else placeholders) -> `voices` -> `timeline` -> `sound mix` ->
`render` (parallel H.264 chunks) -> MP4 + thumbnail. Preview is 480p/30 fps, the final render
1080p/60 fps.

## Inputs / outputs

- Input: `--topic` for a new sketch, or `--script` for an existing `script.json`.
- Output folder: default `comedy/out` (an existing script renders into its own folder).
- Outputs: `comedy/out/<title>/<title>.mp4` (+ `_preview.mp4`, `_thumbnail.jpg`,
  `script.json`, `script.txt`).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--topic` | none | what the sketch is about |
| `--script` | none | render this script.json instead of writing one |
| `--cast` | repeatable | character to use, e.g. `--cast Trump` |
| `--personality` | repeatable | `NAME=TEXT` personality |
| `--lang` | `English` | dialogue language |
| `--seconds` | `60` | rough length |
| `--preview` | off | quick 480p/30 fps render |
| `--format` | `landscape` | `landscape` or `vertical` |
| `--write-only` | off | only write script.json/.txt |
| `--no-generate` | off | never draw missing assets |
| `--use-screenshots` | off | use Characters screenshots as the cast |
| `--save-cast` / `--no-library` | off | keep this cast in the library / ignore it |
| `--new-backgrounds` | off | redraw backgrounds |
| `--force-rerender`, `--rerender-scenes` | off, empty | re-render everything or selected scene numbers |
| `--voice-engine` | `auto` | `auto`, `kokoro`, `sapi`, `hf`, `breeze` |
| `--tts-model` | none | model for the `hf` engine |
| `--music` | `auto` | `auto`, `calm`, `funny`, `none` |
| `--art` | `raster` | `raster` or `svg` |
| `--limbs` | off | animate the head separately from the body |
| `--no-subtitles`, `--no-end-card` | off | disable them |
| `--handle` | empty | channel name top right |
| `--brand-kit` | none | CI defaults |
| `--workers` | half the cores, max 6 | render workers |
| `--seed` | random | seed |
| `--out` | `comedy/out` | output folder |

Saved characters look and sound the same in every sketch (`comedy/library/characters.json`),
and each place's background is drawn once (`comedy/library/scenes/`). Re-rendering an edited
script only renders the changed scenes.

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\comedy\make_comedy.py --topic "Trump wants to buy Greenland" --preview
```

The GUI form exposes the same fields, keeps prompt history and saved presets, and can render an
edited `script.json` again.
