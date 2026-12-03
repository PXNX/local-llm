use clap::Args as ClapArgs;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    #[arg(long)]
    pub input: PathBuf,
    #[arg(long = "scene-threshold", default_value_t = 0.30)]
    pub scene_threshold: f32,
    #[arg(long = "silence-noise", default_value = "-30dB")]
    pub silence_noise: String,
    #[arg(long = "silence-min", default_value_t = 0.8)]
    pub silence_min: f32,
    #[arg(long = "min-chapter", default_value_t = 20.0)]
    pub min_chapter: f32,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

#[derive(Serialize)]
struct Output { input: String, duration: f64, chapters: Vec<Chapter>, scenes: Vec<f64> }
#[derive(Serialize)]
struct Chapter { index: usize, start: f64, time: String, title: String }

pub fn run(args: Args) -> i32 {
    match run_inner(args) {
        Ok(p) => { println!("[chapters] wrote {}", p.display()); 0 }
        Err(e) => { eprintln!("[chapters] ERROR: {e}"); 1 }
    }
}

fn run_inner(args: Args) -> Result<PathBuf, String> {
    if !args.input.exists() { return Err(format!("not found: {}", args.input.display())); }
    let dur = ffprobe_duration(&args.input).unwrap_or(0.0);
    let scenes = detect_scenes(&args.input, args.scene_threshold);
    let silences = detect_silences(&args.input, &args.silence_noise, args.silence_min);
    let mut candidates = vec![0.0f64];
    candidates.extend(scenes.iter().copied());
    for (s,e) in silences { candidates.push((s+e)/2.0); }
    candidates.sort_by(|a,b| a.partial_cmp(b).unwrap());
    candidates.dedup_by(|a,b| (*a-*b).abs() < 0.01);
    let chapters = pick_chapters(&candidates, args.min_chapter, dur);
    let out_dir = args.out.unwrap_or_else(|| PathBuf::from("chapters").join("out"));
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let base = args.input.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let json_path = out_dir.join(format!("{base}.chapters.json"));
    let out = Output { input: args.input.display().to_string(), duration: dur, chapters: chapters.iter().enumerate().map(|(i,t)| Chapter { index:i+1, start:*t, time: fmt_ts(*t), title: format!("Chapter {}", i+1) }).collect(), scenes };
    fs::write(&json_path, serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let yt = out.chapters.iter().map(|c| format!("{} {}", c.time, c.title)).collect::<Vec<_>>().join("\n") + "\n";
    fs::write(out_dir.join(format!("{base}.youtube_chapters.txt")), yt).map_err(|e| e.to_string())?;
    Ok(json_path)
}

fn pick_chapters(candidates: &[f64], min_chapter: f32, dur: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut last = -1e9f64;
    for &c in candidates {
        if c >= 0.0 && c < dur.max(0.0) && (c-last) >= min_chapter as f64 { out.push(c); last = c; }
    }
    if out.is_empty() || out[0] > 1.0 { out.insert(0, 0.0); }
    out
}

fn fmt_ts(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s/3600, (s%3600)/60, s%60)
}

fn ffprobe_duration(p: &Path) -> Option<f64> {
    let ff = which("ffprobe")?;
    let out = Command::new(ff).args(["-v","error","-show_entries","format=duration","-of","default=nw=1:nk=1"]).arg(p).output().ok()?;
    if !out.status.success() { return None; }
    String::from_utf8_lossy(&out.stdout).trim().parse::<f64>().ok()
}

fn detect_scenes(p: &Path, threshold: f32) -> Vec<f64> {
    let Some(ff) = which("ffmpeg") else { return vec![]; };
    let vf = format!("select='gt(scene,{threshold})',showinfo");
    let out = match Command::new(ff).args(["-hide_banner","-i"]).arg(p).args(["-vf",&vf,"-f","null","-"]).output() { Ok(o)=>o, Err(_)=>return vec![] };
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut times = Vec::new();
    for line in stderr.lines() {
        if let Some(idx) = line.find("pts_time:") {
            let rest = &line[idx+9..];
            let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c=='.').collect();
            if let Ok(t) = num.parse::<f64>()
                && times.last().map(|l| *l + 2.0 < t).unwrap_or(true)
            {
                times.push(t);
            }
        }
    }
    times
}

fn detect_silences(p: &Path, noise: &str, min_d: f32) -> Vec<(f64,f64)> {
    let Some(ff) = which("ffmpeg") else { return vec![]; };
    let af = format!("silencedetect=noise={noise}:d={min_d}");
    let out = match Command::new(ff).args(["-hide_banner","-i"]).arg(p).args(["-af",&af,"-f","null","-"]).output() { Ok(o)=>o, Err(_)=>return vec![] };
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut starts = Vec::new(); let mut ends = Vec::new();
    for line in stderr.lines() {
        if let Some(i) = line.find("silence_start: ") { let rest=&line[i+15..]; let num: String=rest.chars().take_while(|c| c.is_ascii_digit()||*c=='.').collect(); if let Ok(v)=num.parse::<f64>(){starts.push(v);} }
        if let Some(i) = line.find("silence_end: ") { let rest=&line[i+13..]; let num: String=rest.chars().take_while(|c| c.is_ascii_digit()||*c=='.').collect(); if let Ok(v)=num.parse::<f64>(){ends.push(v);} }
    }
    starts.into_iter().zip(ends).collect()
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fmt_ts_zero() { assert_eq!(fmt_ts(0.0), "00:00:00"); }
    #[test]
    fn fmt_ts_hms() { assert_eq!(fmt_ts(3661.0), "01:01:01"); }
    #[test]
    fn fmt_ts_clamps_negative() { assert_eq!(fmt_ts(-5.0), "00:00:00"); }
    #[test]
    fn pick_chapters_min_gap() {
        let c = pick_chapters(&[0.0,5.0,21.0,25.0,45.0], 20.0, 60.0);
        assert_eq!(c, vec![0.0,21.0,45.0]);
    }
    #[test]
    fn pick_chapters_empty_gets_zero() {
        let c = pick_chapters(&[], 20.0, 60.0);
        assert_eq!(c, vec![0.0]);
    }
    #[test]
    fn pick_chapters_inserts_zero() {
        let c = pick_chapters(&[30.0, 60.0], 20.0, 120.0);
        assert_eq!(c[0], 0.0);
        assert!(c.contains(&30.0));
    }
}
