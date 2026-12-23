# Video Compare

**GUI:** Studio > Edit Video > *Video Compare* · **Rust:** `src/services/media/src/compare.rs` ·
**Python:** `workflows/compare/make_compare.py` · **CLI:** `local-llm-tools compare` ·
**Models:** none

Put two videos side by side or stacked, with a label burned onto each half, and pick which
audio track the result keeps.

## Inputs / outputs

- Inputs: video A and video B.
- Output folder: default `compare/out`.
- Output: `compare_hstack.mp4` or `compare_vstack.mp4`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--a`, `--b` | required | the two videos |
| `--mode` | `hstack` | `hstack` (side by side) or `vstack` (stacked) |
| `--label-a`, `--label-b` | `A`, `B` | text drawn in the corner of each half |
| `--audio` | `a` | keep audio from `a`, `b` or `none` |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools compare --a before.mp4 --b after.mp4 --mode hstack --label-a Before --label-b After --out compare/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.
