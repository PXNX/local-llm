# Queue

**GUI:** Queue (navigation) · **Code:** `src/gui/src/jobs.rs`, `src/gui/src/app/queue_page.rs`

Every run goes through one job system. One job runs at a time (the heavy flows share the GPU);
everything else waits in the queue. Flows started from their page either run immediately or are
appended with *Add to queue*, which keeps that run's settings snapshot.

## Running job

- Live log with All / Warnings / Errors filters, copy error/all logs, open the log file.
- Progress and ETA: the script's `[tag] item/total` lines and ComfyUI sampler steps give the
  progress; recent per-step timings (scaled by the benchmark speed factor) give the estimate.
- GPU pressure: system CPU/RAM and GPU utilization/VRAM.
- **Pause process / Resume process** suspends or resumes the child process at the OS level
  (Windows); the run keeps its place.
- Cancel stops the run.

## Waiting queue

- Reorder or remove entries; each shows its flow, title and estimated time.
- **Pause after this run** stops the next start; **Resume queue** continues.
- **Clear the queue** empties it.

## Finished runs

- Recent runs with status and duration; **Retry** queues a failed run again with the same
  settings, **Duplicate** queues a copy.
- **Persistent history** (`run_history` in the settings file) keeps finished runs across app
  restarts, with a button to open their output folder.
- Every run writes `<out_dir>/metadata.json`: flow, form settings, models and LLM setup, the
  command, timings and the files it wrote. The newest run is first.

Log lines are classified by the scripts' own `[tag] WARNING:` / `[tag] ERROR:` markers
(`common/log.py`), not guessed from wording; an unhandled traceback is shown as an error.
