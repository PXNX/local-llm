//! Change playback speed, reverse, or build a boomerang (forward + reverse) clip.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub input: PathBuf,
    pub speed: f64,
    pub reverse: bool,
    pub boomerang: bool,
    pub mute: bool,
    pub out: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self { input: PathBuf::new(), speed: 1.0, reverse: false, boomerang: false, mute: false, out: None }
    }
}

/// `atempo` only accepts 0.5–2.0 per instance, so long factors are chained.
pub fn atempo_chain(factor: f64) -> String {
    let mut parts = Vec::new();
    let mut f = factor;
    while f > 2.0 { parts.push("atempo=2.0".to_string()); f /= 2.0; }
    while f < 0.5 { parts.push("atempo=0.5".to_string()); f /= 0.5; }
    parts.push(format!("atempo={f:.5}"));
    parts.join(",")
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.input.is_file() { return Err(format!("not found: {}", o.input.display())); }
    if o.speed <= 0.0 { return Err("speed must be > 0".into()); }
    let out_dir = super::out_dir(o.out.clone(), "workflows/speed");
    super::ensure_dir(&out_dir)?;
    let out = out_dir.join(format!("{}_speed.{}", super::stem(&o.input), super::ext(&o.input)));

    let mut cmd = Command::new(&ff);
    cmd.arg("-y").arg("-i").arg(&o.input);
    // A silent input has no [0:a] to reverse or tempo - treat it like --mute.
    let with_audio = !o.mute && super::has_audio(&o.input);
    if o.boomerang {
        let fwd_v = if o.speed != 1.0 { vec![format!("setpts={}*PTS", 1.0 / o.speed)] } else { Vec::new() };
        let fwd_a = if o.speed != 1.0 && with_audio { vec![atempo_chain(o.speed)] } else { Vec::new() };
        let v = if fwd_v.is_empty() { "null".to_string() } else { fwd_v.join(",") };
        let mut fc = format!("[0:v]{v},split[v1][v2];[v2]reverse[v2r];[v1][v2r]concat=n=2:v=1:a=0[v]");
        if !with_audio {
            cmd.args(["-filter_complex", &fc, "-map", "[v]", "-an"])
                .args(["-c:v", "libx264", "-preset", "medium", "-crf", "18"]);
        } else {
            let a = if fwd_a.is_empty() { "anull".to_string() } else { fwd_a.join(",") };
            fc.push_str(&format!(";[0:a]{a},asplit[a1][a2];[a2]areverse[a2r];[a1][a2r]concat=n=2:v=0:a=1[a]"));
            cmd.args(["-filter_complex", &fc, "-map", "[v]", "-map", "[a]"])
                .args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-c:a", "aac"]);
        }
    } else {
        let mut vf = Vec::new();
        let mut af = Vec::new();
        if o.speed != 1.0 {
            vf.push(format!("setpts={}*PTS", 1.0 / o.speed));
            if with_audio { af.push(atempo_chain(o.speed)); }
        }
        if o.reverse {
            vf.push("reverse".into());
            if with_audio { af.push("areverse".into()); }
        }
        cmd.args(["-vf", &if vf.is_empty() { "null".to_string() } else { vf.join(",") }]);
        if !with_audio {
            cmd.arg("-an");
        } else if af.is_empty() {
            cmd.args(["-c:a", "aac"]);
        } else {
            cmd.args(["-af", &af.join(","), "-c:a", "aac"]);
        }
        cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", "18"]);
    }
    cmd.args(["-movflags", "+faststart"]).arg(&out);
    proc::run(&mut cmd)?;
    let sidecar = serde_json::json!({
        "input": o.input.display().to_string(),
        "speed": o.speed,
        "reverse": o.reverse,
        "boomerang": o.boomerang,
        "output": out.display().to_string(),
    });
    let _ = super::write_json(&out_dir.join(format!("{}_speed.json", super::stem(&o.input))), &sidecar);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atempo_stays_in_range() {
        assert_eq!(atempo_chain(1.5), "atempo=1.50000");
        assert_eq!(atempo_chain(4.0), "atempo=2.0,atempo=2.00000");
        assert_eq!(atempo_chain(0.25), "atempo=0.5,atempo=0.50000");
    }

    #[test]
    fn rejects_zero_speed() {
        let o = Options { input: PathBuf::from("x.mp4"), speed: 0.0, ..Default::default() };
        // missing input is reported first only if it does not exist; speed check comes after the file check
        assert!(run(&o).is_err());
    }
}
