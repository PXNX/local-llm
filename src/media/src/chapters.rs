//! Detect chapters from scene changes and silences, write JSON and YouTube chapter text.

use std::path::{Path, PathBuf};
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    pub scene_threshold: f64,
    pub silence_noise: String,
    pub silence_min: f64,
    pub min_chapter: f64,
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self { input: PathBuf::new(), scene_threshold: 0.30, silence_noise: "-30dB".into(), silence_min: 0.8, min_chapter: 20.0, out: None }
    }
}

#[derive(serde::Serialize)]
struct Output { input: String, duration: f64, chapters: Vec<Chapter>, scenes: Vec<f64> }
#[derive(serde::Serialize)]
struct Chapter { index: usize, start: f64, time: String, title: String }

pub fn run(o: &Options) -> Result<PathBuf, String> {
    if !o.input.is_file() { return Err(format!("not found: {}", o.input.display())); }
    let duration = duration_of(&o.input).unwrap_or(0.0);
    let scenes = detect_scenes(&o.input, o.scene_threshold);
    let mut candidates = vec![0.0f64];
    candidates.extend(scenes.iter().copied());
    for (s, e) in detect_silences(&o.input, &o.silence_noise, o.silence_min) {
        candidates.push((s + e) / 2.0);
    }
    candidates.sort_by(|a, b| a.partial_cmp(b).unwrap());
    candidates.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let starts = pick_chapters(&candidates, o.min_chapter, duration);
    let out_dir = super::out_dir(o.out.clone(), "workflows/chapters");
    super::ensure_dir(&out_dir)?;
    let base = super::stem(&o.input);
    let json_path = out_dir.join(format!("{base}.chapters.json"));
    let chapters = starts.iter().enumerate()
        .map(|(i, t)| Chapter { index: i + 1, start: *t, time: local_llm_core::util::hms(*t), title: format!("Chapter {}", i + 1) })
        .collect::<Vec<_>>();
    let youtube = chapters.iter().map(|c| format!("{} {}", c.time, c.title)).collect::<Vec<_>>().join("\n") + "\n";
    let out = Output { input: o.input.display().to_string(), duration, chapters, scenes };
    super::write_json(&json_path, &out)?;
    std::fs::write(out_dir.join(format!("{base}.youtube_chapters.txt")), youtube).map_err(|e| e.to_string())?;
    Ok(json_path)
}

/// Keeps candidates at least `min_chapter` apart, always starting at 0.
pub fn pick_chapters(candidates: &[f64], min_chapter: f64, duration: f64) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    let mut last = f64::NEG_INFINITY;
    for &c in candidates {
        if c >= 0.0 && c < duration.max(0.0) && (c - last) >= min_chapter {
            out.push(c);
            last = c;
        }
    }
    if out.is_empty() || out[0] > 1.0 {
        out.insert(0, 0.0);
    }
    out
}

fn duration_of(p: &Path) -> Option<f64> {
    let ff = proc::ffprobe()?;
    let out = Command::new(ff)
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=nw=1:nk=1"])
        .arg(p)
        .output()
        .ok()?;
    if !out.status.success() { return None; }
    String::from_utf8_lossy(&out.stdout).trim().parse::<f64>().ok()
}

/// Timestamps (seconds) where ffmpeg reports a scene change above `threshold`.
pub fn detect_scenes(p: &Path, threshold: f64) -> Vec<f64> {
    let Some(ff) = proc::ffmpeg() else { return vec![] };
    let vf = format!("select='gt(scene,{threshold})',showinfo");
    let out = match Command::new(ff).args(["-hide_banner", "-i"]).arg(p).args(["-vf", &vf, "-f", "null", "-"]).output() {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut times: Vec<f64> = Vec::new();
    for line in stderr.lines() {
        if let Some(idx) = line.find("pts_time:") {
            let num: String = line[idx + 9..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if let Ok(t) = num.parse::<f64>()
                && times.last().map(|l| *l + 2.0 < t).unwrap_or(true)
            {
                times.push(t);
            }
        }
    }
    times
}

/// `(start, end)` pairs of detected silences.
pub fn detect_silences(p: &Path, noise: &str, min_d: f64) -> Vec<(f64, f64)> {
    let Some(ff) = proc::ffmpeg() else { return vec![] };
    let af = format!("silencedetect=noise={noise}:d={min_d}");
    let out = match Command::new(ff).args(["-hide_banner", "-i"]).arg(p).args(["-af", &af, "-f", "null", "-"]).output() {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    for line in stderr.lines() {
        if let Some(i) = line.find("silence_start: ") {
            let num: String = line[i + 15..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if let Ok(v) = num.parse::<f64>() { starts.push(v); }
        }
        if let Some(i) = line.find("silence_end: ") {
            let num: String = line[i + 13..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if let Ok(v) = num.parse::<f64>() { ends.push(v); }
        }
    }
    starts.into_iter().zip(ends).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_min_gap() {
        assert_eq!(pick_chapters(&[0.0, 5.0, 21.0, 25.0, 45.0], 20.0, 60.0), vec![0.0, 21.0, 45.0]);
    }

    #[test]
    fn empty_or_late_gets_zero() {
        assert_eq!(pick_chapters(&[], 20.0, 60.0), vec![0.0]);
        let c = pick_chapters(&[30.0, 60.0], 20.0, 120.0);
        assert_eq!(c[0], 0.0);
        assert!(c.contains(&30.0));
    }
}
