//! Add text, an image/logo overlay or a watermark to a video.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    pub text: String,
    /// ffmpeg expression, e.g. `(w-text_w)/2`
    pub text_x: String,
    pub text_y: String,
    pub font_size: u32,
    pub font_color: String,
    pub text_box: bool,
    pub box_color: String,
    pub image: Option<PathBuf>,
    pub image_x: String,
    pub image_y: String,
    pub image_scale: f32,
    pub image_opacity: f32,
    /// Font file for the text; a common system font when empty (drawtext needs one).
    pub font: Option<PathBuf>,
    /// Output folder (the file keeps the input's name with `_overlay`).
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            text: String::new(),
            text_x: "(w-text_w)/2".into(),
            text_y: "h-th-40".into(),
            font_size: 48,
            font_color: "white".into(),
            text_box: false,
            box_color: "black@0.5".into(),
            image: None,
            image_x: "W-w-20".into(),
            image_y: "H-h-20".into(),
            image_scale: 1.0,
            image_opacity: 1.0,
            font: None,
            out: None,
        }
    }
}

/// Escapes a string for `drawtext`'s `text=`.
pub fn escape_text(text: &str) -> String {
    // Inside the single quotes ffmpeg does not process escapes, so a quote is written by
    // closing the quoted section, escaping it, and opening a new one: 'a'\''b'.
    text.replace('\\', "\\\\").replace(':', "\\:").replace('\'', "'\\''")
}

/// A font file that exists on this machine, so drawtext works without fontconfig.
pub fn default_font() -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf", "C:/Windows/Fonts/tahoma.ttf"]
    } else if cfg!(target_os = "macos") {
        &["/System/Library/Fonts/Supplemental/Arial.ttf", "/Library/Fonts/Arial.ttf"]
    } else {
        &["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"]
    };
    candidates.iter().map(PathBuf::from).find(|p| p.is_file())
}

/// A path as an ffmpeg filter option value: forward slashes and a double-escaped drive colon
/// (one level for the filter graph, one for the option parser).
pub fn escape_path(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/").replace(':', "\\\\:")
}

/// The `-filter_complex` graph, always ending in `[vout]`. `text_file` (a name relative to the
/// working directory) is used instead of `text=` when given: any text then works unescaped.
pub fn filter_graph(o: &Options, font: Option<&std::path::Path>, text_file: Option<&str>) -> String {
    let mut filters: Vec<String> = Vec::new();
    let mut last = "[0:v]".to_string();
    if o.image.is_some() {
        let mut pre: Vec<String> = Vec::new();
        if o.image_scale != 1.0 {
            pre.push(format!("scale=iw*{}:ih*{}", o.image_scale, o.image_scale));
        }
        if o.image_opacity < 1.0 {
            pre.push(format!("format=rgba,colorchannelmixer=aa={}", o.image_opacity));
        }
        let mut ov = "[1:v]".to_string();
        if !pre.is_empty() {
            filters.push(format!("{ov}{}[ov]", pre.join(",")));
            ov = "[ov]".into();
        }
        filters.push(format!("{last}{ov}overlay={}:{}[v1]", o.image_x, o.image_y));
        last = "[v1]".into();
    }
    if !o.text.is_empty() || text_file.is_some() {
        let text = match text_file {
            Some(file) => format!("textfile='{file}'"),
            None => format!("text='{}'", escape_text(&o.text)),
        };
        let mut draw = format!(
            "drawtext={text}:fontsize={}:fontcolor={}:x={}:y={}",
            o.font_size,
            o.font_color,
            o.text_x,
            o.text_y
        );
        if let Some(font) = font {
            draw.push_str(&format!(":fontfile={}", escape_path(font)));
        }
        if o.text_box {
            draw.push_str(&format!(":box=1:boxcolor={}:boxborderw=12", o.box_color));
        }
        filters.push(format!("{last}{draw}[vout]"));
        last = "[vout]".into();
    }
    if last != "[vout]" {
        if filters.is_empty() {
            filters.push(format!("{last}null[vout]"));
        } else if let Some(prev) = filters.last_mut() {
            *prev = format!("{}[vout]", prev.rsplit_once('[').map(|(a, _)| a).unwrap_or(prev));
        }
    }
    filters.join(";")
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() {
        return Err(format!("not found: {}", o.input.display()));
    }
    if o.text.is_empty() && o.image.is_none() {
        return Err("provide text or an image overlay".into());
    }
    if let Some(img) = &o.image
        && !img.is_file()
    {
        return Err(format!("not found: {}", img.display()));
    }
    // Absolute paths because the command runs inside the output folder: the text goes through a
    // file there, which sidesteps every quoting rule for arbitrary user text.
    let abs = |p: &std::path::Path| std::path::absolute(p).map_err(|e| format!("could not resolve {}: {e}", p.display()));
    let out_dir = abs(&o.out.clone().unwrap_or_else(|| PathBuf::from("workflows/overlay/out")))?;
    super::ensure_dir(&out_dir)?;
    let input = abs(&o.input)?;
    let image = o.image.as_deref().map(abs).transpose()?;
    let out = out_dir.join(format!("{}_overlay.{}", super::stem(&o.input), super::ext(&o.input)));
    let text_file = if o.text.is_empty() {
        None
    } else {
        let name = format!("{}_overlay_text.txt", super::stem(&o.input));
        std::fs::write(out_dir.join(&name), &o.text).map_err(|e| format!("could not write {name}: {e}"))?;
        Some(name)
    };

    let mut cmd = Command::new(&ff);
    cmd.current_dir(&out_dir);
    cmd.arg("-y").arg("-i").arg(&input);
    if let Some(img) = &image {
        cmd.arg("-i").arg(img);
    }
    let font = o.font.clone().or_else(default_font);
    cmd.arg("-filter_complex").arg(filter_graph(o, font.as_deref(), text_file.as_deref()));
    cmd.args(["-map", "[vout]", "-map", "0:a?"]);
    cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-c:a", "copy", "-movflags", "+faststart"]);
    cmd.arg(&out);
    proc::run(&mut cmd)?;
    let meta = serde_json::json!({ "input": o.input, "output": out });
    let _ = super::write_json(&out_dir.join(format!("{}_overlay.json", super::stem(&o.input))), &meta);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options {
        Options { input: PathBuf::from("a.mp4"), ..Default::default() }
    }

    #[test]
    fn text_only_ends_in_vout() {
        let o = Options { text: "hello".into(), ..opts() };
        assert_eq!(filter_graph(&o, None, None), "[0:v]drawtext=text='hello':fontsize=48:fontcolor=white:x=(w-text_w)/2:y=h-th-40[vout]");
    }

    #[test]
    fn image_then_text_chains_labels() {
        let o = Options {
            image: Some(PathBuf::from("logo.png")),
            image_scale: 0.5,
            image_opacity: 0.8,
            text: "hi".into(),
            text_box: true,
            ..opts()
        };
        let g = filter_graph(&o, None, None);
        assert!(g.starts_with("[1:v]scale=iw*0.5:ih*0.5,format=rgba,colorchannelmixer=aa=0.8[ov];"));
        assert!(g.contains("[0:v][ov]overlay=W-w-20:H-h-20[v1];"));
        assert!(g.ends_with("drawtext=text='hi':fontsize=48:fontcolor=white:x=(w-text_w)/2:y=h-th-40:box=1:boxcolor=black@0.5:boxborderw=12[vout]"));
    }

    #[test]
    fn image_only_is_renamed_to_vout() {
        let o = Options { image: Some(PathBuf::from("logo.png")), ..opts() };
        assert_eq!(filter_graph(&o, None, None), "[0:v][1:v]overlay=W-w-20:H-h-20[vout]");
    }

    #[test]
    fn drawtext_special_characters_are_escaped() {
        assert_eq!(escape_text(r"a\b:c'd"), r"a\\b\:c'\''d");
    }

    #[test]
    fn a_text_file_replaces_the_inline_text() {
        let o = Options { text: "a: b's \"c\"".into(), ..opts() };
        let g = filter_graph(&o, None, Some("clip_overlay_text.txt"));
        assert!(g.contains("drawtext=textfile='clip_overlay_text.txt':fontsize=48"));
        assert!(!g.contains("text='"));
    }

    #[test]
    fn a_font_file_is_passed_to_drawtext() {
        let o = Options { text: "hi".into(), ..opts() };
        let g = filter_graph(&o, Some(std::path::Path::new("C:/Windows/Fonts/segoeui.ttf")), None);
        assert!(g.contains(":fontfile=C\\\\:/Windows/Fonts/segoeui.ttf"));
        // image only: the font never shows up
        let o = Options { image: Some(PathBuf::from("l.png")), ..opts() };
        assert!(!filter_graph(&o, Some(std::path::Path::new("C:/f.ttf")), None).contains("fontfile"));
    }
}
