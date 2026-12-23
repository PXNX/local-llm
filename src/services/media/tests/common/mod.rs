//! Shared helpers for the media end-to-end tests.
//!
//! The tests generate their inputs with ffmpeg's lavfi sources, run the real workflow and check
//! the output with ffprobe. Every helper is public because each test file includes this module and
//! uses a different subset.

#![allow(dead_code)]

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A fresh unique folder under the system temp directory.
pub fn temp_dir(tag: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(&format!("local-llm-{tag}-"))
        .tempdir()
        .expect("could not create temp dir")
}

/// True when ffmpeg and ffprobe can run; prints a skip note otherwise.
pub fn ffmpeg_ready() -> bool {
    let runs = |bin: &str| Command::new(bin).arg("-version").output().map(|o| o.status.success()).unwrap_or(false);
    let ok = runs("ffmpeg") && runs("ffprobe");
    if !ok {
        eprintln!("skipping: ffmpeg/ffprobe not on PATH");
    }
    ok
}

/// Runs ffmpeg with `-y`, panicking with the stderr tail when it fails.
pub fn ffmpeg<I, S>(args: I)
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_string_lossy().into_owned()).collect();
    let out = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(&args)
        .output()
        .expect("could not start ffmpeg");
    assert!(
        out.status.success(),
        "ffmpeg failed:\n  ffmpeg {}\n{}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A moving test clip (160x120, 15 fps), with optional audio, at `name` inside `dir`.
pub fn clip(dir: &Path, name: &str, seconds: f64, audio: bool) -> PathBuf {
    clip_sized(dir, name, seconds, "160x120", audio)
}

/// Like [`clip`] but with an explicit frame size.
pub fn clip_sized(dir: &Path, name: &str, seconds: f64, size: &str, audio: bool) -> PathBuf {
    let out = dir.join(name);
    let mut args: Vec<String> = vec![
        "-f".into(),
        "lavfi".into(),
        "-i".into(),
        format!("testsrc2=size={size}:rate=15:duration={seconds}"),
    ];
    if audio {
        args.extend([
            "-f".into(),
            "lavfi".into(),
            "-i".into(),
            format!("sine=frequency=440:sample_rate=44100:duration={seconds}"),
        ]);
    }
    args.extend(["-c:v".into(), "libx264".into(), "-preset".into(), "ultrafast".into(), "-pix_fmt".into(), "yuv420p".into()]);
    if audio {
        args.extend(["-c:a".into(), "aac".into(), "-shortest".into()]);
    }
    args.push(out.display().to_string());
    ffmpeg(&args);
    out
}

/// A single-frame PNG filled with one colour.
pub fn image(dir: &Path, name: &str, color: &str) -> PathBuf {
    let out = dir.join(name);
    let src = format!("color=c={color}:s=160x120:d=1");
    ffmpeg(["-f", "lavfi", "-i", src.as_str(), "-frames:v", "1", out.to_str().unwrap()]);
    out
}

/// A sine-wave audio file (mono, 44.1 kHz); the container follows the extension.
pub fn tone(dir: &Path, name: &str, seconds: f64, freq: u32) -> PathBuf {
    let out = dir.join(name);
    let src = format!("sine=frequency={freq}:sample_rate=44100:duration={seconds}");
    ffmpeg(["-f", "lavfi", "-i", src.as_str(), out.to_str().unwrap()]);
    out
}

fn probe(path: &Path, args: &[&str]) -> String {
    let out = Command::new("ffprobe")
        .args(["-v", "error"])
        .args(args)
        .arg(path)
        .output()
        .expect("could not start ffprobe");
    assert!(out.status.success(), "ffprobe failed for {}: {}", path.display(), String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Container duration in seconds (0 when unknown).
pub fn duration(path: &Path) -> f64 {
    probe(path, &["-show_entries", "format=duration", "-of", "default=nw=1:nk=1"]).parse().unwrap_or(0.0)
}

/// (width, height) of the first video stream.
pub fn dimensions(path: &Path) -> (u32, u32) {
    let text = probe(path, &["-select_streams", "v:0", "-show_entries", "stream=width,height", "-of", "csv=s=x:p=0"]);
    let (w, h) = text.split_once('x').unwrap_or_else(|| panic!("no video dimensions in {text:?} for {}", path.display()));
    (w.parse().unwrap(), h.parse().unwrap())
}

pub fn has_video(path: &Path) -> bool {
    !probe(path, &["-select_streams", "v", "-show_entries", "stream=index", "-of", "csv=p=0"]).is_empty()
}

pub fn has_audio(path: &Path) -> bool {
    !probe(path, &["-select_streams", "a", "-show_entries", "stream=index", "-of", "csv=p=0"]).is_empty()
}

/// The output exists, is a file and is not empty.
pub fn assert_output(path: &Path) {
    assert!(path.is_file(), "missing output {}", path.display());
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    assert!(size > 0, "empty output {}", path.display());
}

/// The output lasts `expected` seconds, give or take `tolerance`.
pub fn assert_duration(path: &Path, expected: f64, tolerance: f64) {
    let d = duration(path);
    assert!((d - expected).abs() <= tolerance, "{} lasts {d:.2}s, expected {expected:.2}s ± {tolerance}s", path.display());
}

/// A JSON file parsed into a value.
pub fn json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{} is not JSON: {e}", path.display()))
}

/// Number of files with the given extension in `dir`.
pub fn count_ext(dir: &Path, ext: &str) -> usize {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().extension().and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case(ext)))
                .count()
        })
        .unwrap_or(0)
}

/// Whether ffmpeg's drawtext can find a font by itself (needs fontconfig). `compare` draws its
/// labels without a font file, so on machines without a fontconfig config its ffmpeg call cannot
/// run at all.
pub fn drawtext_without_font_works() -> bool {
    let td = temp_dir("drawtext-probe");
    let out = td.path().join("probe.jpg");
    let status = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=32x32:d=0.2",
            "-vf",
            "drawtext=text='x':x=1:y=1:fontsize=8",
            "-frames:v",
            "1",
        ])
        .arg(&out)
        .status();
    status.map(|s| s.success()).unwrap_or(false) && out.is_file()
}
