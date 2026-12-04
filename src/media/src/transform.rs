//! Resize, crop, rotate, flip and pad a video.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    pub width: u32,
    pub height: u32,
    /// `contain` (pad), `cover` (crop) or `stretch`.
    pub fit: String,
    /// `0`, `90`, `180` or `270`.
    pub rotate: String,
    pub flip_h: bool,
    pub flip_v: bool,
    /// `w:h:x:y`.
    pub crop: String,
    pub pad_color: String,
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self { input: PathBuf::new(), width: 0, height: 0, fit: "contain".into(), rotate: "0".into(), flip_h: false, flip_v: false, crop: String::new(), pad_color: "black".into(), out: None }
    }
}

/// The `-vf` chain for the options, never empty.
pub fn filter_chain(o: &Options) -> String {
    let mut vf = Vec::new();
    if !o.crop.trim().is_empty() {
        vf.push(format!("crop={}", o.crop.trim()));
    }
    let (w, h) = (o.width, o.height);
    if w > 0 && h > 0 {
        match o.fit.as_str() {
            "stretch" => vf.push(format!("scale={w}:{h}")),
            "cover" => vf.push(format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}")),
            _ => vf.push(format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:{}", o.pad_color)),
        }
    } else if w > 0 {
        vf.push(format!("scale={w}:-2"));
    } else if h > 0 {
        vf.push(format!("scale=-2:{h}"));
    }
    match o.rotate.as_str() {
        "90" => vf.push("transpose=1".into()),
        "180" => vf.push("transpose=1,transpose=1".into()),
        "270" => vf.push("transpose=2".into()),
        _ => {}
    }
    if o.flip_h { vf.push("hflip".into()); }
    if o.flip_v { vf.push("vflip".into()); }
    if vf.is_empty() { "null".into() } else { vf.join(",") }
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() { return Err(format!("not found: {}", o.input.display())); }
    let out_dir = super::out_dir(o.out.clone(), "workflows/transform");
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join(format!("{}_transform.{}", super::stem(&o.input), super::ext(&o.input)));
    let vf = filter_chain(o);
    let mut cmd = Command::new(&ff);
    cmd.arg("-y").arg("-i").arg(&o.input).args(["-vf", &vf])
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-c:a", "copy", "-movflags", "+faststart"])
        .arg(&out);
    proc::run(&mut cmd)?;
    let sidecar = serde_json::json!({ "input": o.input.display().to_string(), "output": out.display().to_string(), "vf": vf });
    let _ = super::write_json(&out_dir.join(format!("{}_transform.json", super::stem(&o.input))), &sidecar);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contain_pads_and_scales() {
        let o = Options { width: 1920, height: 1080, ..Default::default() };
        assert_eq!(filter_chain(&o), "scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2:black");
    }

    #[test]
    fn cover_crops_and_rotates() {
        let o = Options { width: 1080, height: 1920, fit: "cover".into(), rotate: "90".into(), ..Default::default() };
        assert_eq!(filter_chain(&o), "scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,transpose=1");
    }

    #[test]
    fn single_side_and_flips() {
        let o = Options { width: 1280, flip_h: true, ..Default::default() };
        assert_eq!(filter_chain(&o), "scale=1280:-2,hflip");
    }

    #[test]
    fn empty_is_null() {
        assert_eq!(filter_chain(&Options::default()), "null");
    }
}
