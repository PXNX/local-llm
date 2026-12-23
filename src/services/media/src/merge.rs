//! Join videos in order, with a stream-copy fast path and a normalising re-encode path.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub inputs: Vec<PathBuf>,
    /// Re-encode so mixed resolutions, codecs and missing audio tracks still concatenate cleanly.
    pub reencode: bool,
    /// Crossfade between the clips in seconds (0 = hard cuts).
    pub crossfade: f32,
    pub out: Option<PathBuf>,
}



/// A folder target (existing dir, trailing slash, or no extension) gets `merged.<ext>` appended;
/// a path with a file extension is the output file itself.
fn resolve_out(out: Option<PathBuf>, ext: &str) -> PathBuf {
    let Some(out) = out else { return PathBuf::from("workflows/merge/out").join(format!("merged.{ext}")) };
    let is_dir = out.is_dir()
        || out.to_string_lossy().ends_with(['/', '\\'])
        || out.extension().is_none();
    if is_dir { out.join(format!("merged.{ext}")) } else { out }
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if o.inputs.len() < 2 {
        return Err("need at least 2 inputs".into());
    }
    for p in &o.inputs {
        if !p.is_file() { return Err(format!("not found: {}", p.display())); }
    }
    let out = resolve_out(o.out.clone(), &super::ext(&o.inputs[0]));
    let out_dir = match out.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    super::ensure_dir(&out_dir)?;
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
    let _ = super::write_json(&out.with_extension("json"), &sidecar);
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
            // anullsrc alone is infinite: give it the clip's length or concat never ends.
            let seconds = proc::duration(p).ok_or_else(|| format!("could not read the duration of {}", p.display()))?;
            parts.push(format!("anullsrc=r=48000:cl=stereo:d={seconds}[a{i}]"));
        }
    }
    let durations: Vec<f32> = o.inputs.iter().map(|p| proc::duration(p).unwrap_or(0.0) as f32).collect();
    match (o.crossfade > 0.0).then(|| crate::xfade::chain(&durations, o.crossfade)).flatten() {
        Some(vchain) => {
            parts.push(vchain);
            parts.push(audio_chain(n, o.crossfade));
        }
        None => {
            let concat = (0..n).map(|i| format!("[v{i}][a{i}]")).collect::<String>() + &format!("concat=n={n}:v=1:a=1[v][a]");
            parts.push(concat);
        }
    }
    cmd.args(["-filter_complex", &parts.join(";"), "-map", "[v]", "-map", "[a]"])
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-c:a", "aac", "-movflags", "+faststart"])
        .arg(out);
    proc::run(&mut cmd).map(|_| ())
}

/// The audio half of a crossfade export: a chain of `acrossfade` ending in `[a]`.
pub fn audio_chain(n: usize, seconds: f32) -> String {
    let mut parts = Vec::new();
    let mut prev = "[a0]".to_string();
    for i in 1..n {
        let out = if i + 1 == n { "[a]".to_string() } else { format!("[ax{i}]") };
        parts.push(format!("{prev}[a{i}]acrossfade=d={seconds}{out}"));
        prev = out;
    }
    parts.join(";")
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

    #[test]
    fn out_folder_gets_the_default_name() {
        let dir = std::env::temp_dir().join(format!("llm-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(resolve_out(Some(dir.clone()), "mp4"), dir.join("merged.mp4"));
        assert_eq!(resolve_out(Some(PathBuf::from("x/y")), "mp4"), PathBuf::from("x/y").join("merged.mp4"));
        assert_eq!(resolve_out(None, "mp4"), PathBuf::from("workflows/merge/out/merged.mp4"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_audio_chain_ends_in_a() {
        assert_eq!(audio_chain(2, 1.0), "[a0][a1]acrossfade=d=1[a]");
        assert_eq!(audio_chain(3, 0.5), "[a0][a1]acrossfade=d=0.5[ax1];[ax1][a2]acrossfade=d=0.5[a]");
        assert_eq!(audio_chain(1, 1.0), "");
    }

    #[test]
    fn out_file_is_used_as_is() {
        assert_eq!(resolve_out(Some(PathBuf::from("timeline-1.mp4")), "mp4"), PathBuf::from("timeline-1.mp4"));
        assert_eq!(resolve_out(Some(PathBuf::from("D:/exports/final.mkv")), "mp4"), PathBuf::from("D:/exports/final.mkv"));
    }
}
