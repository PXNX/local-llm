# Image / Text to Video

**GUI:** Studio > Create > *Image / text to video* · **Python:** `workflows/img2video/make_video.py` ·
**Graph:** `workflows/img2video/img2video_workflow_api.json` ·
**Models:** Wan 2.2 5B (`WAN5B`: `wan22-5b`, `umt5-xxl`, `wan22-vae`)

Animate a still image into a short MP4 clip, or make a clip from a description alone, with Wan
2.2 TI2V 5B in ComfyUI (the same model does both). The LLM writes the detailed motion/video
prompt when you do not.

## Inputs / outputs

- Input: an image (jpg/png/webp) or `--text` (no image).
- Output folder: default `img2video/out`.
- Output: `<image or text>_<seed>.mp4` (H.264, 24 fps).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `image` | optional | start image |
| `--text` | none | text-to-video description |
| `--exact` | off | use the text as the prompt unchanged |
| `--aspect` | `16:9` | shape for text-to-video |
| `--prompt` | repeatable | own motion prompt per clip |
| `--count` | `1` | number of clips |
| `--seconds` | `3` | clip length (~5 max on 6 GB VRAM) |
| `--size` | `832` | long side in pixels |
| `--res` | none | `480p`/`720p` native; above 720p the clip renders at 720p then upscales; overrides `--size` |
| `--steps`, `--cfg` | `20`, `5.0` | sampling |
| `--seed` | random | seed |
| `--backend` | `wan` | `wan` (ComfyUI) or `blender` (3D render via Blender CLI) |
| `--brand-kit` | empty | logo/handle overlay |
| `--out` | `img2video/out` | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\img2video\make_video.py photo.jpg --prompt "the dog wags its tail, slow zoom in" --seconds 3
```

The GUI form exposes the same fields (image or text, prompts, count, seconds, resolution,
steps, cfg, seed, backend, output folder).
