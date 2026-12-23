# Video Editor

**GUI:** Video Editor (editor suite) and Studio > Edit Video > *Video Editor* ·
**Python:** `workflows/editor/edit_video.py` · **GUI editor:** `src/gui/src/app/editor_suite.rs` ·
**Models:** none

Two related things:

1. **Video Editor flow** - an all-in-one ffmpeg edit: trim, speed/reverse, transform, color
   adjust, text/image overlay and audio handling, rendered once. Editing modes `approval`,
   `auto` and `assisted` describe how much the AI may apply on its own.
2. **Editor suite** - the timeline page behind *Video Editor* in the navigation: media bin,
   monitor, inspector and timeline of clips, with playback, snapping, loop range and the same
   three modes.

## Inputs / outputs

- Input: one source video (flow) or clips from the media bin (timeline).
- Output folder: default `editor/out`; the timeline renders into the active workspace's exports
  folder (`exports_dir`, else `editor/out`).
- Output: the edited video. The timeline render writes `timeline-N.mp4`.

## Important options (flow)

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | source video |
| `--start`, `--end`, `--duration` | empty | trim |
| `--speed`, `--reverse` | `1.0`, off | time changes |
| `--width`, `--height`, `--fit` | `0`, `0`, `contain` | transform |
| `--rotate`, `--flip-h`, `--flip-v` | `0`, off, off | orientation |
| `--brightness`, `--contrast`, `--saturation`, `--gamma` | `0`, `1`, `1`, `1` | color |
| `--grayscale`, `--vignette`, `--fade-in`, `--fade-out` | off / `0` | effects |
| `--text`, `--font-size`, `--font-color`, `--text-x`, `--text-y` | empty / `48` / `white` / centered / bottom | overlay |
| `--image` | empty | image overlay |
| `--audio`, `--audio-mode`, `--volume`, `--audio-volume`, `--normalize` | empty / `keep` / `1.0` / `1.0` / off | audio |
| `--crf`, `--preset` | `18`, `medium` | encoder settings |
| `--mode` | `assisted` | `approval`, `auto` or `assisted` |
| `--out` | empty | output folder |

## Timeline render

*Render timeline* is a real render: it collects the timeline clips' media paths and queues
`local-llm-tools merge` as the Video Editor job (requires the CLI to be built), writing
`timeline-N.mp4` into the exports folder. It does not re-create effects or transitions; it
concatenates the timeline media in order.

## Timeline tools

- **Razor** cuts the clip under the pointer instead of selecting it: click the Razor toggle,
  then click a clip. `Shift` keeps the left half, `Ctrl` keeps the right half, and a plain
  click keeps both. The cut snaps to clip edges, markers and the playhead while Magnetic
  snap is on. Cuts closer than half a second to a clip edge are refused.
- **Markers** (`M`) are kept sorted and never stacked on the same frame. The Markers card
  lists them (and the loop region) with jump-to and delete, and the transport has
  previous/next marker buttons.
- **Frame nudge**: `←`/`→` move the selected clip's duration by one frame (`Shift` five),
  or the playhead when no clip is selected. The frame rate preset (24/25/30/60) in the
  inspector sets the grid; the inspector also has *Quantize* to round a clip to it.
- Other keys: `Space` play/pause, `S` split the selected clip at the playhead, `Home`/`End`
  jump to the start/end.
