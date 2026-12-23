# Storyboard / Shotlist

**GUI:** Studio > Publish > *Storyboard / Shotlist* · **Python:** `workflows/storyboard/make_storyboard.py` ·
**Models:** none

Turn a script or topic into a scene-by-scene storyboard: a JSON shot list and a contact-sheet
PNG for a quick visual overview.

## Inputs / outputs

- Input: a script file (`txt`, `md`, `json`).
- Output folder: default `storyboard/out`.
- Outputs: the storyboard JSON and a contact sheet PNG.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | script file or text |
| `--title` | empty | storyboard title |
| `--out` | empty | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\storyboard\make_storyboard.py --input script.md --title "Episode 1"
```

The GUI form (script, title, output folder) runs the Python script.
