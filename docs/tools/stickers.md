# Stickers / Animate Stickers

**GUI:** Studio > Create > *Stickers* and *Animate stickers* ·
**Python:** `workflows/stickers/make_stickers.py`, `workflows/stickers/animate_stickers.py` ·
**Models:** a stylize engine (below); Wan 2.2 5B for animation

## Stickers

A photo of an animal or person becomes a batch of transparent WebP reaction stickers with a
short caption. Pipeline per sticker: the vision LLM picks a reaction/expression and optional
text, ComfyUI stylizes the subject (optional), rembg cuts it out, then a white die-cut outline
and text are composed into a 512x512 transparent WebP.

| Option | Default | Meaning |
|---|---|---|
| `image` | required | photo of the animal/person |
| `--count` | `3` | number of stickers |
| `--lang` | `English` | caption language |
| `--text` | repeatable | own caption instead of the LLM |
| `--no-text`, `--with-text` | off | no caption / force one |
| `--engine` | `iris3b` | stylize engine |
| `--strength` | `0.55` | img2img denoise (`sdxl`/`photomaker` only) |
| `--no-stylize` | off | skip ComfyUI, only cut out the photo |
| `--seed` | random | seed |
| `--brand-kit` | empty | logo/handle overlay |
| `--out` | `stickers/out` | one subfolder per input image |

Engines (`ENGINES` in `src/gui/src/flows/stickers.rs`): `iris3b` (default, small,
experimental), `flux1` (FLUX.1 schnell, works), `sdxl` and `photomaker` (broken on this ComfyUI
build), `qwen-image21`, `flux2-klein` (large edit models). The needed ComfyUI models come from
`models.json` (`FLUX1`, `iris3b-gguf-q4ks`, ...).

Output: `stickers/out/<photo>/<photo>_sticker_N.webp`, `stickers.json`, `layers/` with the
separate character/text PNGs.

## Animate stickers

Turn finished stickers into looping Telegram video stickers (WebM VP9 with transparency, 512 px
long side, max 3 s, max 30 fps, max 256 KB, no audio). Each input gets a looping `<name>.webm`
next to it (or in `--out`).

| Option | Default | Meaning |
|---|---|---|
| `inputs` | required | sticker `.webp`/`.png` files or folders |
| `--mode` | `ai` | `ai` (Wan 2.2 animates the pose) or `loop` (bend the body, no GPU) |
| `--motion` | `auto` | loop motion when not `ai` |
| `--seconds` | `3.0` | clip length, max 3 |
| `--no-pingpong` | off | do not play forth and back |
| `--prompt` | empty | override the motion prompt |
| `--steps`, `--seed` | `20`, `0` | AI sampling |
| `--brand-kit` | empty | logo/handle overlay |
| `--out` | next to input | output folder |

`ai` mode needs the Wan 2.2 5B models (`WAN5B`) and takes minutes per sticker on 6 GB VRAM;
`loop` is the quick CPU fallback.

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\stickers\make_stickers.py photo.jpg --count 4 --lang German
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\stickers\animate_stickers.py stickers\out\photo --mode loop
```
