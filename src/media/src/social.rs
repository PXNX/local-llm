//! Export a video into social media preset formats with optional captions, title and brand
//! overlays.

use std::path::{Path, PathBuf};
use std::process::Command;

use local_llm_core::proc;
use serde::Deserialize;

use super::overlay::{default_font, escape_path};

/// Name, width and height of every export preset.
pub const PRESETS: &[(&str, u32, u32)] =
    &[("vertical", 1080, 1920), ("square", 1080, 1080), ("landscape", 1920, 1080), ("portrait", 1080, 1350)];

pub fn preset(name: &str) -> Option<(u32, u32)> {
    PRESETS.iter().find(|(n, _, _)| *n == name).map(|(_, w, h)| (*w, *h))
}

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    /// Preset names; vertical, square and landscape when empty.
    pub presets: Vec<String>,
    /// `crop` to fill the frame or `pad` to fit everything inside it.
    pub mode: String,
    pub captions: Option<PathBuf>,
    pub title: String,
    /// A brand_kit.json with handle/name and logo/watermark.
    pub brand_kit: Option<PathBuf>,
    /// Output folder.
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            presets: Vec::new(),
            mode: "crop".into(),
            captions: None,
            title: String::new(),
            brand_kit: None,
            out: None,
        }
    }
}

/// The brand kit fields the export uses.
#[derive(Debug, Default, Deserialize)]
pub struct Brand {
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub logo: String,
    #[serde(default)]
    pub watermark: String,
}

impl Brand {
    /// Reads a brand kit file; a missing or broken one is simply empty.
    pub fn load(path: Option<&Path>) -> Self {
        path.and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// What is printed in the corner: the handle, else the brand name.
    pub fn handle(&self) -> &str {
        if self.handle.trim().is_empty() { self.name.trim() } else { self.handle.trim() }
    }

    /// The image to put top-right: the logo, else the watermark.
    pub fn logo(&self) -> Option<&str> {
        [self.logo.trim(), self.watermark.trim()].into_iter().find(|s| !s.is_empty())
    }
}

/// File names of the drawtext overlays and the font they use (written next to the exports).
pub struct TextFiles<'a> {
    pub title: Option<&'a str>,
    pub handle: Option<&'a str>,
    pub font: Option<&'a Path>,
}

/// A path inside single quotes: the subtitles filter unescapes once less than drawtext does.
fn quoted_path(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").replace(':', "\\:")
}

/// Scale/crop (or pad) to the preset size, then captions, title and handle.
pub fn video_filters(o: &Options, w: u32, h: u32, captions: Option<&Path>, texts: &TextFiles<'_>) -> Vec<String> {
    let mut vf = Vec::new();
    if o.mode == "pad" {
        vf.push(format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black"));
    } else {
        vf.push(format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}"));
    }
    if let Some(cap) = captions {
        vf.push(format!("subtitles='{}'", quoted_path(cap)));
    }
    let font = texts.font.map(|f| format!(":fontfile={}", escape_path(f))).unwrap_or_default();
    if let Some(file) = texts.title {
        vf.push(format!(
            "drawtext=textfile='{file}':x=(w-text_w)/2:y=h*0.08:fontsize=48:fontcolor=white:box=1:boxcolor=black@0.45:boxborderw=12{font}"
        ));
    }
    if let Some(file) = texts.handle {
        vf.push(format!(
            "drawtext=textfile='{file}':x=w-tw-40:y=h-th-40:fontsize=28:fontcolor=white:box=1:boxcolor=black@0.35:boxborderw=8{font}"
        ));
    }
    vf
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() {
        return Err(format!("input not found: {}", o.input.display()));
    }
    let abs = |p: &Path| std::path::absolute(p).map_err(|e| format!("could not resolve {}: {e}", p.display()));
    let out_dir = abs(&o.out.clone().unwrap_or_else(|| PathBuf::from("workflows/social/out")))?;
    super::ensure_dir(&out_dir)?;
    let input = abs(&o.input)?;
    let captions = match &o.captions {
        Some(c) if c.is_file() => Some(abs(c)?),
        _ => None,
    };
    let brand = Brand::load(o.brand_kit.as_deref());
    let logo = brand.logo().and_then(|l| abs(Path::new(l)).ok()).filter(|p| p.is_file());
    let font = default_font();

    // The drawtext overlays read their text from files in the output folder, so any character
    // survives the filter graph.
    let title_file = (!o.title.is_empty()).then_some("social_title.txt");
    let handle_file = (!brand.handle().is_empty()).then_some("social_handle.txt");
    if title_file.is_some() {
        std::fs::write(out_dir.join("social_title.txt"), &o.title).map_err(|e| e.to_string())?;
    }
    if handle_file.is_some() {
        std::fs::write(out_dir.join("social_handle.txt"), brand.handle()).map_err(|e| e.to_string())?;
    }

    let names: Vec<String> = if o.presets.is_empty() {
        vec!["vertical".into(), "square".into(), "landscape".into()]
    } else {
        o.presets.clone()
    };
    let mut made: Vec<PathBuf> = Vec::new();
    for name in names {
        let Some((w, h)) = preset(&name) else { continue };
        let out = out_dir.join(format!("{}_{name}_{w}x{h}.mp4", super::stem(&o.input)));
        let texts = TextFiles { title: title_file, handle: handle_file, font: font.as_deref() };
        let vf = video_filters(o, w, h, captions.as_deref(), &texts);

        let mut cmd = Command::new(&ff);
        cmd.current_dir(&out_dir).arg("-y").arg("-i").arg(&input);
        match &logo {
            Some(logo) => {
                cmd.arg("-i").arg(logo);
                let graph = format!("[0:v]{}[v0];[1:v]scale=iw*0.12:-1[lg];[v0][lg]overlay=W-w-30:30[v]", vf.join(","));
                cmd.args(["-filter_complex", &graph, "-map", "[v]", "-map", "0:a?"]);
            }
            None => {
                cmd.args(["-vf", &vf.join(",")]);
            }
        }
        cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", "20", "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart"]);
        cmd.arg(&out);
        proc::run(&mut cmd)?;
        made.push(out);
    }
    let meta = serde_json::json!({ "input": o.input, "outputs": made });
    let _ = super::write_json(&out_dir.join("social_exports.json"), &meta);
    Ok(out_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options {
        Options { input: PathBuf::from("a.mp4"), ..Default::default() }
    }

    #[test]
    fn preset_sizes() {
        assert_eq!(preset("vertical"), Some((1080, 1920)));
        assert_eq!(preset("square"), Some((1080, 1080)));
        assert_eq!(preset("portrait"), Some((1080, 1350)));
        assert_eq!(preset("nope"), None);
    }

    #[test]
    fn crop_fills_and_pad_fits() {
        let texts = TextFiles { title: None, handle: None, font: None };
        let o = opts();
        assert_eq!(video_filters(&o, 1080, 1920, None, &texts), ["scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920"]);
        let o = Options { mode: "pad".into(), ..opts() };
        assert_eq!(video_filters(&o, 1080, 1080, None, &texts), ["scale=1080:1080:force_original_aspect_ratio=decrease,pad=1080:1080:(ow-iw)/2:(oh-ih)/2:black"]);
    }

    #[test]
    fn captions_and_texts_stack_in_order() {
        let texts = TextFiles { title: Some("t.txt"), handle: Some("h.txt"), font: Some(Path::new("C:/f.ttf")) };
        let vf = video_filters(&opts(), 1920, 1080, Some(Path::new("C:/caps/a.srt")), &texts);
        assert_eq!(vf.len(), 4);
        assert!(vf[0].starts_with("scale=1920:1080"));
        assert_eq!(vf[1], "subtitles='C\\:/caps/a.srt'");
        assert!(vf[2].contains("drawtext=textfile='t.txt'") && vf[2].contains("fontfile=C\\\\:/f.ttf"));
        assert!(vf[3].contains("drawtext=textfile='h.txt'") && vf[3].contains("x=w-tw-40"));
    }

    #[test]
    fn brand_falls_back_to_name_and_watermark() {
        let b = Brand { name: "Studio".into(), watermark: "wm.png".into(), ..Default::default() };
        assert_eq!(b.handle(), "Studio");
        assert_eq!(b.logo(), Some("wm.png"));
        let b = Brand { handle: "@a".into(), logo: "logo.png".into(), watermark: "wm.png".into(), ..Default::default() };
        assert_eq!(b.handle(), "@a");
        assert_eq!(b.logo(), Some("logo.png"));
    }

    #[test]
    fn broken_brand_kit_is_empty() {
        let dir = std::env::temp_dir().join(format!("llm-social-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("brand_kit.json");
        std::fs::write(&file, "{not json").unwrap();
        assert_eq!(Brand::load(Some(&file)).handle(), "");
        assert_eq!(Brand::load(None).logo(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
