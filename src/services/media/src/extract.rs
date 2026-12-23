//! Pull frames out of a video, optionally as a contact sheet.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    /// `fps`, `every` or `scene`.
    pub mode: String,
    pub fps: f64,
    pub every: f64,
    pub scene_threshold: f64,
    pub max_frames: u32,
    pub contact_sheet: bool,
    pub cols: u32,
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self { input: PathBuf::new(), mode: "every".into(), fps: 1.0, every: 2.0, scene_threshold: 0.3, max_frames: 200, contact_sheet: false, cols: 4, out: None }
    }
}

/// The ffmpeg frame-selection filter for the mode.
pub fn select_filter(o: &Options) -> String {
    match o.mode.as_str() {
        "fps" => format!("fps={}", o.fps.max(0.1)),
        // `vsync` is an output option now, not a filter option: `run` passes `-fps_mode vfr` so
        // the kept frames keep their timestamps instead of being resampled to a constant rate.
        "scene" => format!("select='gt(scene,{})'", o.scene_threshold),
        _ => format!("fps=1/{}", o.every.max(0.1)),
    }
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() { return Err(format!("not found: {}", o.input.display())); }
    let out_dir = super::out_dir(o.out.clone(), "workflows/extract");
    let frames_dir = out_dir.join("frames");
    super::ensure_dir(&frames_dir)?;
    // Start clean so a second run does not count frames from the first.
    if let Ok(entries) = std::fs::read_dir(&frames_dir) {
        for e in entries.flatten() {
            if e.path().extension().and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case("jpg")) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let pattern = frames_dir.join("frame_%05d.jpg");
    let mut cmd = Command::new(&ff);
    cmd.arg("-y").arg("-i").arg(&o.input).args(["-vf", &select_filter(o)]);
    if o.mode == "scene" {
        cmd.args(["-fps_mode", "vfr"]);
    }
    cmd.args(["-frames:v", &o.max_frames.max(1).to_string()]).arg(&pattern);
    proc::run(&mut cmd)?;

    let mut frames: Vec<PathBuf> = std::fs::read_dir(&frames_dir)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|s| s.eq_ignore_ascii_case("jpg"))).collect())
        .unwrap_or_default();
    frames.sort();

    let mut sheet = None;
    if o.contact_sheet && !frames.is_empty() {
        let cols = o.cols.max(1);
        let rows = (frames.len() as f64 / cols as f64).ceil() as u32;
        let path = out_dir.join("contact_sheet.jpg");
        let mut cmd = Command::new(&ff);
        cmd.arg("-y").arg("-i").arg(frames_dir.join("frame_%05d.jpg"))
            .args(["-frames:v", &frames.len().to_string()])
            .args(["-vf", &format!("scale=480:-1,tile={cols}x{rows}:margin=8:padding=8")])
            .arg(&path);
        if proc::run(&mut cmd).is_ok() { sheet = Some(path); }
    }

    let sidecar = serde_json::json!({
        "input": o.input.display().to_string(),
        "count": frames.len(),
        "frames": frames.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        "contact_sheet": sheet.map(|p| p.display().to_string()),
    });
    super::write_json(&out_dir.join("extract.json"), &sidecar)?;
    Ok(frames_dir)
}


/// One frame of `input` at `at_seconds`, written as a png into `out_dir` (for the editor's
/// program monitor). The file name carries the timestamp so callers can cache by it.
pub fn frame(input: &std::path::Path, at_seconds: f64, out_dir: &std::path::Path) -> Result<PathBuf, String> {
    frame_opts(input, at_seconds, out_dir, 0, false)
}

/// Like [`frame`], but for previews: `max_width` scales it down (0 keeps the size) and `hwaccel`
/// lets ffmpeg use the GPU decoder.
pub fn frame_opts(input: &std::path::Path, at_seconds: f64, out_dir: &std::path::Path, max_width: u32, hwaccel: bool) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !input.is_file() {
        return Err(format!("not found: {}", input.display()));
    }
    super::ensure_dir(out_dir)?;
    let stamp = (at_seconds.max(0.0) * 1000.0) as u64;
    let out = out_dir.join(format!("{}_frame_{stamp}.png", super::stem(input)));
    let mut cmd = Command::new(ff);
    if hwaccel {
        cmd.args(["-hwaccel", "auto"]);
    }
    cmd.args(["-v", "error", "-y", "-ss", &format!("{:.3}", at_seconds.max(0.0)), "-i"]).arg(input);
    if max_width > 0 {
        cmd.args(["-vf", &format!("scale='min(iw,{max_width})':-2")]);
    }
    cmd.args(["-frames:v", "1", "-update", "1"]).arg(&out);
    proc::run(&mut cmd)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_filters() {
        assert_eq!(select_filter(&Options { mode: "fps".into(), fps: 2.0, ..Default::default() }), "fps=2");
        assert_eq!(select_filter(&Options { mode: "every".into(), every: 5.0, ..Default::default() }), "fps=1/5");
        assert_eq!(select_filter(&Options { mode: "scene".into(), scene_threshold: 0.4, ..Default::default() }), "select='gt(scene,0.4)'");
    }

    #[test]
    fn clamps_zero_intervals() {
        assert_eq!(select_filter(&Options { mode: "fps".into(), fps: 0.0, ..Default::default() }), "fps=0.1");
        assert_eq!(select_filter(&Options { mode: "every".into(), every: 0.0, ..Default::default() }), "fps=1/0.1");
    }
}
