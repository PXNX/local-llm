//! Adjust video color/filters: brightness, contrast, saturation, gamma, fade, vignette, grayscale.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    /// -1..1
    pub brightness: f32,
    /// 0..3
    pub contrast: f32,
    /// 0..3
    pub saturation: f32,
    /// 0.1..10
    pub gamma: f32,
    pub vignette: bool,
    pub grayscale: bool,
    pub fade_in: f32,
    pub fade_out: f32,
    /// Needed for fade-out; probed from the input when 0.
    pub duration: f64,
    /// Output folder (the file keeps the input's name with `_adjust`).
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            gamma: 1.0,
            vignette: false,
            grayscale: false,
            fade_in: 0.0,
            fade_out: 0.0,
            duration: 0.0,
            out: None,
        }
    }
}

/// The `-vf` chain; only the values that differ from neutral are emitted.
pub fn video_filter(o: &Options, duration: f64) -> String {
    let mut eq: Vec<String> = Vec::new();
    if o.brightness != 0.0 {
        eq.push(format!("brightness={}", o.brightness));
    }
    if o.contrast != 1.0 {
        eq.push(format!("contrast={}", o.contrast));
    }
    if o.saturation != 1.0 {
        eq.push(format!("saturation={}", o.saturation));
    }
    if o.gamma != 1.0 {
        eq.push(format!("gamma={}", o.gamma));
    }
    let mut vf: Vec<String> = Vec::new();
    if !eq.is_empty() {
        vf.push(format!("eq={}", eq.join(":")));
    }
    if o.grayscale {
        vf.push("hue=s=0".into());
    }
    if o.vignette {
        vf.push("vignette".into());
    }
    if o.fade_in > 0.0 {
        vf.push(format!("fade=t=in:st=0:d={}", o.fade_in));
    }
    if o.fade_out > 0.0 && duration > 0.0 {
        vf.push(format!("fade=t=out:st={}:d={}", (duration - o.fade_out as f64).max(0.0), o.fade_out));
    }
    if vf.is_empty() {
        vf.push("null".into());
    }
    vf.join(",")
}

/// The `-af` chain, empty when no audio fade is wanted (the audio is then stream-copied).
pub fn audio_filter(o: &Options, duration: f64) -> String {
    let mut af: Vec<String> = Vec::new();
    if o.fade_in > 0.0 {
        af.push(format!("afade=t=in:st=0:d={}", o.fade_in));
    }
    if o.fade_out > 0.0 && duration > 0.0 {
        af.push(format!("afade=t=out:st={}:d={}", (duration - o.fade_out as f64).max(0.0), o.fade_out));
    }
    af.join(",")
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() {
        return Err(format!("not found: {}", o.input.display()));
    }
    let duration = if o.duration > 0.0 { o.duration } else { proc::duration(&o.input).unwrap_or(0.0) };
    let out_dir = o.out.clone().unwrap_or_else(|| PathBuf::from("workflows/adjust/out"));
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join(format!("{}_adjust.{}", super::stem(&o.input), super::ext(&o.input)));

    let mut cmd = Command::new(&ff);
    cmd.arg("-y").arg("-i").arg(&o.input).args(["-vf", &video_filter(o, duration)]);
    let af = audio_filter(o, duration);
    if af.is_empty() {
        cmd.args(["-c:a", "copy"]);
    } else {
        cmd.args(["-af", &af, "-c:a", "aac"]);
    }
    cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-movflags", "+faststart"]);
    cmd.arg(&out);
    proc::run(&mut cmd)?;
    let meta = serde_json::json!({ "input": o.input, "output": out, "vf": video_filter(o, duration) });
    let _ = super::write_json(&out_dir.join(format!("{}_adjust.json", super::stem(&o.input))), &meta);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options {
        Options { input: PathBuf::from("a.mp4"), ..Default::default() }
    }

    #[test]
    fn neutral_is_a_null_filter() {
        let o = opts();
        assert_eq!(video_filter(&o, 10.0), "null");
        assert_eq!(audio_filter(&o, 10.0), "");
    }

    #[test]
    fn only_changed_values_are_in_the_eq() {
        let o = Options { brightness: 0.1, contrast: 1.2, ..opts() };
        let vf = video_filter(&o, 10.0);
        assert_eq!(vf, "eq=brightness=0.1:contrast=1.2");
        let o = Options { saturation: 0.0, grayscale: true, vignette: true, ..opts() };
        assert_eq!(video_filter(&o, 10.0), "eq=saturation=0,hue=s=0,vignette");
    }

    #[test]
    fn fades_need_a_known_duration() {
        let o = Options { fade_in: 0.5, fade_out: 1.0, ..opts() };
        assert_eq!(video_filter(&o, 20.0), "fade=t=in:st=0:d=0.5,fade=t=out:st=19:d=1");
        assert_eq!(video_filter(&o, 0.0), "fade=t=in:st=0:d=0.5");
        assert_eq!(audio_filter(&o, 20.0), "afade=t=in:st=0:d=0.5,afade=t=out:st=19:d=1");
        // a fade longer than the clip starts at 0
        assert_eq!(video_filter(&o, 0.4), "fade=t=in:st=0:d=0.5,fade=t=out:st=0:d=1");
    }
}
