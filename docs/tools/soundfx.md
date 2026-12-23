# Sound Effects

**GUI:** Studio > Create > *Sound effects* · **Python:** `workflows/soundfx/generate_sfx.py` ·
**Models:** Demucs (torch hub, downloaded into the models folder's `torch/`)

Two tasks in one page:

1. **Generate effects** - procedural game/explosion sounds synthesized from noise and tone
   layers (numpy/scipy): `mine_explosion`, `shahed_impact` and `patriot_launch`, `--count`
   variations each. A supplied voice line is trimmed and normalized into `slava_ukraini.wav`.
2. **Isolate speech** - clean up recorded speech clips: Demucs vocal separation followed by a
   high-pass filter and a spectral noise gate.

## Inputs / outputs

- Inputs: optional voice recording, optional speech clips (`mp3`/`wav`/...).
- Output folder: default `soundfx/out`.
- Outputs: `<effect>_NN.wav`, `<clip>_speech.wav`, the voice line wav.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--count` | `3` | variations per generated sound |
| `--seed` | `0` | base random seed |
| `--voice` | empty | recorded voice line to trim/normalize |
| `--speech` | repeatable | clips to speech-isolate; with any, only these are processed |
| `--denoise` | `1.0` | spectral-gate strength for speech |
| `--out` | `soundfx/out` | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\soundfx\generate_sfx.py --count 2
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\soundfx\generate_sfx.py --speech recording.mp3 --denoise 0.7
```

The GUI form (task radio, voice/speech files, count, seed, denoise, output folder) runs the
Python script.
