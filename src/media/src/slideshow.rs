//! Turn a list of images into a slideshow video, optionally with music.

use std::path::{Path, PathBuf};
use std::process::Command;

use local_llm_core::proc;

const IMAGE_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];

#[derive(Debug, Clone)]
pub struct Options {
    /// Image files or folders (folders are scanned for images, sorted).
    pub inputs: Vec<PathBuf>,
    pub audio: String,
    pub duration: f64,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    /// `contain` (letterbox) or `cover` (fill and crop).
    pub fit: String,
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self { inputs: Vec::new(), audio: String::new(), duration: 3.0, fps: 30, width: 1920, height: 1080, fit: "contain".into(), out: None }
    }
}

fn is_image(p: &Path) -> bool {
    p.extension().and_then(|s| s.to_str()).is_some_and(|e| IMAGE_EXTS.contains(&e.to_lowercase().as_str()))
}

/// Expands files and folders into a sorted image list.
pub fn collect_images(inputs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in inputs {
        if p.is_dir() {
            let mut found: Vec<PathBuf> = std::fs::read_dir(p)
                .map(|rd| rd.flatten().map(|e| e.path()).filter(|f| f.is_file() && is_image(f)).collect())
                .unwrap_or_default();
            found.sort();
            out.extend(found);
        } else if p.is_file() && is_image(p) {
            out.push(p.clone());
        }
    }
    out
}

/// The concat-demuxer list: every image followed by its duration, last one repeated.
pub fn concat_list(images: &[PathBuf], duration: f64) -> String {
    let dur = duration.max(0.2);
    let mut lines = Vec::new();
    for img in images {
        lines.push(format!("file '{}'", img.canonicalize().unwrap_or_else(|_| img.clone()).display().to_string().replace('\\', "/")));
        lines.push(format!("duration {dur}"));
    }
    if let Some(last) = images.last() {
        lines.push(format!("file '{}'", last.canonicalize().unwrap_or_else(|_| last.clone()).display().to_string().replace('\\', "/")));
    }
    lines.join("\n")
}

/// The scale/pad filter for the fit mode.
pub fn video_filter(o: &Options) -> String {
    let (w, h) = (o.width.max(2), o.height.max(2));
    if o.fit == "cover" {
        format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},format=yuv420p")
    } else {
        format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black,format=yuv420p")
    }
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    let images = collect_images(&o.inputs);
    if images.is_empty() { return Err("no images found".into()); }
    let out_dir = super::out_dir(o.out.clone(), "workflows/slideshow");
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join("slideshow.mp4");
    let list = out_dir.join(".slideshow-list.txt");
    std::fs::write(&list, concat_list(&images, o.duration)).map_err(|e| format!("could not write list: {e}"))?;

    let mut cmd = Command::new(&ff);
    cmd.args(["-y", "-f", "concat", "-safe", "0", "-i"]).arg(&list);
    let audio = PathBuf::from(o.audio.trim());
    let with_audio = !o.audio.trim().is_empty() && audio.is_file();
    if with_audio { cmd.arg("-i").arg(&audio); }
    cmd.args(["-vf", &video_filter(o), "-r", &o.fps.max(1).to_string()])
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "20"]);
    if with_audio { cmd.args(["-c:a", "aac", "-shortest"]); }
    cmd.args(["-movflags", "+faststart"]).arg(&out);
    let result = proc::run(&mut cmd);
    let _ = std::fs::remove_file(&list);
    result?;
    let sidecar = serde_json::json!({
        "images": images.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        "audio": o.audio,
        "output": out.display().to_string(),
    });
    let _ = super::write_json(&out_dir.join("slideshow.json"), &sidecar);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_for_fit() {
        let contain = video_filter(&Options::default());
        assert!(contain.contains("force_original_aspect_ratio=decrease"));
        assert!(contain.contains("pad=1920:1080"));
        let cover = video_filter(&Options { fit: "cover".into(), ..Default::default() });
        assert!(cover.contains("force_original_aspect_ratio=increase"));
        assert!(cover.contains("crop=1920:1080"));
    }

    #[test]
    fn concat_repeats_last_image() {
        let images = vec![PathBuf::from("a.png"), PathBuf::from("b.png")];
        let list = concat_list(&images, 2.5);
        assert_eq!(list.lines().filter(|l| l.starts_with("file ")).count(), 3);
        assert!(list.contains("duration 2.5"));
    }

    #[test]
    fn duration_has_a_floor() {
        let list = concat_list(&[PathBuf::from("a.png")], 0.0);
        assert!(list.contains("duration 0.2"));
    }
}
