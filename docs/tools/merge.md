# Merge / Concat

**GUI:** Studio > Edit Video > *Edit: Merge/Concat* · **Rust:** `src/services/media/src/merge.rs` ·
**Python:** `workflows/merge/merge_videos.py` · **CLI:** `local-llm-tools merge` · **Models:** none

Join several videos in the order they are listed. Without re-encoding the streams are copied
through ffmpeg's concat demuxer, which is fast but needs matching codecs/resolutions. With
*normalize and re-encode* mixed formats, resolutions and missing audio tracks concatenate cleanly.

## Inputs / outputs

- Inputs: two or more video files, in order (drag & drop appends).
- Output folder: default `merge/out`.
- Output: `merged.mp4` plus a JSON sidecar with the inputs and the re-encode flag.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required, repeatable | video files in playback order |
| `--reencode` | off | normalize and re-encode for mixed formats |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools merge --input a.mp4 --input b.mp4 --reencode --out merge/out
```

The GUI page (videos list, re-encode checkbox, output folder) runs the native tool when it is
built and the Python script otherwise. The editor suite also uses this command to render a
timeline (see [editor.md](editor.md)).
