use clap::Args as ClapArgs;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    #[arg(long = "input")]
    pub inputs: Vec<PathBuf>,
    /// Positional input files
    #[arg(value_name = "INPUT")]
    pub positional: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long, default_value_t = false)]
    pub strict: bool,
}

#[derive(Serialize)]
struct Report { ok: bool, files: Vec<FileReport> }
#[derive(Serialize)]
struct FileReport { file: String, ok: bool, checks: Vec<Check> }
#[derive(Serialize)]
struct Check { name: String, status: String, detail: String }

pub fn run(args: Args) -> i32 {
    match run_inner(args) {
        Ok((path, ok)) => { println!("[qa] wrote {}", path.display()); if ok { 0 } else { 1 } }
        Err(e) => { eprintln!("[qa] ERROR: {e}"); 2 }
    }
}

fn run_inner(mut args: Args) -> Result<(PathBuf, bool), String> {
    args.inputs.extend(args.positional.drain(..));
    if args.inputs.is_empty() { return Err("provide --input".into()); }
    let mut files = Vec::new();
    for inp in &args.inputs {
        files.push(check_file(inp));
    }
    let ok = files.iter().all(|f| f.ok) && (!args.strict || files.iter().all(|f| f.checks.iter().all(|c| c.status == "pass")));
    let report = Report { ok, files };
    let out_dir = args.out.unwrap_or_else(|| PathBuf::from("qa").join("out"));
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let json_path = out_dir.join("qa_report.json");
    fs::write(&json_path, serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let md_path = out_dir.join("qa_report.md");
    fs::write(&md_path, render_md(&report)).map_err(|e| e.to_string())?;
    Ok((json_path, ok))
}

fn check_file(p: &Path) -> FileReport {
    let mut checks = Vec::new();
    let mut ok = true;
    if !p.exists() {
        checks.push(Check { name: "exists".into(), status: "fail".into(), detail: "file not found".into() });
        return FileReport { file: p.display().to_string(), ok: false, checks };
    }
    let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    push(&mut checks, &mut ok, "file_size", if size==0 {"warn"} else {"pass"}, &format!("{size} bytes"));
    if let Some(info) = ffprobe(p) {
        let dur = info.duration.unwrap_or(0.0);
        push(&mut checks, &mut ok, "duration", if dur<=0.0 {"warn"} else {"pass"}, &format!("{dur:.2}s"));
        push(&mut checks, &mut ok, "video_stream", if info.has_video {"pass"} else {"warn"}, if info.has_video {"video present"} else {"no video stream"});
        push(&mut checks, &mut ok, "audio_stream", if info.has_audio {"pass"} else {"warn"}, if info.has_audio {"audio present"} else {"no audio stream"});
        if let (Some(w),Some(h)) = (info.width, info.height) { push(&mut checks, &mut ok, "resolution", "pass", &format!("{w}x{h}")); }
    } else {
        push(&mut checks, &mut ok, "ffprobe", "fail", "ffprobe unavailable or failed");
    }
    FileReport { file: p.display().to_string(), ok, checks }
}

struct Probe { duration: Option<f64>, has_video: bool, has_audio: bool, width: Option<i64>, height: Option<i64> }

fn ffprobe(p: &Path) -> Option<Probe> {
    let ff = which("ffprobe")?;
    let out = Command::new(ff).args(["-v","error","-print_format","json","-show_format","-show_streams"]).arg(p).output().ok()?;
    if !out.status.success() { return None; }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let duration = v["format"]["duration"].as_str().and_then(|s| s.parse::<f64>().ok());
    let streams = v["streams"].as_array().cloned().unwrap_or_default();
    let has_video = streams.iter().any(|s| s["codec_type"]=="video");
    let has_audio = streams.iter().any(|s| s["codec_type"]=="audio");
    let v0 = streams.iter().find(|s| s["codec_type"]=="video");
    Some(Probe { duration, has_video, has_audio, width: v0.and_then(|s| s["width"].as_i64()), height: v0.and_then(|s| s["height"].as_i64()) })
}

fn which(bin: &str) -> Option<PathBuf> {
    let p = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&p) {
        let c = dir.join(bin);
        if c.exists() { return Some(c); }
        #[cfg(windows)]
        { let e = dir.join(format!("{bin}.exe")); if e.exists() { return Some(e); } }
    }
    None
}

fn push(checks: &mut Vec<Check>, ok: &mut bool, name: &str, status: &str, detail: &str) {
    if status == "fail" { *ok = false; }
    checks.push(Check { name: name.into(), status: status.into(), detail: detail.into() });
}

fn render_md(r: &Report) -> String {
    let mut s = format!("# Media QA Report\n\nOverall: {}\n\n", if r.ok {"OK"} else {"ISSUES"});
    for f in &r.files {
        s.push_str(&format!("## {}\n\n", f.file));
        for c in &f.checks { s.push_str(&format!("- **{}** `{}`: {}\n", c.status.to_uppercase(), c.name, c.detail)); }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_md_ok() {
        let r = Report { ok: true, files: vec![FileReport { file: "x.mp4".into(), ok: true, checks: vec![Check{ name:"duration".into(), status:"pass".into(), detail:"1.0s".into()}]}]};
        let md = render_md(&r);
        assert!(md.contains("Media QA Report"));
        assert!(md.contains("PASS"));
    }
    #[test]
    fn render_md_issues() {
        let r = Report { ok: false, files: vec![] };
        assert!(render_md(&r).contains("ISSUES"));
    }
    #[test]
    fn push_fail_marks_not_ok() {
        let mut checks = Vec::new();
        let mut ok = true;
        push(&mut checks, &mut ok, "x", "fail", "bad");
        assert!(!ok);
        assert_eq!(checks.len(), 1);
    }
    #[test]
    fn push_warn_keeps_ok() {
        let mut checks = Vec::new();
        let mut ok = true;
        push(&mut checks, &mut ok, "x", "warn", "hm");
        assert!(ok);
    }
}
