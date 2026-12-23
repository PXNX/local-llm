# Local AI: images, video (ComfyUI) and coding LLM (Ollama + OpenCode/Pi in T3 Code)

Hardware: RTX 2060 Laptop (6 GB VRAM), 16 GB RAM, i7-10750H. Hardware benchmarks and deployment guidance: https://llmdev.guide/

## Screenshots

One window for the whole studio (v0.19.0, dark theme):

| | |
|---|---|
| <img src="docs/screenshots/home.png" width="580" alt="Home"><br><sub>**Home** - quick start, featured workflows and system status</sub> | <img src="docs/screenshots/studio.png" width="580" alt="Studio"><br><sub>**Studio** - every flow by category, searchable</sub> |
| <img src="docs/screenshots/editor.png" width="580" alt="Video editor"><br><sub>**Video editor** - timeline with a crossfade, markers and live meters</sub> | <img src="docs/screenshots/models.png" width="580" alt="Models"><br><sub>**Models** - one models folder: downloads, storage, processes</sub> |
| <img src="docs/screenshots/coding.png" width="580" alt="Coding"><br><sub>**Coding** - local models for T3 Code, OpenCode and Pi, plus the llama.cpp router</sub> | <img src="docs/screenshots/docs.png" width="580" alt="Docs"><br><sub>**Docs / Guides** - the docs embedded in the app</sub> |

More pages (Preferences, the interactive tutorials, the editor with real media) are in the [GUI guide](docs/gui.md).

## Setup (fresh clone)
Requires Windows 10/11, [Git for Windows](https://git-scm.com/download/win) and winget.
```bat
git clone https://github.com/PXNX/local-llm.git
cd local-llm
setup.bat          & rem Ollama, OpenCode, Pi, ComfyUI portable + GGUF node + rembg, OpenCode + Pi config
0-download-all.bat & rem all models (~100 GB, resumable)
```
Not in git (installed by the scripts): `ComfyUI_windows_portable/` and all models.
The OpenCode config template is `config/opencode.json`, the Pi ones `config/pi-models.json` + `config/pi-settings.json` + the Pi extensions `config/pi-ollama-schema-fix.ts` and `config/pi-local-tools.ts`; OpenCode plugin `config/opencode-local-tools.ts`; llama.cpp router presets `config/llama-models.ini`.

All models live in **one folder**: `MODELS_DIR` in `.env` (empty = `models\` in this folder; GUI: Settings > Model
storage). ComfyUI's folders (`checkpoints\`, `diffusion_models\`, `text_encoders\`, `vae\` ...) sit directly in it,
the other tools in subfolders: `ollama\` (`OLLAMA_MODELS`), `huggingface\` (`HF_HOME`: OWLv2 + CLIP of the characters
flow and the llama.cpp router's GGUFs), `torch\` (`TORCH_HOME`: Demucs), `u2net\` (`U2NET_HOME`: rembg), `kokoro\`
(comedy voices) and `tts\` (the GPU voice models of the comedy flow, one folder per checkpoint). Every `.bat` calls
`common\models-env.bat`, the Python flows `common/storage.py` (via `import common`), and the GUI passes the same
variables to Ollama, ComfyUI and the flows; `start-comfyui.bat` starts ComfyUI with `--models-directory` and still
finds files left in `ComfyUI\models` (`config/comfyui-old-models.yaml`). `setup.bat` and the GUI also save
`OLLAMA_MODELS` as a user variable; the Ollama tray app keeps its own location (Settings > Model location), set it to
`models\ollama` and restart it. Models from older
setups (ComfyUI's own folder, `%USERPROFILE%\.ollama\models`, the Hugging Face / torch hub caches, `~\.u2net`,
`comedy\models`, `kokoro\` in the repo root) are offered to be moved on the GUI's Models page (the Start page flags
them too); `download-models.sh` moves ComfyUI files over by itself.

## GUI - one window for all flows (`src/`)
`local-llm.exe` runs every flow below with a form instead of command-line options. Download it from the
[GitHub releases](https://github.com/PXNX/local-llm/releases) (built by `.github/workflows/gui.yml` on every
semver tag `vX.Y.Z` - `release.sh [patch|minor|major|X.Y.Z[-pre]]` bumps `src/Cargo.toml`, builds the exe locally
with the release profile, then tags and pushes) or build it: `cd src && cargo build --release` -> `src\target\release\local-llm.exe`. Put it anywhere; it
finds this folder next to itself or asks for it (and can clone it on a fresh PC).
- **Start page**: setup checklist (ComfyUI/Python, NVIDIA driver >= 580, vision AI key, models, Telegram) with one-click fixes, a short line about what is running and CPU/RAM/GPU/VRAM usage.
- **Queue**: one flow runs at a time (the GPU gets everything). "Add to queue" works on any flow at any time - also the running one, e.g. a second sticker batch with other input; each waiting run keeps the settings it was added with. The Queue page shows the running run (progress, ETA, cancel), the waiting runs (reorder, remove, clear) and the runs finished this session with their result; the top bar has one compact progress indicator that links there.
- **Flows**: when a flow is picked, missing `.env` values and models are asked for right away. The Run area shows the Run / Add to queue button, how many runs of this flow are waiting, and the flow's latest run: progress (item x/y, ComfyUI sampler steps), elapsed time and ETA next to Cancel; every log line is timestamped and the run starts by logging its exact command line (also copyable); the log shows colors, and links / file paths in it are clickable (Top 5 prints the `t.me` link of every post).
- **Coding**: Speed/Quality toggle and setup buttons (build an Ollama variant from a model that is already on disk - nothing is downloaded), plus a llama.cpp card: starts `llama serve` hidden in the background, loads the GGUF model, unloads or stops it again, and writes the `llama-cpp` provider into Pi/OpenCode (and enables Pi in T3 Code). The router uses the one models folder (`HF_HOME`), so its GGUFs live under `models\huggingface\`. A notification-area icon offers Open/Unload/Stop/Quit; the router is a separate process, so it keeps serving after the window closes. A Console card shows the command lines the GUI starts, what the router prints and Ollama's `server.log` (the editors keep their own console). **Flows use** picks the flow LLM: the tuned Ollama model, OpenCode Zen (deepseek flash), the llama.cpp router or OpenRouter.
- **Models**: everything the flows need, what is on disk, resumable downloads with progress - ComfyUI checkpoints, Ollama models, and other local model files the flows manage themselves (e.g. the comedy flow's Kokoro TTS voices). Nothing is fetched twice: `.done` markers (same as `download-models.sh`), hard links for files that exist under another name, and ComfyUI files that are byte-identical to an Ollama blob are shared (sha256). Everything is in the one models folder, on any drive (Settings > Model storage); files still in old places (ComfyUI's own folder, Ollama's default folder, the Hugging Face / torch / rembg caches, `comedy\models`, a previous models folder) are listed with a "Move them" button (instant on the same drive).
- Starts Ollama/ComfyUI when a flow needs them (Ollama with low-VRAM settings), runs itself at below-normal priority and draws nothing while idle, so the models get the machine.
- **Desktop shortcut**: Settings > Installation > *Create desktop shortcut* puts `local-llm.lnk` (with the app icon, started in this folder) on the Desktop, also a OneDrive-redirected one; `setup.bat` does the same when `src\target\release\local-llm.exe` exists. The icon source is `src/assets/icon.svg` (`src/assets/make_icon.py` regenerates `icon.ico`/`icon.png`).
- GUI settings live in `%APPDATA%\local-llm-gui\`, keys in the git-ignored `.env` - nothing private is committed.

## Vision AI: OpenRouter (free), OpenCode Zen (free, no key) or local Ollama
Captions (stickers), clip ratings (top 5), looks (caricatures) and motion prompts (image to video) all go through
`common/llm.py`. Set in `.env` (or in the GUI's Settings):
```
LLM_PROVIDER=openrouter             # or opencode, or ollama
OPENROUTER_API_KEY=sk-or-v1-...     # https://openrouter.ai/keys
OPENROUTER_MODEL=nvidia/nemotron-3.5-super-vl:free
OPENROUTER_FALLBACKS=dots-studio/dots-3-note-preview:free,google/gemma-4-31b-it:free,nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free
LLM_LOCAL_FALLBACK=1                # when every OpenRouter model fails: local OLLAMA_MODEL (qwen3-vl:4b)
```
Free models are often rate limited; up to 3 fallbacks are tried in order, then the local model. OpenRouter needs no
GPU memory, so ComfyUI keeps its models loaded between runs.
OpenRouter retires free ids every few weeks: a dead id answers with `400 ... is not a valid model ID` (or `404 no
longer available`), and `common/llm.py` then skips it and names the free vision models that still work in the error.
Settings > OpenRouter lists them ("List free vision models") and warns when the saved id is gone. Free requests are
capped per day (`free-models-per-day`, 50 without credits), after which every free model answers 429 until the next
day - "Check key" shows how many are left.

`LLM_PROVIDER=opencode` uses the free [OpenCode Zen](https://opencode.ai/zen) models without any key
(default `OPENCODE_MODEL=opencode/deepseek-v4.1-flash-free`; `opencode/nemotron-3.5-super-vl-free` sees images, others e.g.
`opencode/mimo-v2.6-flash-free`, list: http://127.0.0.1:8000/v1/models). They go through **opencode-wrap**
(`opencode-wrap/server.ts`, a Bun port of [OpenCode-Wrap](https://github.com/Fast-Editor/OpenCode-Wrap) for the
OpenCode 2 server API): an OpenAI-compatible API at http://127.0.0.1:8000/v1 (`OPENCODE_WRAP_URL`) in front of
`opencode serve`. `common/llm.py` starts it when needed, it starts OpenCode 2 itself; `opencode-wrap.bat` runs it in a
window, e.g. for other tools. `LLM_LOCAL_FALLBACK=1` falls back to the local Ollama model here too.
- **OpenCode 2** is tagged upstream but not on npm yet (`opencode-ai` is 1.x). `opencode-wrap\install-opencode2.bat`
  (called by `setup.bat`, also the OpenCode for T3 Code) builds the latest `v2.x` tag with Bun into one native binary,
  `%USERPROFILE%\.opencode2\bin\opencode.exe` (re-run to update; `OPENCODE_BIN` points elsewhere).
- Zen's free tier only answers requests from inside OpenCode, so the wrapper uses throwaway sessions: plain prompts go
  through the session `generate` route (one model call, no agent loop, nothing executed, ~1-2 s); streamed requests and
  images use the session prompt with live text deltas from `/api/event`. Images become temp files (`file://`
  attachments reach the model as images). OpenCode keeps its tools in those requests (the free tier wants them), so the
  serve runs in an empty folder (`%TEMP%\opencode-wrap`, `WRAP_CWD`).
- Endpoints: `GET /health`, `GET /v1/models`, `POST /v1/chat/completions` (`stream`, `tools`/`tool_choice` as
  fenced tool-call blocks, `response_format`, `stop`, `max_tokens`, `image_url` parts). Other env vars: `WRAP_PORT`,
  `WRAP_MODEL`, `OPENCODE_PORT` (4100), `OPENCODE_BASE` + `OPENCODE_PASSWORD` for an existing `opencode serve`,
  `WRAP_OCO_TIMEOUT_MS`.

## Documentation

Detailed docs are in [`docs/`](docs/README.md): [Getting started](docs/getting-started.md), [GUI](docs/gui.md), [Flows](docs/flows.md), [Models & storage](docs/models-and-storage.md), [Development](docs/development.md). Release notes: [`CHANGELOG.md`](CHANGELOG.md).

## Quick start - one .bat per flow
| File | What it does |
|---|---|
| `setup.bat` | One-time install of the tools (see above) |
| `0-download-all.bat` | Downloads/resumes all models (Ollama + ComfyUI). Safe to re-run. |
| `1-image-video-comfyui.bat` | Frees VRAM (stops Ollama models), starts ComfyUI, opens the browser |
| `2-stickers.bat` | Image -> 3 transparent WebP stickers of the pictured animal/person acting out reactions, no text by default (`--with-text` adds a short one). Drag & drop an image onto it or double-click and pick one. Starts Ollama + ComfyUI automatically. Result: `stickers\out\<image name>\` |
| `3-coding-llm-t3code.bat` | Opens T3 Code with the free cloud model `opencode/deepseek-v4.1-flash-free` (OpenCode Zen, no key, no GPU). `3-coding-llm-t3code.bat opencode/mimo-v2.6-flash-free` for another Zen model; a local model like `qwen3:8b` / `gpt-oss:20b` starts Ollama and preloads it; `... qwen3:8b cli` for OpenCode in the terminal |
| `opencode-wrap.bat` | OpenAI-compatible API for the free OpenCode Zen models at http://127.0.0.1:8000/v1 (see Vision AI); the flows start it by themselves with `LLM_PROVIDER=opencode` |
| `4-vectorize.bat` | PNG/JPG -> SVG vector trace (like vectorizer.ai / Vector Magic). Drag & drop an image onto it or double-click and pick one. Fully local (`vtracer`), no Ollama/ComfyUI needed. Result: an `.svg` next to the input image |
| `5-soundfx.bat` | Generates game sound effects: mine/Shahed explosions, a Patriot rocket-motor launch sound, and a processed "Slava Ukraini" voice line; `--speech clip.mp3` strips a recording down to speech only. Fully local (numpy/scipy synthesis, Demucs for speech), no Ollama/ComfyUI needed. Result: `soundfx\out\` |
| `6-characters.bat` | YouTube channel/playlist/video -> screenshots of the recurring characters in distinct poses/expressions, one folder per character. Double-click and enter a URL (default `@freeonis`). Fully local (yt-dlp + OWLv2 + CLIP). `--vectorize` (default in the launcher) also cuts out (rembg) and traces every screenshot to `*_cutout.svg`. Result: `characters\out\<name>\` |
| `7-caricatures.bat` | Famous people (`--who "Emmanuel Macron"`) or yourself (drag & drop a photo) as original flat 2D political-cartoon caricatures in 6 expressions, optionally transparent + SVG. Starts ComfyUI (+ Ollama for photos). Result: `caricatures\out\<name>\` |
| `8-objects.bat` | Objects/buildings (`--thing "S-400 air defense system"`, refinery, Kremlin, sea mine, oil tanker ...) in the same flat cartoon look, 4 views/states (side, 3/4, on fire, damaged), optionally transparent + SVG. Result: `caricatures\out\<thing>\` |
| `9-top5-videos.bat` | Today's videos from Telegram channels (`topvideos\channels.txt`, e.g. `@example_channel`) -> one countdown video "Top 5 Funniest/Cutest Videos of Today" from #5 to #1. Needs a Telegram API key (`.env`) and the vision AI (OpenRouter or Ollama, rates the clips). Fluent Emoji (Iconify) on the cards and thumbnail; every processed post is logged with its `t.me` link. Result: `topvideos\out\top5_<topic>_<date>.mp4` + a credits `.txt` |
| `10-image-to-video.bat` | Image -> short animated MP4 clip (the image is the first frame). Drag & drop an image onto it or double-click and pick one. The vision AI writes the motion prompt unless you give `--prompt`. `--res 480p|720p|1080p|1440p|4k` (above 720p the clip is upscaled from Wan's 720p maximum). Wan 2.2 TI2V 5B in ComfyUI (already downloaded), roughly 10-30 min per clip. Starts Ollama + ComfyUI automatically. Result: `img2video\out\` |
| `12-comedy.bat` | Topic -> political comedy cartoon sketch in the style of freeonis, **1080p 60 fps**: an LLM writes the sketch, the cast comes from the other flows (caricatures of flow 7, objects of flow 8, optionally the screenshots of flow 6, sounds of flows 5/9), local voices (Kokoro), cutout animation with cuts to close-ups, drones hitting refineries, explosions, subtitles. Double-click and enter a topic, or drag & drop a `script.json` onto it. Starts ComfyUI to draw missing caricatures. Result: `comedy\out\<title>\` |
| `12-comedy-preview.bat` | The same in **480p 30 fps** for a quick check of jokes and timing (doesn't start ComfyUI, missing drawings become placeholders). Then edit `script.json` and drag it onto `12-comedy.bat` |
| `13-media-qa.bat` | Media QA / delivery checks (ffprobe/ffmpeg): duration, streams, resolution/fps, loudness, silence, black frames. Writes JSON + Markdown report to `workflows/qa/out/`. |
| `14-audio-mix.bat` | Mix voiceover + music bed + SFX with sidechain ducking, fades, and loudness normalization (ffmpeg). |
| `15-thumbnail.bat` | Generate branded thumbnail/poster variants (YouTube, Shorts, square, Twitter) from title/background/brand kit. |
| `16-storyboard.bat` | Turn a script into storyboard JSON and a contact sheet PNG. |
| `17-asset-library.bat` | Scan output/asset folders, collect metadata/tags, detect duplicates, and write JSON/CSV/Markdown manifests. |
| `18-podcast.bat` | Turn a script into narrated audio with chapters, SRT, optional music bed, and loudness normalization. |
| `19-social-export.bat` | Export one video into social presets (vertical/square/landscape/portrait) with crop/pad, captions, title, and brand kit. |
| `20-captions.bat` | Generate/style captions (SRT/ASS), optional faster-whisper transcription, optional burn-in. |
| `21-localize.bat` | Translate SRT subtitles into target languages via LLM and produce localized SRT + manifest. |
| `22-pipeline.bat` | Run a JSON-defined sequence of local-llm scripts step by step with logs and report. |
| `23-gallery.bat` | Scan a folder and generate a browsable HTML gallery with thumbnails/previews. |
| `24-chapters.bat` | Detect scene changes/silences and generate chapter markers + YouTube chapters. |
| `25-compare.bat` | Compare two videos side-by-side or stacked with labels and audio selection. |
| `26-slideshow.bat` | Turn images/folders into a slideshow video with optional music, timing, and fit mode. |
| `27-extract-frames.bat` | Extract frames from video by interval/fps/scene and optionally build a contact sheet. |
| `28-trim.bat` | Trim/cut video by start/end/duration. |
| `29-merge.bat` | Merge/concat multiple videos in order. |
| `30-transform.bat` | Resize, crop, rotate, or flip video. |
| `31-speed.bat` | Change speed, reverse, or boomerang a video. |
| `32-overlay.bat` | Add text, logo, or image overlay to video. |
| `33-adjust.bat` | Adjust color, filters, fades, vignette, grayscale. |
| `34-audio-edit.bat` | Replace, mix, mute, or extract audio. |
| `35-video-editor.bat` | All-in-one video editor: trim, speed, transform, color, overlay, audio, export. |
| `11-animate-stickers.bat` | Stickers from Flow 2 -> animated Telegram video stickers (WebM VP9 with transparency, 512 px, max 3 s, max 256 KB). Drag & drop a sticker folder (`stickers\out\<image name>\`) or `.webp` files onto it, or double-click and pick a folder. Each character acts out its own pose (the raised paw waves, the hug squeezes tighter, the dancer dances ...) with Wan 2.2 in ComfyUI, roughly 5-15 min per sticker; `--mode loop` is a quick CPU-only fallback. Result: `<sticker>.webm` next to each sticker |

### Sticker options (`2-stickers.bat photo.jpg [options]`)
- `--count 5` number of stickers (each with a different reaction and pose; one character look and text style per batch)
- `--lang German` caption language
- `--with-text` the vision model adds a short reaction text ("Hi there!", "Nope" ...); without it the
  bat passes `--no-text` (the Python script itself still writes text unless `--no-text` is given)
- `--text "My text"` your own caption (repeatable, one per sticker), skips the LLM for text
- `--engine flux1` stylize engine, see below, default `iris3b`
- `--strength 0.4` closer to the original (0.3) ... freer cartoon (0.8), default 0.55 (`sdxl`/`photomaker` only)
- `--no-stylize` no ComfyUI, only cut out the original (works without the driver update)

Pipeline: `qwen3-vl:4b` (Ollama) describes the look of the animal/person in the photo (breed, colors,
markings, eyes ...) and picks a reaction per sticker - face plus body action to act it out (e.g.
"waving one paw with a big open-mouthed smile" for a greeting, optionally with a doodle like hearts or
zzz) plus a short text or none at all ("Hi there!", "Nope", "Thank youuuu" ...) - then ComfyUI draws
that same character as a near-photorealistic sticker acting out the reaction (`--engine`, below;
the photo only defines who to draw, not the composition), then rembg removes the background, the
colors are pulled toward the real subject cut out of the photo, then a white die-cut outline plus the text in rounded Fredoka (`workflows/stickers/fonts/`, OFL). All stickers of one
input share the seed and one text style (`TEXT_STYLES` in `workflows/stickers/make_stickers.py`), so a batch
reads as one sticker pack. Output: 512x512 WebP < 100 KB (WhatsApp/Telegram), one sticker per file, in
`stickers\out\<image name>\` plus a `stickers.json` with each sticker's text and pose and `layers\` (character and text separately, for Flow 11).

### Animated sticker options (`11-animate-stickers.bat <sticker folder or files> [options]`)
- Default: Wan 2.2 TI2V 5B in ComfyUI starts from the sticker's character layer and animates the action
  its pose implies - the LLM turns the pose in `stickers.json` ("waving one paw ...", "tightly hugging a
  small kitten ...") into a motion prompt ("the cat waves its raised paw side to side twice"). rembg cuts
  out every frame, the text layer is laid back on top (still), and the clip plays forth and back so it
  loops smoothly (`--no-pingpong` to turn that off). Roughly 5-15 min per sticker on the RTX 2060.
- `--prompt "the cat waves its raised paw"` your own action instead of the derived one
- `--seconds 3` clip length, max 3 (Telegram limit); `--steps 20`, `--seed 0`
- `--mode loop` quick fallback without GPU: the body is bent in a simple loop (`--motion sway`, `breathe`,
  `hop`, `tremble`, `dance`, `squeeze`; `auto` picks one from the pose)
- The `.webm` files are ready for Telegram's @Stickers bot (`/newvideo`); the encoder raises the
  compression until each file is under 256 KB.

Stylize engines (`workflows/stickers/sticker_workflow_*_api.json`, can also be dragged into ComfyUI):
| engine | needs | notes |
| --- | --- | --- |
| `flux1` | `flux1-schnell-Q4_K_S.gguf` + `clip_l.safetensors` + `t5-v1_1-xxl-encoder-Q5_K_M.gguf` + `ae.safetensors` (all already downloaded) | FLUX.1 schnell text-to-image from the vision model's look description, GGUF-quantized, fits the RTX 2060's 6 GB VRAM - SDXL is broken on this ComfyUI build (see Known issue below), FLUX.1 works |
| `sdxl` | `DreamShaperXL_Turbo_v2_1.safetensors` (already downloaded) | Fast SDXL img2img, but currently broken - flat gray output, see Known issue below |
| `photomaker` | same checkpoint + `models/photomaker/photomaker-v2.bin` (`0-download-all.bat` grabs it) | SDXL + PhotoMaker face-identity conditioning - best resemblance for the VRAM it costs, once SDXL is fixed |
| `qwen-image21` | `models/diffusion_models/qwen-image-2.1-UC-fp8.safetensors` (downloaded) + a Qwen3-VL-8B text encoder + the Qwen-Image 2.1 VAE (not downloaded yet, several more GB) | Native reference-image editing, best quality ceiling, but slow on 6 GB VRAM |
| `flux2-klein` | `models/diffusion_models/flux2-klein-base-9b-fp8.safetensors` + `models/vae/flux2_vae.safetensors` (downloaded) + a Flux.2 Klein Qwen3 text encoder (not downloaded yet) | FLUX.2's distilled edit model, also slow on 6 GB VRAM |
| `iris3b` (default) | `models/checkpoints/Iris-3B/Iris-3B-Q4_K_S.gguf` (downloaded) + the unofficial `ComfyUI-Iris-3B` custom node (`setup.bat` clones it) | Iris-3B pixel-space text-to-image, GGUF-quantized, no reference-image conditioning. The Qwen3-VL-4B-Instruct text encoder downloads itself via `transformers` on first use. Fits the 2060's 6 GB (unlike the un-quantized fp32 weights) since the whole quantized model is only ~1.7 GB, but neither it nor the text encoder use ComfyUI's VRAM/CPU streaming - full load, not partial. Unofficial, days old, experimental |

`qwen-image21` and `flux2-klein` are wired up but need the missing text-encoder (and for
`qwen-image21`, VAE) files placed by hand before they'll run - see the `--engine` help in
`workflows/stickers/make_stickers.py --help` for exact filenames/paths. `iris3b` also works for the caricature/object
flows below (`--engine iris3b`, text-to-image only there too).

### Vectorize options (`4-vectorize.bat photo.jpg [options]`)
- `--style photo` smooth curves for photos/gradients (default), `logo` crisp flat-color shapes, `sketch` preserves fine detail/lines
- `--mode color` full color (default), `bw` black & white silhouette
- `--out out.svg` output path (default: alongside the input, same name with `.svg`)

Pipeline: `vtracer` (Rust, pip-installed into ComfyUI's embedded Python) traces color regions and
fits curves/polygons to their outlines directly, no LLM or ComfyUI server involved.

### Character options (`6-characters.bat <url or video files> [options]`)
- `--max-videos 20` latest N videos per channel/playlist (default 10), `--max-duration 600` skips longer videos (compilations)
- `--interval 0.5` seconds between sampled frames (default 1), `--min-size 0.15` ignore small background characters
- `--dedupe 0.95` keep more similar poses (default 0.93), `--full-frame` save the whole frame instead of the crop
- `--only-known` only fill existing folders, `--reprocess` redo videos that were already processed

Pipeline: yt-dlp downloads the video stream (<=720p, no ffmpeg needed) into `characters\videos\`, frames
are sampled (near-identical frames skipped), OWLv2 detects characters, CLIP embeds the crops, crops
are clustered into characters and near-duplicate poses are dropped.

Naming: `characters\names.txt` lists the wanted characters (Zelensky, Trump, Macron, Xi Jinping, Putin,
Kim Jong Un, Merz, Khamenei); a folder is created for each. Only very recognizable caricatures are
auto-named (Trump is; the others usually are not). Everything else lands in `character_NN` folders:
**after a run, move/rename those into the named folders** (and delete misfits). In one uniform cartoon
style different characters look very similar to CLIP, so later runs only add a new cluster to an
existing folder when it is nearly identical (`--match 0.9`); otherwise you get a new `character_NN` to
merge by hand. Lowering `--match` merges more but files wrong characters (e.g. a blonde woman under Putin).

### Caricature / object options (`7-caricatures.bat` / `8-objects.bat`)
- `--who "Name"` / `--thing "object"` (repeatable), `--photo me.jpg --name Alex` caricature from a photo
  (qwen3-vl describes the look, FLUX.1 img2img), `--features "grey hair, glasses"` extra look hints
- `--variant "..."` own expressions/poses or views/states instead of the built-in list, `--count 3` fewer images
- `--strength 0.75` photo img2img: 0.5 close to the photo ... 0.9 free cartoon
- `--engine flux1` draw engine, default `flux1`; `--engine iris3b` uses the same GGUF Iris-3B setup as
  stickers (text-to-image only - a `--photo` is still described by the vision model, but the photo itself
  isn't used for conditioning, no img2img)
- `--cutout` transparent PNG, `--vectorize` SVG via vtracer ("logo" preset); `--vectorize` implies `--cutout`,
  and the launchers (7/8) trace to SVG by default. The cutout flood-fills the plain white background (keeps
  white parts inside the drawing, hard alpha for a clean trace) and falls back to rembg otherwise

The look is described in the prompt (flat 2D satire cartoon, big round head, thick outlines, pastel
colors, `workflows/caricatures/caricature_workflow_api.json`, can be dragged into ComfyUI); it draws new caricatures
and does not copy any channel's character designs.

**Known issue:** SDXL returns flat gray images in this ComfyUI install - the UNet's noise prediction
stays near zero at every sampling step, regardless of ComfyUI version, PyTorch version (tested
2.6.0 through 2.14.0), CUDA build, or attention backend; matches unresolved upstream issues
Comfy-Org/ComfyUI#13116 and #15137. FLUX.1/2 and Qwen-Image are unaffected (same GPU, same install),
so `2-stickers.bat` and flows 7/8 (`caricature_workflow_api.json`) use FLUX.1 schnell (~1-1.5 min per image on
the RTX 2060). Close other GPU users first (e.g. a loaded Ollama model: `ollama ps`), otherwise generation
crawls.

### Image-to-video options (`10-image-to-video.bat photo.jpg [options]`)
- `--prompt "the dog wags its tail, slow zoom in"` what should move and how the camera moves (English works best, repeatable, one per clip); without it `qwen3-vl:4b` looks at the image and writes one
- `--text "a red fox runs through deep snow at sunrise"` instead of an image: **text-to-video** with the same model
  (no extra download). The LLM turns the idea into detailed prompts, which Wan follows much better (`--exact` uses
  the text as it is); `--aspect 16:9|9:16|1:1|4:3|3:4` is the clip's shape. In the GUI: "Start from: a description"
- `--count 3` number of clips, each with its own prompt and seed
- `--seconds 3` clip length at 24 fps (default 3; ~5 s is the practical limit on 6 GB VRAM)
- `--size 832` long side in pixels, the aspect ratio follows the image (default 832 -> 832x480 for 16:9; `640` is faster)
- `--steps 20` sampling steps (12-15 is faster but blurrier), `--cfg 5` prompt strength, `--seed 42`

Pipeline: `qwen3-vl:4b` (Ollama, unloaded right after) describes the scene + one motion and camera move
-> the image is resized to the video size and encoded as the first latent frame (`Wan22ImageToVideoLatent`)
-> Wan 2.2 TI2V 5B generates the remaining frames (uni_pc, 20 steps, CFG 5, shift 8) -> H.264 MP4 at 24 fps,
plus a `.txt` with the prompt next to it. The workflow is `workflows/img2video/img2video_workflow_api.json` (can be
dragged into ComfyUI); the 5B fp16 model is bigger than the 6 GB VRAM and gets offloaded to RAM (`--lowvram`).

### Comedy sketch options (`12-comedy.bat` / `12-comedy-preview.bat`)
- `--topic "Putin explains the refinery fires"` what the sketch is about, `--cast Trump --cast Zelensky` who is in it
  (default: the LLM picks 2-3 fitting leaders), `--seconds 60` rough length, `--lang English` dialogue language
- `--script comedy\out\<title>\script.json` render an earlier (edited) script instead of writing a new one;
  `--write-only` only writes `script.json` + a readable `script.txt`. `comedy\example_script.json` is a ready example.
  Rendering a script again only renders the scenes that changed (the parts are kept in `<title>\_render\`), and a
  cancelled render continues where it stopped
- `--save-cast` keeps the sketch's characters (picture, personality, look, voice) in `comedy\library\characters.json`;
  later sketches reuse them by name, so a character looks and sounds the same in every video (GUI: "Add a saved
  character", the save icon on a character row). A place's background is drawn once and kept in
  `comedy\library\scenes\<place>.png` - put your own picture there to use it instead; `--new-backgrounds` redraws
  them, `--no-library` ignores the saved characters and backgrounds
- `--preview` 480p 30 fps (what `12-comedy-preview.bat` passes), default 1080p 60 fps; `--format vertical` 1080x1920 for Shorts
- `--no-generate` never draw in ComfyUI (placeholders for missing drawings), `--use-screenshots` fall back to the flow-6
  screenshots of the channel - those are freeonis' own character designs, fine for testing, not for publishing
- `--music calm|funny|none` quiet music bed that ducks under the dialogue, `--no-subtitles`, `--no-end-card`, `--handle @mychannel`
- `--voice-engine auto|kokoro|sapi|hf|breeze`, `--tts-model audio8|<hf-repo-id>` (voice model for `hf`: Audio8-TTS,
  Breeze TTS 2, or any transformers text-to-speech checkpoint), `--workers 6` parallel render processes, `--seed 42`

Pipeline: the text LLM (`common/llm.py`: OpenRouter, or local Ollama - set `OLLAMA_TEXT_MODEL=qwen3:8b` in `.env`, it
writes better jokes than the default vision model) writes the sketch as JSON: cast, scenes (background: `plain`,
`room`, `city`, `field`, `night`, `map of <region>` or any place, an optional CAPS label), and beats - lines with a
face (neutral, laughing, angry, shocked, smug, crying), camera shot (wide/medium/close), action (jump, shake, shrug,
nod, tremble, fall, spin, zoom, enter/exit), listener reactions, silent stares, events for things (appear, vanish,
fly_across, explode, hit = a drone/missile flies into its target, which explodes and burns) and sound effects
(explosion, launch, whoosh, boing, rimshot, crickets, sad_trombone, ding, slap, or any WAV in `soundfx\out\` by name).
The cast is looked up in `caricatures\out\` (one file per expression, as flow 7 names them; things by name incl.
sets like `caricatures\out\ww3\<thing>\cutout.png`); missing ones are drawn with FLUX.1 through
`workflows/caricatures/make_caricatures.py` when ComfyUI runs and saved there for the next sketch, other backgrounds too
(`comedy\cache\bg\`). Kokoro-82M (ONNX on the CPU, ~350 MB downloaded once to the models folder's `kokoro\`) gives every character
its own voice and pitch (languages Kokoro can't speak use the Windows voices), lines are cached in `comedy\cache\tts\`.
Stronger voices come from `--voice-engine hf` (Audio8-TTS-Realistic-Air: 0.6B, 23 languages incl. German, ~2.6 GB in
`tts\`, CUDA or CPU, one timbre per character through its own sampling seed) and `--voice-engine breeze` (Breeze TTS 2:
English/Chinese voice design from a natural-language instruction built out of the character's personality; its weights
are ~7.6 GB, research/non-commercial, and it wants a 12 GB GPU plus `github.com/breezeblue-ai/breeze-tts` cloned to
`tts\breeze-tts`). Any other `transformers` text-to-speech checkpoint works with `--voice-engine hf --tts-model <repo id>`
and downloads itself into `tts\<repo>`. A GPU voice model is unloaded before the renderers start; on a 6 GB RTX 3060
laptop Audio8-TTS needs ~13 s to load and then about 6 s of GPU time per second of speech (lines are cached afterwards,
so a 60 s sketch spends ~6 min in the voice step).
The renderer animates it as a cutout cartoon: squash & stretch driven by the voice, idle breathing, hard cuts
with a slow push-in, screen shake, cartoon fireballs, flames and smoke. Frames are drawn in parallel processes
and encoded with x264 (1080p: `medium`, CRF 18; preview: `veryfast`, CRF 26), then joined with the mixed sound into
`<title>.mp4` (+ `_preview.mp4`) with a `_thumbnail.jpg` cover. Rough speed on this laptop: a 60 s sketch takes
~2-3 min as a preview and ~8-10 min in 1080p 60 fps, plus ~1 min per missing drawing.

### Top-5 video options (`9-top5-videos.bat [options]`)
- `--topic funny` / `cute` / `auto` (default: whichever theme has the stronger top 5 today), `--subject animals` only clips about that
- `--hours 48` look back N hours instead of "since midnight" (with fewer than 5 videos today it widens to 24 h by itself)
- `--channel @name` (repeatable) instead of `channels.txt`, `--max-candidates 25` clips downloaded + rated
- `--clip-seconds 30` max length per clip, `--format landscape` 1280x720 instead of vertical 720x1280, `--lang German` titles
- `--headline "My text"` own headline, `--title-bar` also show the clip title as a bar on the clips, `--nvenc` GPU encoding (new driver needed)
- `--intro` separate headline card at the start (default: none, so the Short loops seamlessly), `--no-subscribe` / `--subscribe-text "..."` the subscribe prompt
- `--cached-only` only clips that are already downloaded and rated (quick re-render, no downloads, no VLM)

Setup once: create an app at https://my.telegram.org (API development tools) and put `TELEGRAM_API_ID`/`TELEGRAM_API_HASH`
(plus `TELEGRAM_PASSWORD` if two-step verification is on) into `.env` in the repo root - not in git, the .bat
creates it from `.env.example` and opens Notepad. The first
run shows a QR code: scan it in the Telegram app under Settings > Devices > Link Desktop Device
(`--login code` for phone number + login code instead; that code arrives as a message in the "Telegram"
chat of your app, rarely by SMS, and the script says where it was sent); the session is stored in `topvideos\telegram.session`
(treat it like a password, it is in `.gitignore`). Numeric channel IDs only resolve for channels your account has joined;
public channels also work as `@username` without joining (e.g. `@budyarchive`).

Pipeline: Telethon reads today's posts, keeps videos of 3-180 s and drops reposts (same file or same
duration+size) -> pre-ranks by engagement (views, reactions, forwards relative to the channel's median views)
and downloads the top candidates to `topvideos\downloads\` -> `qwen3-vl:4b` sees a 2x2 grid of frames + the post
caption and scores funny/cute 0-10, flags non-entertainment (news, ads, text slides) and writes a short title
(cached in `topvideos\scores.json`) -> the 5 best clips of one topic are ranked by AI score + up to 2 points
engagement bonus -> ffmpeg (bundled `imageio-ffmpeg`) renders per place an animated card (rotating sunburst, #N pop-in,
the clip as a tilted photo, headline ribbon) and the clip (vivid blurred fill, white frame, rank starburst, headline
ribbon, loudness-normalized audio), puts an animated "Please subscribe for more!" prompt half-way through and joins
everything into one MP4 that loops seamlessly (#1 flows into #5 like any other place). A `_thumbnail.jpg` cover
(also embedded in the MP4) and a credits `.txt` are written next to it.
The clips belong to the channels/creators: check the rights before you publish the result.

### Sound effect options (`5-soundfx.bat [options]`)
- `--count 5` variations per explosion/rocket-motor sound (default 3), each with a different seed
- `--seed 42` base random seed (same seed + count reproduces the same set)
- `--out path\to\dir` output folder (default: `soundfx\out`)
- `--voice path\to\clip.wav` source recording for the "Slava Ukraini" voice line (16-bit PCM wav; default looks for `wav.wav` in Downloads)
- `--speech path\to\clip.mp3` removes background noise/music from a clip (mp3/wav/m4a/...) and keeps only the speech, written as `<name>_speech.wav`; repeatable. With `--speech`, only those clips are processed (no explosions etc.)
- `--denoise 1.5` strength of the noise gate after vocal separation (0 = separation only, default 1; higher is more aggressive but sounds more "underwater")

Pipeline: `mine_explosion` and `shahed_impact` are layered noise/tone synthesis (crack transient +
pitched sub-bass thump + filtered rumble tail, numpy/scipy) meant to trigger on mine detonations
and Shahed/loitering-munition impacts; `patriot_launch` is an ignition transient plus a
flutter-modulated filtered-noise motor burn, for a Patriot interceptor launch. `slava_ukraini.wav`
is not synthesized - it's silence-trimmed and normalized from a real recorded clip you supply, meant
to play when a Flamingo cruise missile hits a Russian refinery. `--speech` runs the clip through
HDemucs vocal separation (torchaudio, ~320 MB model downloaded once to the models folder's `torch\`, GPU if
available), then an 80 Hz high-pass against rumble/hum and a spectral noise gate whose noise
profile is estimated from the quietest frames of each frequency band, then silence-trim + normalize.
Apart from Demucs, no AI model or ComfyUI/Ollama server involved; add a generative audio model (e.g. Stable Audio Open in ComfyUI) later if more
organic variation is needed.

---------------------------------------------------------------------------
## A. Images & video - ComfyUI

### 1. Prerequisite: update the NVIDIA driver (required!)
ComfyUI's PyTorch is built for CUDA 13; driver 517 can't run it
(`torch.cuda.is_available()` = False). Install the latest GeForce driver (>= 580):
https://www.nvidia.com/Download/index.aspx  (GeForce > RTX 20 Series (Notebooks) > RTX 2060)
or via the NVIDIA App. Reboot, then check with `nvidia-smi`.

### 2. Models
`download-models.sh` (Git Bash) downloads everything into the models folder (`MODELS_DIR`, default
`models/`). It's safe to re-run: finished files are skipped, partial files resume and files still in
`ComfyUI_windows_portable/ComfyUI/models` are moved over. Log: `download-models.log`.

| Tier | Purpose | Files |
|---|---|---|
| small  | Image SDXL Turbo | checkpoints/DreamShaperXL_Turbo_v2_1.safetensors |
| large  | Image FLUX.1 schnell / dev (GGUF Q4) | diffusion_models/flux1-schnell-Q4_K_S.gguf, flux1-dev-Q4_K_S.gguf; text_encoders/t5-v1_1-xxl-encoder-Q5_K_M.gguf, clip_l.safetensors; vae/ae.safetensors |
| small  | Video Wan 2.1 1.3B | diffusion_models/wan2.1_t2v_1.3B_fp16.safetensors; text_encoders/umt5_xxl_fp8_e4m3fn_scaled.safetensors; vae/wan_2.1_vae.safetensors |
| medium | Video/Image-to-Video Wan 2.2 5B | diffusion_models/wan2.2_ti2v_5B_fp16.safetensors; vae/wan2.2_vae.safetensors (+ umt5 above) |
| large  | Video Wan 2.2 14B (GGUF Q3) | diffusion_models/Wan2.2-T2V-A14B-HighNoise-Q3_K_M.gguf + LowNoise-Q3_K_M.gguf (+ umt5, wan_2.1_vae) |

GGUF files are loaded with the **ComfyUI-GGUF** custom node (already installed):
use "Unet Loader (GGUF)" / "CLIPLoader (GGUF)" instead of the normal loaders.

### 3. Start
Double-click `start-comfyui.bat` and open http://127.0.0.1:8188.
Templates: Menu **Workflow > Browse Templates**.

| Model | Template | 6 GB settings | Expectation |
|---|---|---|---|
| DreamShaper XL Turbo | Image Generation | 1024x1024, 6-8 steps, CFG 2, dpmpp_sde/karras | ~15-30 s |
| FLUX schnell Q4 | Flux Schnell (replace loaders with GGUF) | 1024x1024, 4 steps, CFG 1 | ~1-2 min |
| FLUX dev Q4 | Flux Dev (GGUF loaders) | 20 steps, guidance 3.5 | ~5+ min |
| Wan 2.1 1.3B | Wan 2.1 Text to Video | 832x480, 33 frames | several min |
| Wan 2.2 5B | Wan 2.2 5B Video Generation | 1280x704 is too much -> 832x480, 41 frames | 10-30 min |
| Wan 2.2 14B Q3 | Wan 2.2 14B T2V (GGUF loaders, high+low) | 480x480, 33 frames | very slow (30-60+ min), may hit RAM limits |

Large models spill into system RAM / the pagefile. Close other apps and keep the Windows pagefile on "system managed".

---------------------------------------------------------------------------
## B. Coding LLM - OpenCode in T3 Code (free Zen models or local Ollama)

- **Default: free cloud models** of OpenCode Zen, no key, built into OpenCode: `config/opencode.json` sets
  `"model": "opencode/deepseek-v4.1-flash-free"` and `"small_model": "opencode/mimo-v2.6-flash-free"`
  (titles/summaries). Other good free ones: `opencode/longcat-2.5-preview-free`, `opencode/nemotron-3-ultra-free`
  (`opencode models opencode` lists them). Free models can be rate limited or rotated by OpenCode. The local Ollama
  models below stay available as `ollama/<model>`.

- **Flows' LLM** (`common/llm.py`, `LLM_PROVIDER` in `.env`): `openrouter`, `opencode` (Zen, default
  `opencode/deepseek-v4.1-flash-free`), `llamacpp` (the GGUF router below - start it on the Coding page, the flow
  unloads it after writing) or `ollama`. Pick it on the Coding page under **Flows use** or in Settings > Vision AI.
  `LLM_LOCAL_FALLBACK=1` (default) uses the local Ollama model when the chosen one is down or fails.

- **Ollama** (installed via winget) serves models at http://localhost:11434.
  It uses the RTX 2060 via **Vulkan** and works even with the old driver.
- User environment variables (set): `OLLAMA_CONTEXT_LENGTH=32768`,
  `OLLAMA_FLASH_ATTENTION=1`, `OLLAMA_KV_CACHE_TYPE=q8_0` (large context for agents
  with little VRAM). They apply after Ollama restarts (tray icon > Quit, then start it again).
- Models:
  | Model | Size | Behavior on this machine |
  |---|---|---|
  | qwen3:8b | ~5 GB | fits almost entirely on the GPU, fast (default) |
  | gpt-oss:20b | ~13 GB | GPU + CPU, usable |
  | qwen3-coder:30b | ~19 GB | MoE, mostly CPU/RAM, slow, pushes RAM to the limit |
  | qwen3.8-blend:27b | ~12.6 GB | [JetBrains Qwen3.8/3.6 27B blend](https://huggingface.co/collections/JetBrains/qwen38-36-27b-blend), IQ3_S from `hf.co/JetBrains/Qwen3.8-3.6-27B-blend-GGUF:IQ3_S`. Dense 27B, strongest coder here but slowest (~1-3 tokens/s, mostly CPU). Q4_K_M (16.8 GB) does not fit in 16 GB RAM |
  | qwen3.5:9b | ~7.6 GB | **not downloaded**, offered on the Coding page and under Models > Coding: 256K context, text+image, tools/thinking, current 9B all-rounder |
  | nemotron-3.5-bolt:e4b-q4_K_M | ~7.9 GB | **not downloaded**, offered there too: NVIDIA MoE with 4B active, 128K context, vision/tools, tuned for local coding |
- **OpenCode 2** (v2.x, built from source by `opencode-wrap\install-opencode2.bat` into
  `%USERPROFILE%\.opencode2\bin\opencode.exe`, see Vision AI; npm's `opencode-ai` is still 1.x), config:
  `%USERPROFILE%\.config\opencode\opencode.json` (providers `ollama` and `llama-cpp`, OpenAI-compatible `/v1`), same
  as 1.x. The repo's `opencode.json` adds `CLAUDE.md` to `instructions`, so OpenCode follows the project rules.
- **T3 Code** (nightly/preview >= 0.0.46, which recommends OpenCode >= 2.0.18): OpenCode provider enabled with
  binaryPath `%USERPROFILE%\.opencode2\bin\opencode.exe` (`providerInstances.opencode`) in
  `%USERPROFILE%\.t3\userdata\settings.json`. In T3 Code, pick the model under the
  OpenCode provider: `opencode/deepseek-v4.1-flash-free` (default) or `ollama/qwen3:8b` (or another one).
- **Pi** ([pi coding agent](https://github.com/earendil-works/pi), bun global install, package
  `@earendil-works/pi-coding-agent`): terminal agent, defaults to the local Qwen3.6-35B-A3B MoE on the llama.cpp
  router (`llama-cpp/byteshape/Qwen3.6-35B-A3B-GGUF:Q4_K_S`); the JetBrains blend stays available as
  `ollama/qwen3.8-blend:27b` (thinking `low`). Config: `%USERPROFILE%\.pi\agent\models.json` (providers `llama-cpp`
  and `ollama`, OpenAI-compatible `/v1`, 32K context for Ollama like `OLLAMA_CONTEXT_LENGTH`) and `settings.json`;
  templates in `config\pi-*.json`.
  `3-coding-llm-t3code.bat qwen3.8-blend:27b pi` starts Ollama, preloads the model and opens Pi; or just `pi` in any
  project folder (`/model` switches, e.g. to `ollama/qwen3:8b`).
  **Pi in T3 Code** needs a T3 Code nightly/preview (>= 0.0.46): `providerInstances.pi` in T3's `settings.json`
  (`enabled: true`, `binaryPath` `%USERPROFILE%\.bun\bin\pi.exe`, or *Settings > Providers > Pi*). T3 lists the
  models from `models.json`; `3-coding-llm-t3code.bat qwen3.8-blend:27b` preloads the model, then pick provider Pi.
  T3 adds its MCP tools to Pi, and Ollama's llama.cpp engine rejects object schemas without `properties` (500
  "properties must be an object", e.g. with the 27B blend). `setup.bat` installs `config\pi-ollama-schema-fix.ts`
  as a Pi extension (`%USERPROFILE%\.pi\agent\extensions\`) that adds them.
  The 27B blend is slow here: a small file edit took ~3-6 min including model load.
  The GUI's Speed / Quality / **200k** toggle (Coding page) picks `local-coder:speed|quality|long`; `long` is the
  blend with a 204800-token context (`config\coder-long.Modelfile`, base `LLM_CODING_LONG_MODEL`). Its KV cache is
  ~7 GB at `q8_0`, on top of the ~12 GB weights, so on 16 GB RAM it swaps; use it when speed doesn't matter.
- **llama.cpp router** (GUI > Coding, next to Ollama): `llama serve --host 127.0.0.1 --port 8080 --models-max 1`
  `--models-preset config\llama-models.ini` runs hidden in the background and `POST /models/load` loads
  `byteshape/Qwen3.6-35B-A3B-GGUF:Q4_K_S` (OpenAI-compatible at http://127.0.0.1:8080/v1, 64K context).
  `config\llama-models.ini` puts every model on the RTX only (`device = Vulkan1` - splitting onto the AMD iGPU or
  leaving it to the default was 1-6 tokens/s) with Qwen's sampling (temperature 0.6; llama.cpp's default 0.8
  garbles small models' tool calls). Vulkan1 only exists in a current llama.cpp: `llama update` (build b12110 or
  newer). The build before it listed the AMD iGPU alone, so `device = Vulkan1` silently fell back to the iGPU and
  everything ran 3-6x slower (TwIL-8B: 9 instead of 85 tokens/s of prompt, 1.6 instead of 7.8 tokens/s) -
  `llama serve --list-devices` shows which devices the router has. Measured with a real 19k-token Pi request:
  Qwen3.6-35B-A3B (MoE, 3B active, attention + KV cache on the GPU, experts partly in RAM) 16 tokens/s at 64k,
  11 at 96k, 4 at 128k; the dense Qwen3-8B heretic 4.4 tokens/s at 16k (27 at 8k fully on the GPU).
  Dense 8-9B models don't fit 6 GB of VRAM with a usable context: ~5 GB of weights leave ~1 GB, and 64k of f16 KV
  cache alone is 10.7 GB. So **TwIL-8B** (4.98 GB, 64k, 4.5 tokens/s) and **DeepSeek V4 Pro 9B heretic** (5.24 GB,
  32k) of `mradermacher/...-i1-GGUF` run on the CPU with a `q8_0` KV cache (`n-gpu-layers = 0`); half-offloading
  them measured 3.6 tokens/s, because attention then reads the KV cache over PCIe. A `q8_0` KV cache is only used
  where it is needed: the "10x slower" measurement came from the runs on the iGPU, and at 64k it is what lets the
  cache fit into RAM at all.
  **Unsloth presets** (`unsloth/*-GGUF`): Qwen3.6-35B-A3B at UD-Q3_K_XL (16.9 GB, the default model in another
  quant), Qwen3-Coder-30B-A3B at UD-Q3_K_XL (13.8 GB, the coder MoE with ~3 GB more room for Windows) and
  Qwen3.5-4B at Q4_K_M (2.6 GB). Their Qwen/Gemma repos ship an `mmproj` next to the GGUFs and `hf-repo`
  downloads it along with the weights, so these presets answer image prompts too: a 128x128 red JPEG came back
  as `{"colour": "red"}`, i.e. the caption/rating calls can run on the router instead of OpenRouter or Ollama
  (`no-mmproj-offload` keeps the projector in RAM). Measured through the preset on the RTX 3060, same prompt as
  the spec-type table below: the 4B does 16 tokens/s on the edit, 13 on its repeat and 12 on fresh text - not
  faster than the E4B, because Vulkan hands this model's attention over the KV rows to the CPU
  ("Flash Attention over K/V rows is assigned to device CPU" in its log); `n-gpu-layers = 99` plus
  `flash-attn = on` are what lift it from the 7.4 tokens/s llama.cpp picks by itself. The router names a preset
  after repo + quant, for the dynamic quants without the `UD-` prefix (`unsloth/Qwen3.6-35B-A3B-GGUF:Q3_K_XL`),
  so the `[section]` name has to match that id or `POST /models/load` cannot find the preset.
  "Set up Pi + OpenCode" adds the `llama-cpp` provider to `%USERPROFILE%\.pi\agent\models.json` and
  `%USERPROFILE%\.config\opencode\opencode.json`, and enables `providerInstances.pi` in T3 Code's
  `%USERPROFILE%\.t3\userdata\settings.json`. In T3 Code pick provider **Pi**, model
  `llama-cpp/byteshape/Qwen3.6-35B-A3B-GGUF:Q4_K_S`; Pi in a terminal: `pi --model llama-cpp/...`.
  The Coding page's **Preset** picker lists the `[section]` names of `config\llama-models.ini` (each carries the
  GPU layers, context and KV cache of that model); picking one writes `LLAMA_CPP_MODEL` to `.env`, so Start router
  loads exactly that preset. The model id can still be typed by hand, e.g. for a GGUF that has no preset.
  The context size is a picker on the Coding page (`LLAMA_CPP_CTX` in .env, default 65536; also `96k`, `128k`
  ...): the GUI starts the router with `--ctx-size` and writes the same value to Pi's/OpenCode's model entry. A
  router that is already running keeps its context - Stop router, then Start router. A bigger context needs more RAM.
  **Speculative decoding** (`--spec-type` in `config\llama-models.ini`), measured on Nemotron-3.5-Bolt-E4B-Q4_K_M on
  the RTX 3060, printing a 420-token Rust file back with one change (~88% of draft tokens accepted); fresh text is
  a 78-token story prompt, which has nothing to draft from:
    - `none` (baseline): not measured - the server closed the connection on the first request
    - `ngram-simple`: 83 tokens/s edit, 36 tokens/s repeat, 13.6 tokens/s fresh
    - `ngram-mod` (default): 53 tokens/s edit, 84 tokens/s repeat, 12.7 tokens/s fresh
    - `ngram-map-k4v`: 64 tokens/s edit, 65 tokens/s repeat, 12.5 tokens/s fresh
    - `ngram-cache`: 18 tokens/s edit, 17 tokens/s repeat, 11.2 tokens/s fresh (slower than the others, not used)
  **ngram-mod** wins where the request re-uses text already in the conversation (printing a file back with one edit,
  re-quoting code); fresh text stays ~12-13 tokens/s for every spec type since there is nothing to draft from.
  **Tools with local models**: T3 Code declares all its ~85 `mcp__t3-code__*` tools (~29k tokens of schemas) to
  every `openai-completions` model, which is every local one. With Pi's ~3.5k system prompt that is ~33k tokens
  before the task: the 8B heretic's 40k context had 1.9k left for the answer (it ran out while thinking, no tool
  call), Ollama's 24k cut the prompt. `config\pi-local-tools.ts` (Pi extension, installed as
  `%USERPROFILE%\.pi\agent\extensions\local-tools.ts`) keeps them behind `tool_search` for localhost providers:
  only T3's `orchestrator_capabilities`, `delegate_task` and `task_status` stay declared, the model loads others on
  demand. A fresh request is ~6k tokens instead of ~33k. OpenCode has no tool search, so
  `config\opencode-local-tools.ts` (`%USERPROFILE%\.config\opencode\plugins\local-tools.ts`) drops T3's other
  tools for the `llama-cpp` and `ollama` providers. Cloud models keep all of them. `config\pi-agents.md` (installed as
  `%USERPROFILE%\.pi\agent\AGENTS.md`) tells Pi models to explore the project with their tools before asking.
  Unload frees the VRAM again (`POST /models/unload`), Stop ends `llama serve` (also for a router started outside
  the GUI). `.env`: `LLAMA_CPP_MODEL`, `LLAMA_CPP_URL`, `LLAMA_CPP_EXE` (default `llama` from PATH). The same router
  can answer the flows: pick **llama.cpp** under **Flows use** (`LLM_PROVIDER=llamacpp`).
- **Ollama >= 0.40 model location**: the tray app passes its own *Settings > Model location* to the server and ignores
  `OLLAMA_MODELS`. If `ollama list` is empty after an update, set it there to `<MODELS_DIR>\ollama` (e.g.
  `C:\dev\local-llm\models\ollama`) and restart Ollama.

Note: ComfyUI and Ollama share the 6 GB of VRAM. Don't run both at the same time
(Ollama unloads models after 5 min idle; `ollama stop <model>` does it immediately).


## Rust services

Selected workflows can use the Rust `src/services/tools/` CLI for faster asset scanning, gallery generation, media QA, and chapter detection.

- Build: `cargo build --manifest-path src/services/tools/Cargo.toml`
- Test: `cargo test --manifest-path src/services/tools/Cargo.toml`
- Python smoke tests: `ComfyUI_windows_portable\python_embeded\python.exe -m unittest discover -s tests -v`

When the built binary exists at `src/services/tools/target/debug/local-llm-tools.exe` or `src/services/tools/target/release/local-llm-tools.exe`, the corresponding Python workflow scripts delegate to it automatically.
