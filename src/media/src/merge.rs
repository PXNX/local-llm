//! Join videos in order, with a stream-copy fast path and a normalising re-encode path.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub inputs: Vec<PathBuf>,
    /// Re-encode so mixed resolutions, codecs and missing audio tracks still concatenate cleanly.
    pub reencode: bool,
    pub out: Option<PathBuf>,
}



pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if o.inputs.len() < 2 {
        return Err("need at least 2 inputs".into());
    }
    for p in &o.inputs {
        if !p.is_file() { return Err(format!("not found: {}", p.display())); }
    }
    let out_dir = super::out_dir(o.out.clone(), "workflows/merge");
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join("merged.mp4");
    let tmp = out_dir.join(".merge-list.txt");
    let list = o.inputs.iter()
        .map(|p| format!("file '{}'", p.canonicalize().unwrap_or_else(|_| p.clone()).display().to_string().replace('\\', "/")))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&tmp, list).map_err(|e| format!("could not write concat list: {e}"))?;
    let result = if o.reencode { reencode(&ff, o, &out) } else { concat_copy(&ff, &tmp, &out) };
    let _ = std::fs::remove_file(&tmp);
    result?;
    let sidecar = serde_json::json!({
        "inputs": o.inputs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        "reencode": o.reencode,
        "output": out.display().to_string(),
    });
    let _ = super::write_json(&out_dir.join("merged.json"), &sidecar);
    Ok(out)
}

fn concat_copy(ff: &PathBuf, list: &PathBuf, out: &PathBuf) -> Result<(), String> {
    let mut cmd = Command::new(ff);
    cmd.args(["-y", "-f", "concat", "-safe", "0", "-i"]).arg(list)
        .args(["-c", "copy", "-movflags", "+faststart"]).arg(out);
    proc::run(&mut cmd).map(|_| ())
}

fn reencode(ff: &PathBuf, o: &Options, out: &PathBuf) -> Result<(), String> {
    let mut cmd = Command::new(ff);
    cmd.arg("-y");
    for p in &o.inputs { cmd.arg("-i").arg(p); }
    let n = o.inputs.len();
    let mut parts = Vec::new();
    for (i, p) in o.inputs.iter().enumerate() {
        parts.push(format!("[{i}:v]scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30[v{i}]"));
        if has_audio(p) {
            parts.push(format!("[{i}:a]aformat=sample_rates=48000:channel_layouts=stereo[a{i}]"));
        } else {
            parts.push(format!("anullsrc=r=48000:cl=stereo[a{i}]"));
        }
    }
    let concat = (0..n).map(|i| format!("[v{i}][a{i}]")).collect::<String>() + &format!("concat=n={n}:v=1:a=1[v][a]");
    parts.push(concat);
    cmd.args(["-filter_complex", &parts.join(";"), "-map", "[v]", "-map", "[a]"])
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-c:a", "aac", "-movflags", "+faststart"])
        .arg(out);
    proc::run(&mut cmd).map(|_| ())
}

fn has_audio(p: &std::path::Path) -> bool {
    let Some(probe) = proc::ffprobe() else { return false };
    let out = Command::new(probe)
        .args(["-v", "error", "-select_streams", "a", "-show_entries", "stream=index", "-of", "csv=p=0"])
        .arg(p)
        .output();
    out.map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_two_inputs() {
        let o = Options { inputs: vec![PathBuf::from("a.mp4")], ..Default::default() };
        assert!(run(&o).unwrap_err().contains("at least 2"));
    }

    #[test]
    fn reports_missing_input() {
        let o = Options { inputs: vec![PathBuf::from("nope-a.mp4"), PathBuf::from("nope-b.mp4")], ..Default::default() };
        let err = run(&o).unwrap_err();
        assert!(err.contains("not found"), "{err}");
    }
}
