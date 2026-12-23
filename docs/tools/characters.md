# Characters

**GUI:** Studio > Create > *Characters* · **Python:** `workflows/characters/extract_characters.py` ·
**Models:** OWLv2 detector + CLIP embeddings (downloaded into the models folder's Hugging Face cache)

Extract recurring characters from YouTube channels/playlists/videos or local videos as
screenshots, one folder per character, keeping only distinct poses/expressions.

Pipeline: yt-dlp downloads the videos (video only, best resolution) -> frames sampled every
`--interval` seconds (near-identical ones skipped) -> OWLv2 finds characters -> CLIP embeds each
crop -> new crops are clustered -> each cluster goes to the existing folder it resembles, else
to a `names.txt` folder CLIP recognizes, else to a new `character_NN` folder -> near-duplicates
are dropped.

## Inputs / outputs

- Inputs: YouTube URLs and/or local video files.
- Output folder: default `characters/out`, with one folder per character; `out/_unsorted`
  collects characters seen too rarely.
- Optional cutouts/SVGs per screenshot (`--vectorize`).

## Important options

| Option | Default | Meaning |
|---|---|---|
| sources | required | URLs or video files |
| `--max-videos` | `10` | latest N videos per channel/playlist |
| `--max-duration` | `600` | skip longer videos (s) |
| `--interval` | `1.0` | seconds between sampled frames |
| `--min-score`, `--min-size` | `0.2`, `0.15` | detector confidence/size |
| `--cluster`, `--match` | `0.2`, `0.9` | clustering / folder matching similarity |
| `--name-conf` | `0.8` | confidence for naming from `names.txt` |
| `--min-count` | `3` | minimum sightings to form a folder |
| `--dedupe` | `0.93` | near-duplicate threshold |
| `--only-known` | off | only keep characters from `names.txt` |
| `--full-frame` | off | save the whole frame instead of the crop |
| `--names` | `characters/names.txt` | character list |
| `--out` | `characters/out` | output folder |
| `--reprocess` | off | redo videos already processed |
| `--vectorize` | off | also write cutout SVG |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\characters\extract_characters.py https://www.youtube.com/@channel/videos --max-videos 5
```

The GUI form exposes the same fields and runs the Python script.
