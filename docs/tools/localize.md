# Localization Pack

**GUI:** Studio > Publish > *Localization Pack* · **Python:** `workflows/localize/localize_pack.py` ·
**Models:** none · **LLM:** yes (translation)

Translate an SRT subtitle file into one or more target languages through the configured LLM,
then write localized SRT files and a manifest. Subtitle blocks are sent in batches, so long
files do not overflow the context.

## Inputs / outputs

- Input: one SRT file.
- Output folder: default `localize/out`.
- Output: one translated `.srt` per target language plus a manifest.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | SRT to translate |
| `--lang` | required, repeatable | target language, e.g. `German`, `Spanish` |
| `--source-lang` | `auto` | source language name/code |
| `--batch-size` | `20` | subtitle blocks per LLM request |
| `--out` | empty | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\localize\localize_pack.py --input video.srt --lang German --lang Spanish --source-lang English
```

The GUI form exposes the same fields. Translation uses the provider configured for the flows
(see [coding.md](coding.md)).
