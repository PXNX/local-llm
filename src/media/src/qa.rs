//! Delivery check: probe every file and write a JSON + Markdown QA report.

use std::path::{Path, PathBuf};
use std::process::Command;

use local_llm_core::proc;
use serde::Serialize;

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub inputs: Vec<PathBuf>,
    pub out: Option<PathBuf>,
    /// Treat warnings as failures.
    pub strict: bool,
}

#[derive(Serialize)]
struct Report { ok: bool, files: Vec<FileReport> }
#[derive(Serialize)]
struct FileReport { file: String, ok: bool, checks: Vec<Check> }
#[derive(Serialize)]
struct Check { name: String, status: String, detail: String }

/// A probed media file.
#[derive(Debug, Default, Clone)]
pub struct Probe {
    pub duration: Option<f64>,
    pub has_video: bool,
    pub has_audio: bool,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

pub fn probe(p: &Path) -> Option<Probe> {
    let ff = proc::ffprobe()?;
    let out = Command::new(ff).args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"]).arg(p).output().ok()?;
    if !out.status.success() { return None; }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let duration = v["format"]["duration"].as_str().and_then(|s| s.parse::<f64>().ok());
    let streams = v["streams"].as_array().cloned().unwrap_or_default();
    let has_video = streams.iter().any(|s| s["codec_type"] == "video");
    let has_audio = streams.iter().any(|s| s["codec_type"] == "audio");
    let v0 = streams.iter().find(|s| s["codec_type"] == "video");
    Some(Probe {
        duration,
        has_video,
        has_audio,
        width: v0.and_then(|s| s["width"].as_i64()),
        height: v0.and_then(|s| s["height"].as_i64()),
    })
}

fn check_file(p: &Path) -> FileReport {
    let mut checks = Vec::new();
    let mut ok = true;
    if !p.exists() {
        checks.push(Check { name: "exists".into(), status: "fail".into(), detail: "file not found".into() });
        return FileReport { file: p.display().to_string(), ok: false, checks };
    }
    let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    push(&mut checks, &mut ok, "file_size", if size == 0 { "warn" } else { "pass" }, &format!("{size} bytes"));
    if let Some(info) = probe(p) {
        let dur = info.duration.unwrap_or(0.0);
        push(&mut checks, &mut ok, "duration", if dur <= 0.0 { "warn" } else { "pass" }, &format!("{dur:.2}s"));
        push(&mut checks, &mut ok, "video_stream", if info.has_video { "pass" } else { "warn" }, if info.has_video { "video present" } else { "no video stream" });
        push(&mut checks, &mut ok, "audio_stream", if info.has_audio { "pass" } else { "warn" }, if info.has_audio { "audio present" } else { "no audio stream" });
        if let (Some(w), Some(h)) = (info.width, info.height) {
            push(&mut checks, &mut ok, "resolution", "pass", &format!("{w}x{h}"));
        }
    } else {
        push(&mut checks, &mut ok, "ffprobe", "fail", "ffprobe unavailable or failed");
    }
    FileReport { file: p.display().to_string(), ok, checks }
}

fn push(checks: &mut Vec<Check>, ok: &mut bool, name: &str, status: &str, detail: &str) {
    if status == "fail" { *ok = false; }
    checks.push(Check { name: name.into(), status: status.into(), detail: detail.into() });
}

fn render_md(r: &Report) -> String {
    let mut s = format!("# Media QA Report\n\nOverall: {}\n\n", if r.ok { "OK" } else { "ISSUES" });
    for f in &r.files {
        s.push_str(&format!("## {}\n\n", f.file));
        for c in &f.checks {
            s.push_str(&format!("- **{}** `{}`: {}\n", c.status.to_uppercase(), c.name, c.detail));
        }
        s.push('\n');
    }
    s
}

/// Writes `qa_report.json` and `qa_report.md`; returns the JSON path and whether everything passed.
pub fn run(o: &Options) -> Result<(PathBuf, bool), String> {
    if o.inputs.is_empty() { return Err("provide at least one input".into()); }
    let files = o.inputs.iter().map(|p| check_file(p)).collect::<Vec<_>>();
    let ok = files.iter().all(|f| f.ok)
        && (!o.strict || files.iter().all(|f| f.checks.iter().all(|c| c.status == "pass")));
    let report = Report { ok, files };
    let out_dir = super::out_dir(o.out.clone(), "workflows/qa");
    super::ensure_dir(&out_dir)?;
    let json_path = out_dir.join("qa_report.json");
    super::write_json(&json_path, &report)?;
    std::fs::write(out_dir.join("qa_report.md"), render_md(&report)).map_err(|e| e.to_string())?;
    Ok((json_path, ok))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_renders_ok_and_issues() {
        let ok = Report { ok: true, files: vec![FileReport { file: "x.mp4".into(), ok: true, checks: vec![Check { name: "duration".into(), status: "pass".into(), detail: "1.0s".into() }] }] };
        assert!(render_md(&ok).contains("PASS"));
        let bad = Report { ok: false, files: vec![] };
        assert!(render_md(&bad).contains("ISSUES"));
    }

    #[test]
    fn fail_marks_not_ok_but_warn_does_not() {
        let mut checks = Vec::new();
        let mut ok = true;
        push(&mut checks, &mut ok, "x", "warn", "hm");
        assert!(ok);
        push(&mut checks, &mut ok, "y", "fail", "bad");
        assert!(!ok);
    }

    #[test]
    fn missing_file_fails() {
        let r = check_file(Path::new("definitely-missing-file.mp4"));
        assert!(!r.ok);
        assert_eq!(r.checks[0].status, "fail");
    }
}
