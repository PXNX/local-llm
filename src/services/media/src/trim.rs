//! Cut a section out of a video.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub input: PathBuf,
    /// Start time: seconds or `HH:MM:SS`.
    pub start: String,
    /// End time; mutually exclusive with `duration`.
    pub end: String,
    pub duration: String,
    /// `accurate` re-encodes, `fast` copies the streams.
    pub mode: String,
    pub out: Option<PathBuf>,
}

/// `12.5`, `01:02:03` or `1:02.5` -> seconds.
pub fn parse_time(v: &str) -> Option<f64> {
    let v = v.trim();
    if v.is_empty() { return None; }
    if v.contains(':') {
        let parts: Vec<f64> = v.split(':').filter_map(|x| x.parse().ok()).collect();
        return match parts.len() {
            3 => Some(parts[0] * 3600.0 + parts[1] * 60.0 + parts[2]),
            2 => Some(parts[0] * 60.0 + parts[1]),
            _ => None,
        };
    }
    v.parse().ok()
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() {
        return Err(format!("not found: {}", o.input.display()));
    }
    let start = parse_time(&o.start).unwrap_or(0.0);
    let end = parse_time(&o.end);
    let mut duration = parse_time(&o.duration);
    if end.is_some() && duration.is_some() {
        return Err("use end or duration, not both".into());
    }
    if let Some(e) = end {
        duration = Some((e - start).max(0.0));
    }
    let out_dir = super::out_dir(o.out.clone(), "workflows/trim");
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join(format!("{}_trim.{}", super::stem(&o.input), super::ext(&o.input)));
    let mut cmd = Command::new(&ff);
    cmd.arg("-y");
    if o.mode == "fast" {
        cmd.args(["-ss", &start.to_string()]).arg("-i").arg(&o.input);
        if let Some(d) = duration { cmd.args(["-t", &d.to_string()]); }
        cmd.args(["-c", "copy", "-movflags", "+faststart"]).arg(&out);
    } else {
        cmd.arg("-i").arg(&o.input).args(["-ss", &start.to_string()]);
        if let Some(d) = duration { cmd.args(["-t", &d.to_string()]); }
        cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-c:a", "aac", "-movflags", "+faststart"]).arg(&out);
    }
    proc::run(&mut cmd)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_time_forms() {
        assert_eq!(parse_time("12.5"), Some(12.5));
        assert_eq!(parse_time("01:02:03"), Some(3723.0));
        assert_eq!(parse_time("2:03"), Some(123.0));
        assert_eq!(parse_time(""), None);
        assert_eq!(parse_time("nope"), None);
    }
}
