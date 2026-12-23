//! Mix voiceover + music bed + SFX with ducking, fades and loudness normalization.

use std::path::PathBuf;
use std::process::Command;

use local_llm_core::proc;

#[derive(Debug, Clone)]
pub struct Options {
    pub voice: PathBuf,
    pub music: Option<PathBuf>,
    pub sfx: Vec<PathBuf>,
    pub out: Option<PathBuf>,
    /// `mp3`, `wav` or `m4a`.
    pub format: String,
    /// Music volume before ducking (0-2).
    pub music_volume: f32,
    /// Sidechain compression ratio for the ducking.
    pub duck: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub loudnorm: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            voice: PathBuf::new(),
            music: None,
            sfx: Vec::new(),
            out: None,
            format: "mp3".into(),
            music_volume: 0.20,
            duck: 8.0,
            fade_in: 0.5,
            fade_out: 1.0,
            loudnorm: false,
        }
    }
}

/// The `-filter_complex` graph: voice at full level, music ducked under it, SFX on top, then the
/// fades and (optionally) EBU R128 loudness normalization.
pub fn filter_graph(o: &Options, voice_seconds: f64) -> String {
    let mut parts = vec!["[0:a]asetpts=N/SR/TB,volume=1.0[voice]".to_string()];
    let mut mix = vec!["[voice]".to_string()];
    let mut next = 1;
    if o.music.is_some() {
        let vol = o.music_volume.clamp(0.0, 2.0);
        let ratio = o.duck.max(1.5);
        parts.push(format!("[{next}:a]asetpts=N/SR/TB,volume={vol}[musicpre]"));
        parts.push(format!(
            "[musicpre][voice]sidechaincompress=threshold=0.03:ratio={ratio}:attack=20:release=250:makeup=1[musicduck]"
        ));
        mix.push("[musicduck]".into());
        next += 1;
    }
    for i in 0..o.sfx.len() {
        parts.push(format!("[{next}:a]asetpts=N/SR/TB[sfx{i}]"));
        mix.push(format!("[sfx{i}]"));
        next += 1;
    }
    parts.push(format!("{}amix=inputs={}:duration=first:dropout_transition=2[mix]", mix.concat(), mix.len()));
    let mut af = "[mix]".to_string();
    let mut fades: Vec<String> = Vec::new();
    if o.fade_in > 0.0 {
        fades.push(format!("afade=t=in:st=0:d={}", o.fade_in));
    }
    if o.fade_out > 0.0 && voice_seconds > o.fade_out as f64 {
        fades.push(format!("afade=t=out:st={}:d={}", (voice_seconds - o.fade_out as f64).max(0.0), o.fade_out));
    }
    if !fades.is_empty() {
        parts.push(format!("{af}{}[faded]", fades.join(",")));
        af = "[faded]".to_string();
    }
    if o.loudnorm {
        parts.push(format!("{af}loudnorm=I=-16:TP=-1.5:LRA=11[out]"));
    } else {
        parts.push(format!("{af}anull[out]"));
    }
    parts.join(";")
}

/// A folder target (existing dir, trailing slash, or no extension) gets `mix.<format>` appended.
fn resolve_out(out: Option<PathBuf>, format: &str) -> PathBuf {
    let Some(out) = out else { return PathBuf::from("workflows/audio/out").join(format!("mix.{format}")) };
    let is_dir = out.is_dir()
        || out.to_string_lossy().ends_with(['/', '\\'])
        || out.extension().is_none();
    if is_dir { out.join(format!("mix.{format}")) } else { out }
}

pub fn run(o: &Options) -> Result<PathBuf, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !o.voice.is_file() {
        return Err(format!("voice not found: {}", o.voice.display()));
    }
    for p in o.music.iter().chain(o.sfx.iter()) {
        if !p.is_file() {
            return Err(format!("not found: {}", p.display()));
        }
    }
    let out = resolve_out(o.out.clone(), &o.format);
    if let Some(parent) = out.parent() {
        super::ensure_dir(parent)?;
    }
    let voice_seconds = proc::duration(&o.voice).unwrap_or(0.0);

    let mut cmd = Command::new(&ff);
    cmd.arg("-y").arg("-i").arg(&o.voice);
    if let Some(music) = &o.music {
        // The bed is looped and cut to the voice by `amix duration=first`.
        cmd.args(["-stream_loop", "-1"]).arg("-i").arg(music);
    }
    for sfx in &o.sfx {
        cmd.arg("-i").arg(sfx);
    }
    cmd.arg("-filter_complex").arg(filter_graph(o, voice_seconds));
    cmd.args(["-map", "[out]"]);
    match o.format.as_str() {
        "wav" => { cmd.args(["-c:a", "pcm_s16le"]); }
        "m4a" => { cmd.args(["-c:a", "aac", "-b:a", "192k"]); }
        _ => { cmd.args(["-c:a", "libmp3lame", "-b:a", "192k"]); }
    }
    cmd.arg(&out);
    proc::run(&mut cmd)?;
    let meta = serde_json::json!({
        "voice": o.voice,
        "music": o.music,
        "sfx": o.sfx,
        "out": out,
        "format": o.format,
    });
    let _ = super::write_json(&out.with_extension("json"), &meta);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options {
        Options { voice: PathBuf::from("v.wav"), ..Default::default() }
    }

    #[test]
    fn voice_only_graph_has_no_sidechain() {
        let g = filter_graph(&opts(), 10.0);
        assert!(g.contains("[0:a]asetpts=N/SR/TB,volume=1.0[voice]"));
        assert!(!g.contains("sidechaincompress"));
        assert!(g.contains("amix=inputs=1:duration=first"));
        assert!(g.ends_with("[out]"));
    }

    #[test]
    fn music_is_ducked_and_sfx_mixed() {
        let o = Options {
            music: Some(PathBuf::from("m.mp3")),
            sfx: vec![PathBuf::from("a.wav"), PathBuf::from("b.wav")],
            music_volume: 0.3,
            duck: 6.0,
            ..opts()
        };
        let g = filter_graph(&o, 10.0);
        assert!(g.contains("volume=0.3[musicpre]"));
        assert!(g.contains("ratio=6:attack=20:release=250"));
        assert!(g.contains("[2:a]asetpts=N/SR/TB[sfx0]"));
        assert!(g.contains("[3:a]asetpts=N/SR/TB[sfx1]"));
        assert!(g.contains("amix=inputs=4"));
    }

    #[test]
    fn fades_and_loudnorm_come_last() {
        let o = Options { fade_in: 0.5, fade_out: 1.0, loudnorm: true, ..opts() };
        let g = filter_graph(&o, 20.0);
        assert!(g.contains("afade=t=in:st=0:d=0.5,afade=t=out:st=19:d=1"));
        assert!(g.contains("loudnorm=I=-16:TP=-1.5:LRA=11[out]"));
        // fade out never starts before zero on very short clips
        let g = filter_graph(&o, 0.4);
        assert!(!g.contains("afade=t=out"));
    }

    #[test]
    fn out_folder_gets_the_default_name() {
        let dir = std::env::temp_dir().join(format!("llm-audio-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(resolve_out(Some(dir.clone()), "wav"), dir.join("mix.wav"));
        assert_eq!(resolve_out(Some(PathBuf::from("x/y")), "mp3"), PathBuf::from("x/y").join("mix.mp3"));
        assert_eq!(resolve_out(Some(PathBuf::from("take.m4a")), "m4a"), PathBuf::from("take.m4a"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
