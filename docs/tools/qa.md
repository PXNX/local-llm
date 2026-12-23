# Media QA

**GUI:** Studio > Tools > *Media QA* · **Rust:** `src/services/media/src/qa.rs` ·
**Python:** `workflows/qa/check_media.py` · **CLI:** `local-llm-tools media-qa` ·
**Models:** none

Check media files for delivery issues and write a JSON + Markdown report. Each file is probed
and gets a pass/warn/fail per check: file size, duration, video stream, audio stream and
resolution. A missing file or a failed probe is a fail.

## Inputs / outputs

- Inputs: one or more video/audio files.
- Output folder: default `qa/out`.
- Outputs: `qa_report.json` and `qa_report.md`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | repeatable (positional files also accepted) | media to check |
| `--strict` | off | treat warnings as failures |
| `--out` | empty | output folder |

The native tool exits `0` when everything passed, `1` when the report has issues, `2` on an
error. The Python script has the same options and additionally reports loudness, silence and
black-frame checks; the Rust port currently checks file size, duration, streams and resolution.

## Example

```bat
local-llm-tools media-qa --input final.mp4 --input ep2.wav --strict --out qa/out
```

The GUI form (media list, strict, output folder) runs the native tool when it is built, the
Python script otherwise.
