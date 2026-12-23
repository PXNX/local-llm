# Batch Pipeline Presets

**GUI:** Studio > Tools > *Batch Pipeline Presets* · **Python:** `workflows/pipeline/run_pipeline.py` ·
**Models:** whatever the steps need

Run a JSON-defined sequence of workflow scripts step by step, capturing each step's log and
writing a report. It is the way to chain flows without clicking through each page.

## Pipeline file

```json
{
  "name": "my pipeline",
  "steps": [
    { "title": "trim", "script": "workflows/trim/trim_video.py", "args": ["--input", "a.mp4", "--duration", "10"] },
    { "title": "chapters", "script": "workflows/chapters/make_chapters.py", "args": ["--input", "a.mp4"] }
  ]
}
```

`script` is relative to the repo root. Steps run with ComfyUI's embedded Python.

## Inputs / outputs

- Input: the pipeline JSON.
- Output folder: default `pipeline/out`.
- Outputs: one `step_NN_<title>.log` per step and `pipeline_report.json` (ok flag, per-step
  exit code, seconds, log path).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--pipeline` | required | pipeline JSON file |
| `--out` | empty | output/report folder |
| `--continue-on-error` | off | run the remaining steps after a failure |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\pipeline\run_pipeline.py --pipeline my_pipeline.json --continue-on-error
```

The GUI form (pipeline file, continue on error, output folder) runs the Python script.
