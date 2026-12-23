# Tools

One page per workflow folder and per non-flow tool. These files are the docs the GUI shows
(see the last paragraph), so they are written to be read inside the app as well as on GitHub.

## Index

### Create

| Tool | Category | One-liner | Doc |
|---|---|---|---|
| Stickers / Animate stickers | Create | photo -> transparent WebP stickers; stickers -> looping WebM video stickers | [stickers.md](stickers.md) |
| Caricatures / Objects | Create | people, photos or objects -> flat 2D cartoon drawings | [caricatures.md](caricatures.md) |
| Image / text to video | Create | animate a still or make a clip from a description (Wan 2.2 5B) | [img2video.md](img2video.md) |
| Characters | Create | pull recurring characters out of YouTube/local videos | [characters.md](characters.md) |
| Top 5 videos | Create | Telegram clips -> LLM-rated Top-5 countdown | [topvideos.md](topvideos.md) |
| Comedy sketch | Create | topic -> political comedy cartoon with local voices | [comedy.md](comedy.md) |
| Sound effects | Create | procedural explosions/launches, or isolate speech | [soundfx.md](soundfx.md) |
| Vectorize | Create | PNG/JPG -> SVG with vtracer | [vectorize.md](vectorize.md) |

### Edit Video

| Tool | Category | One-liner | Doc |
|---|---|---|---|
| Video Editor | Edit Video | all-in-one edit and the timeline editor suite | [editor.md](editor.md) |
| Editor MCP | Edit Video | drive the editor project from an MCP client over stdio | [editor-mcp.md](editor-mcp.md) |
| Trim / Cut | Edit Video | cut by start/end or duration | [trim.md](trim.md) |
| Merge / Concat | Edit Video | join videos in order | [merge.md](merge.md) |
| Transform | Edit Video | resize, crop, rotate, flip, pad | [transform.md](transform.md) |
| Speed / Reverse | Edit Video | speed, reverse, boomerang | [speed.md](speed.md) |
| Text / Overlay | Edit Video | text, logo or watermark on a video | [overlay.md](overlay.md) |
| Color / Filters | Edit Video | brightness, contrast, saturation, gamma, fades, effects | [adjust.md](adjust.md) |
| Audio | Edit Video | replace, mix, mute or extract a video's audio | [audioedit.md](audioedit.md) |
| Video Compare | Edit Video | two videos side by side or stacked | [compare.md](compare.md) |
| Slideshow Maker | Edit Video | images + music -> video | [slideshow.md](slideshow.md) |
| Frame Extractor | Edit Video | frames by fps/interval/scene + contact sheet | [extract.md](extract.md) |

### Publish

| Tool | Category | One-liner | Doc |
|---|---|---|---|
| Video Producer | Publish | template-driven branded videos | [video.md](video.md) |
| Thumbnail / Poster | Publish | branded thumbnail variants | [thumbnail.md](thumbnail.md) |
| Auto-Subtitle / Caption | Publish | existing subtitles or whisper, styled, optional burn-in | [captions.md](captions.md) |
| Localization Pack | Publish | translate an SRT into several languages | [localize.md](localize.md) |
| Social Export Pack | Publish | one video -> vertical/square/landscape/portrait | [social.md](social.md) |
| Auto-Chapters / Highlights | Publish | chapter markers from scenes and silences | [chapters.md](chapters.md) |
| Podcast / Voiceover | Publish | script -> narrated audio + chapters + SRT | [podcast.md](podcast.md) |
| Gallery Export | Publish | browsable HTML gallery of a folder | [gallery.md](gallery.md) |
| Storyboard / Shotlist | Publish | script -> storyboard JSON + contact sheet | [storyboard.md](storyboard.md) |

### Tools

| Tool | Category | One-liner | Doc |
|---|---|---|---|
| Asset Library / Tagger | Tools | scan, tag and manifest files, find duplicates | [assets.md](assets.md) |
| Audio Mix / Ducking | Tools | voiceover + music + SFX with ducking | [audio.md](audio.md) |
| Media QA | Tools | probe files and write a QA report | [qa.md](qa.md) |
| Batch Pipeline Presets | Tools | run a JSON list of workflow steps | [pipeline.md](pipeline.md) |
| Brand Kit / CI | Tools | write a reusable `brand_kit.json` | [video.md](video.md) |

### App

| Tool | Category | One-liner | Doc |
|---|---|---|---|
| Coding / LLM | App | provider routing, local profiles, llama.cpp router, editors | [coding.md](coding.md) |
| Models manager | App | catalog, downloads, processes | [models.md](models.md) |
| Storage | App | the one models folder, old stores, safe delete/move | [storage.md](storage.md) |
| Queue | App | jobs, logs, ETA, pause/resume, history | [queue.md](queue.md) |
| Preferences / Setup | App | the two settings files and the preferences page | [preferences.md](preferences.md) |
| Mock server | App | fake Ollama + ComfyUI for tests and `MOCK_MODE` | [mock.md](mock.md) |
| local-llm-tools CLI | App | the Rust command line over the same media code | [cli.md](cli.md) |

The big picture is in [../architecture.md](../architecture.md).

## How the GUI shows these docs

`src/build.rs` walks `docs/` at build time and embeds every markdown file into the exe as
`Doc { path, title, category, body }` (`src/docs.rs`). The title is the first `# `
heading, and the category is the first folder (`tools`, `releases`, ...) or `guides` for a
top-level file. The Docs page lists them grouped by category and renders them with
`src/markdown.rs`. `for_script` resolves a flow script to its page
(`workflows/comedy/...` -> `tools/comedy.md`), and a bare file name like `comedy.md` also
matches inside its folder. Because the docs are embedded, they work from the standalone exe -
and a docs change only shows up after rebuilding the GUI.
