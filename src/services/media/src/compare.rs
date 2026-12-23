//! Put two videos side by side or stacked, with labels.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub a: PathBuf,
    pub b: PathBuf,
    /// `hstack` or `vstack`.
    pub mode: String,
    pub label_a: String,
    pub label_b: String,
    /// `a`, `b` or `none`.
    pub audio: String,
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self { a: PathBuf::new(), b: PathBuf::new(), mode: "hstack".into(), label_a: "A".into(), label_b: "B".into(), audio: "a".into(), out: None }
    }
}

/// Escapes text for a `drawtext` filter argument.
fn escape_label(s: &str) -> String {
    s.replace('\\', "\\\\").replace(':', "\\:").replace('\'', "'\\''").replace('%', "\\%")
}

/// The `filter_complex` graph for the chosen layout. `font` is passed to drawtext when known:
/// without a font file ffmpeg relies on fontconfig, which is not configured everywhere.
pub fn filter(o: &Options, font: Option<&std::path::Path>) -> String {
    let (a, b) = (escape_label(&o.label_a), escape_label(&o.label_b));
    let (w, stack) = if o.mode == "vstack" { (1280, "vstack") } else { (960, "hstack") };
    let font = font.map(|f| format!(":fontfile={}", crate::overlay::escape_path(f))).unwrap_or_default();
    let draw = |label: &str| format!("drawtext=text='{label}':x=20:y=20:fontsize=36:fontcolor=white:box=1:boxcolor=black@0.4:boxborderw=8{font}");
    format!(
        "[0:v]scale={w}:-2,{d0}[v0];[1:v]scale={w}:-2,{d1}[v1];[v0][v1]{stack}=inputs=2[v]",
        d0 = draw(&a),
        d1 = draw(&b),
    )
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    for p in [&o.a, &o.b] {
        if !p.is_file() { return Err(format!("not found: {}", p.display())); }
    }
    let out_dir = super::out_dir(o.out.clone(), "workflows/compare");
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join(format!("compare_{}.mp4", if o.mode == "vstack" { "vstack" } else { "hstack" }));
    let mut cmd = Command::new(&ff);
    cmd.args(["-y", "-i"]).arg(&o.a).arg("-i").arg(&o.b)
        .args(["-filter_complex", &filter(o, crate::overlay::default_font().as_deref()), "-map", "[v]"]);
    match o.audio.as_str() {
        "b" => { cmd.args(["-map", "1:a?"]); }
        "none" => { cmd.arg("-an"); }
        _ => { cmd.args(["-map", "0:a?"]); }
    }
    cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", "20", "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart"]).arg(&out);
    proc::run(&mut cmd)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hstack_scales_to_half_width() {
        let f = filter(&Options::default(), None);
        assert!(f.contains("scale=960:-2"));
        assert!(f.contains("hstack=inputs=2"));
        assert!(f.contains("text='A'"));
    }

    #[test]
    fn vstack_scales_to_1280() {
        let f = filter(&Options { mode: "vstack".into(), label_a: "Before".into(), ..Default::default() }, None);
        assert!(f.contains("scale=1280:-2"));
        assert!(f.contains("vstack=inputs=2"));
        assert!(f.contains("text='Before'"));
    }

    #[test]
    fn a_font_file_is_passed_to_drawtext() {
        let f = filter(&Options::default(), Some(std::path::Path::new("C:/Windows/Fonts/segoeui.ttf")));
        assert!(f.contains(":fontfile=C\\\\:/Windows/Fonts/segoeui.ttf"), "{f}");
    }

    #[test]
    fn escapes_drawtext_specials() {
        assert_eq!(escape_label("a:b'c%d"), "a\\:b'\\''c\\%d");
    }
}
