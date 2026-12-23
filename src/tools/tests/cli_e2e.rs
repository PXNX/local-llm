use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn exe() -> String { env!("CARGO_BIN_EXE_local-llm-tools").to_string() }

fn have_ffmpeg() -> bool {
    let ok = Command::new("ffmpeg").arg("-version").output().map(|o| o.status.success()).unwrap_or(false);
    if !ok {
        eprintln!("skipping: ffmpeg not on PATH");
    }
    ok
}

fn ffmpeg(args: &[&str]) {
    let out = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .output()
        .expect("could not start ffmpeg");
    assert!(out.status.success(), "ffmpeg failed:\n{}", String::from_utf8_lossy(&out.stderr));
}

/// A 1 s 160x120 test clip with audio.
fn make_clip(dir: &Path) -> PathBuf {
    let out = dir.join("clip.mp4");
    let out_arg = out.to_str().unwrap().to_string();
    ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc2=size=160x120:rate=15:duration=1",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:sample_rate=44100:duration=1",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-shortest",
        &out_arg,
    ]);
    out
}

/// A 1 s sine tone; the container follows the extension.
fn make_tone(dir: &Path, name: &str) -> PathBuf {
    let out = dir.join(name);
    let out_arg = out.to_str().unwrap().to_string();
    ffmpeg(&["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=44100:duration=1", &out_arg]);
    out
}

#[test]
fn asset_scan_writes_manifest() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.txt"), "hello").unwrap();
    fs::write(src.join("b.jpg"), "fake").unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["asset-scan","--scan-dir"]).arg(&src).args(["--out"]).arg(&out).status().unwrap();
    assert!(status.success());
    let manifest = out.join("assets_manifest.json");
    assert!(manifest.exists());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(manifest).unwrap()).unwrap();
    assert_eq!(v["count"].as_u64().unwrap(), 2);
}

#[test]
fn chapters_help_runs() {
    let status = Command::new(exe()).args(["chapters","--help"]).status().unwrap();
    assert!(status.success());
}


#[test]
fn gallery_writes_manifest_and_html() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.png"), "fakepng").unwrap();
    fs::write(src.join("b.mp4"), "fake").unwrap();
    fs::write(src.join("c.txt"), "ignore").unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["gallery","--scan-dir"]).arg(&src).args(["--out"]).arg(&out).status().unwrap();
    assert!(status.success());
    let manifest = out.join("gallery_manifest.json");
    let html = out.join("gallery.html");
    assert!(manifest.exists());
    assert!(html.exists());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(manifest).unwrap()).unwrap();
    assert_eq!(v["count"].as_u64().unwrap(), 2);
    let h = fs::read_to_string(html).unwrap();
    assert!(h.contains("<img") || h.contains("<video"));
}

#[test]
fn media_qa_reports_missing_file() {
    let td = tempfile::tempdir().unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["media-qa","--input","C:/definitely/not/here.mp4","--out"]).arg(&out).status().unwrap();
    // returns 1 for issues
    assert!(!status.success());
    let report = out.join("qa_report.json");
    assert!(report.exists());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(report).unwrap()).unwrap();
    assert!(!v["ok"].as_bool().unwrap());
}

#[test]
fn asset_scan_limit_and_ext() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.png"), "1").unwrap();
    fs::write(src.join("b.jpg"), "2").unwrap();
    fs::write(src.join("c.txt"), "3").unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["asset-scan","--scan-dir"]).arg(&src).args(["--ext",".png","--out"]).arg(&out).status().unwrap();
    assert!(status.success());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(out.join("assets_manifest.json")).unwrap()).unwrap();
    assert_eq!(v["count"].as_u64().unwrap(), 1);
}

#[test]
fn adjust_cli_writes_the_adjusted_video() {
    if !have_ffmpeg() { return; }
    let td = tempfile::tempdir().unwrap();
    let clip = make_clip(td.path());
    let out = td.path().join("out");
    let status = Command::new(exe())
        .args(["adjust", "--input"]).arg(&clip)
        .args(["--brightness", "0.1", "--contrast", "1.2", "--fade-in", "0.2", "--fade-out", "0.2", "--out"]).arg(&out)
        .status().unwrap();
    assert!(status.success());
    let expected = out.join("clip_adjust.mp4");
    assert!(expected.is_file(), "missing {}", expected.display());
    assert!(fs::metadata(&expected).unwrap().len() > 0);
}

#[test]
fn audio_mix_cli_writes_the_mix() {
    if !have_ffmpeg() { return; }
    let td = tempfile::tempdir().unwrap();
    let voice = make_tone(td.path(), "voice.wav");
    let music = make_tone(td.path(), "music.wav");
    let out = td.path().join("mix.mp3");
    let status = Command::new(exe())
        .args(["audio-mix", "--voice"]).arg(&voice)
        .args(["--music"]).arg(&music)
        .args(["--format", "mp3", "--loudnorm", "--out"]).arg(&out)
        .status().unwrap();
    assert!(status.success());
    assert!(out.is_file() && fs::metadata(&out).unwrap().len() > 0, "missing {}", out.display());
}

#[test]
fn overlay_cli_writes_the_text_overlay() {
    if !have_ffmpeg() { return; }
    let td = tempfile::tempdir().unwrap();
    let clip = make_clip(td.path());
    let out = td.path().join("out");
    let status = Command::new(exe())
        .args(["overlay", "--input"]).arg(&clip)
        .args(["--text", "cli overlay", "--box", "--font-size", "24", "--out"]).arg(&out)
        .status().unwrap();
    assert!(status.success());
    let expected = out.join("clip_overlay.mp4");
    assert!(expected.is_file(), "missing {}", expected.display());
    assert!(fs::metadata(&expected).unwrap().len() > 0);
}

#[test]
fn social_cli_exports_two_presets() {
    if !have_ffmpeg() { return; }
    let td = tempfile::tempdir().unwrap();
    let clip = make_clip(td.path());
    let out = td.path().join("out");
    let status = Command::new(exe())
        .args(["social", "--input"]).arg(&clip)
        .args(["--preset", "square", "--preset", "landscape", "--out"]).arg(&out)
        .status().unwrap();
    assert!(status.success());
    assert!(out.join("clip_square_1080x1080.mp4").is_file());
    assert!(out.join("clip_landscape_1920x1080.mp4").is_file());
}
