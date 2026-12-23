//! The editor project file shared by the GUI timeline and the editor MCP service.
//!
//! A project is plain JSON: clips on the timeline, crossfades between them, text overlays and a
//! log of exports. The GUI maps its `EditorClip`/`Transition` timeline to and from this model, and
//! `local-llm-tools editor-mcp` edits the same file from outside. Everything has serde defaults,
//! so a hand-written `{"clips": [...]}` (or an empty `{}`) is a valid project.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{merge, text::TextAnim, xfade};

/// Current project file version.
pub const VERSION: u32 = 1;

fn version() -> u32 {
    VERSION
}

fn five_seconds() -> f32 {
    5.0
}

fn one() -> f32 {
    1.0
}

fn font_size() -> u32 {
    48
}

fn white() -> String {
    "white".into()
}

fn margin() -> i32 {
    40
}

/// A clip on the timeline. An empty `path` is a placeholder block (the GUI allows those).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clip {
    pub path: PathBuf,
    pub name: String,
    pub seconds: f32,
    pub speed: f32,
    pub muted: bool,
}

impl Default for Clip {
    fn default() -> Self {
        Self { path: PathBuf::new(), name: String::new(), seconds: five_seconds(), speed: one(), muted: false }
    }
}

impl Clip {
    /// A clip for `path`: the display name comes from the file name and the length from ffprobe
    /// when it can be read (5 s otherwise).
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let seconds = local_llm_core::proc::duration(&path)
            .map(|d| d as f32)
            .filter(|d| *d > 0.0)
            .unwrap_or_else(five_seconds);
        Self { path, name, seconds, speed: one(), muted: false }
    }
}

fn fade() -> String {
    "fade".into()
}

fn is_fade(kind: &str) -> bool {
    kind == "fade"
}

/// A crossfade after clip `after` (0-based, so it sits between `after` and `after + 1`).
/// `kind` is the transition catalog name (`fade`, `wipe-left`, ...); old files without it
/// load as a plain fade.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transition {
    pub after: usize,
    pub seconds: f32,
    #[serde(default = "fade", skip_serializing_if = "is_fade")]
    pub kind: String,
}

impl Default for Transition {
    fn default() -> Self {
        Self { after: 0, seconds: 0.0, kind: fade() }
    }
}

/// A text overlay on the timeline. `x`/`y` are pixels from the top-left.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub x: i32,
    pub y: i32,
    pub font_size: u32,
    pub color: String,
    /// How the overlay enters the frame (fade, slide-in or typewriter).
    pub anim: TextAnim,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            text: String::new(),
            start: 0.0,
            end: 3.0,
            x: margin(),
            y: margin(),
            font_size: font_size(),
            color: white(),
            anim: TextAnim::Fade,
        }
    }
}

/// One entry of the export log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Export {
    pub out: PathBuf,
    pub preset: String,
}

impl Default for Export {
    fn default() -> Self {
        Self { out: PathBuf::new(), preset: "crossfade".into() }
    }
}

/// Counts and length returned after every edit, so a client sees the new state in one value.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub clips: usize,
    pub transitions: usize,
    pub texts: usize,
    pub exports: usize,
    /// Timeline length in seconds, with the crossfades already subtracted.
    pub seconds: f32,
}

/// The whole editor project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditorProject {
    #[serde(default = "version")]
    pub version: u32,
    pub clips: Vec<Clip>,
    pub transitions: Vec<Transition>,
    pub texts: Vec<Text>,
    pub exports: Vec<Export>,
}

impl Default for EditorProject {
    fn default() -> Self {
        Self { version: VERSION, clips: Vec::new(), transitions: Vec::new(), texts: Vec::new(), exports: Vec::new() }
    }
}

impl EditorProject {
    /// Reads a project file. A missing file is a fresh project, not an error.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("could not read {}: {e}", path.display())),
        };
        let mut project: Self =
            serde_json::from_str(&text).map_err(|e| format!("{} is not a valid editor project: {e}", path.display()))?;
        if project.version > VERSION {
            return Err(format!(
                "{} is version {}, this build understands up to {VERSION}",
                path.display(),
                project.version
            ));
        }
        project.version = VERSION;
        Ok(project)
    }

    /// Writes the project as pretty JSON, replacing the file atomically (temp file + rename).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        write_atomic(path, &text)
    }

    /// Per-gap fade lengths, indexed like the clips: `fades[i]` is the crossfade after clip `i`.
    pub fn fades(&self) -> Vec<f32> {
        let mut fades = vec![0.0; self.clips.len()];
        for t in &self.transitions {
            if let Some(slot) = fades.get_mut(t.after) {
                *slot = t.seconds.max(0.0);
            }
        }
        fades
    }

    /// Timeline length in seconds: clip lengths minus the crossfade overlaps.
    pub fn seconds(&self) -> f32 {
        let durations: Vec<f32> = self.clips.iter().map(|c| c.seconds).collect();
        xfade::spans(&durations, &self.fades()).1
    }

    pub fn summary(&self) -> Summary {
        Summary {
            clips: self.clips.len(),
            transitions: self.transitions.len(),
            texts: self.texts.len(),
            exports: self.exports.len(),
            seconds: self.seconds(),
        }
    }

    /// Appends a clip. The length must be a positive number of seconds.
    pub fn add_clip(&mut self, clip: Clip) -> Result<usize, String> {
        if !clip.seconds.is_finite() || clip.seconds <= 0.0 {
            return Err(format!("clip seconds must be > 0, got {}", clip.seconds));
        }
        self.clips.push(clip);
        Ok(self.clips.len() - 1)
    }

    /// Sets (or replaces) the crossfade after clip `after`. It must sit between two clips and fit
    /// in half of the shorter neighbour, the same limit the GUI handle has.
    pub fn set_transition(&mut self, after: usize, seconds: f32) -> Result<(), String> {
        if after + 1 >= self.clips.len() {
            return Err(format!("no clip pair after index {after} ({} clips)", self.clips.len()));
        }
        if !seconds.is_finite() || seconds <= 0.0 {
            return Err(format!("transition seconds must be > 0, got {seconds}"));
        }
        let max = half_shorter(&self.clips[after].seconds, &self.clips[after + 1].seconds);
        if seconds > max + 1e-4 {
            return Err(format!("transition after {after} is at most {max} s (half the shorter clip), got {seconds}"));
        }
        match self.transitions.iter_mut().find(|t| t.after == after) {
            Some(t) => t.seconds = seconds,
            None => {
                self.transitions.push(Transition { after, seconds, ..Default::default() });
                self.transitions.sort_by_key(|t| t.after);
            }
        }
        Ok(())
    }

    /// Appends a text overlay. It needs text, a non-negative start and an end after it.
    pub fn add_text(&mut self, text: Text) -> Result<usize, String> {
        if text.text.trim().is_empty() {
            return Err("text must not be empty".into());
        }
        if !text.start.is_finite() || text.start < 0.0 {
            return Err(format!("text start must be >= 0, got {}", text.start));
        }
        if !text.end.is_finite() || text.end <= text.start {
            return Err(format!("text end ({}) must be after start ({})", text.end, text.start));
        }
        if text.font_size == 0 {
            return Err("text font_size must be > 0".into());
        }
        if text.color.trim().is_empty() {
            return Err("text color must not be empty".into());
        }
        self.texts.push(text);
        Ok(self.texts.len() - 1)
    }

    /// Records a finished export.
    pub fn record_export(&mut self, export: Export) {
        self.exports.push(export);
    }

    /// Renders the timeline into `out` through the merge pipeline. Only clips with a media path
    /// are used; text overlays are not burned in (the export is the cut). `preset` is `cut`,
    /// `crossfade` or empty (crossfade when the project has transitions).
    pub fn export(&self, out: &Path, preset: &str) -> Result<PathBuf, String> {
        let preset = if preset.is_empty() {
            if self.transitions.is_empty() { "cut" } else { "crossfade" }
        } else {
            preset
        };
        if preset != "cut" && preset != "crossfade" {
            return Err(format!("unknown preset {preset:?}, use cut or crossfade"));
        }
        let inputs: Vec<PathBuf> = self.clips.iter().filter(|c| !c.path.as_os_str().is_empty()).map(|c| c.path.clone()).collect();
        if inputs.len() < 2 {
            return Err(format!("need at least 2 clips with a media path, got {}", inputs.len()));
        }
        for p in &inputs {
            if !p.is_file() {
                return Err(format!("not found: {}", p.display()));
            }
        }
        // The merge pipeline takes one fade length for every join, so per-gap transitions are
        // collapsed to the shortest one (a gap without a transition still fades).
        let crossfade = if preset == "cut" {
            0.0
        } else {
            self.transitions.iter().map(|t| t.seconds.max(0.0)).reduce(f32::min).unwrap_or(0.0)
        };
        let crossfade = if crossfade.is_finite() { crossfade } else { 0.0 };
        let options = merge::Options { inputs, reencode: true, crossfade, out: Some(out.to_path_buf()) };
        merge::run(&options)
    }
}

fn half_shorter(a: &f32, b: &f32) -> f32 {
    a.max(0.5).min(b.max(0.5)) * 0.5
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "project.json".into());
    let tmp = dir.join(format!(".{name}.tmp"));
    std::fs::write(&tmp, text).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
    match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(first) => {
            // Windows cannot rename over an existing file: remove it and retry.
            if path.exists() {
                std::fs::remove_file(path).map_err(|e| format!("could not replace {}: {e}", path.display()))?;
                std::fs::rename(&tmp, path).map_err(|e| format!("could not replace {}: {e}", path.display()))
            } else {
                let _ = std::fs::remove_file(&tmp);
                Err(format!("could not write {}: {first}", path.display()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(seconds: f32) -> Clip {
        Clip { name: "c".into(), seconds, ..Default::default() }
    }

    #[test]
    fn a_missing_or_empty_file_is_a_fresh_project() {
        let td = tempfile::tempdir().unwrap();
        let path = td.path().join("nested/project.json");
        let project = EditorProject::load(&path).unwrap();
        assert_eq!(project, EditorProject::default());
        assert_eq!(project.version, VERSION);

        // Every field has a default, so partial JSON is enough.
        let partial: EditorProject = serde_json::from_str("{\"clips\":[{\"path\":\"a.mp4\"}]}").unwrap();
        assert_eq!(partial.version, VERSION);
        assert_eq!(partial.clips[0].seconds, 5.0);
        assert_eq!(partial.clips[0].speed, 1.0);
        assert!(partial.texts.is_empty());
        let text: Text = serde_json::from_str("{}").unwrap();
        assert_eq!((text.x, text.y, text.font_size, text.color.as_str()), (40, 40, 48, "white"));
    }

    #[test]
    fn save_and_load_round_trip() {
        let td = tempfile::tempdir().unwrap();
        let path = td.path().join("editor/project.json");
        let mut project = EditorProject::default();
        project.add_clip(Clip { path: PathBuf::from("a.mp4"), name: "a".into(), seconds: 2.0, ..Default::default() }).unwrap();
        project.add_clip(clip(4.0)).unwrap();
        project.set_transition(0, 0.5).unwrap();
        project.add_text(Text { text: "hello".into(), start: 0.0, end: 2.0, ..Default::default() }).unwrap();
        project.record_export(Export { out: PathBuf::from("out.mp4"), preset: "cut".into() });
        project.save(&path).unwrap();

        assert_eq!(EditorProject::load(&path).unwrap(), project);
        let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["version"], VERSION);
        assert_eq!(json["clips"][0]["path"], "a.mp4");
        assert_eq!(json["texts"][0]["text"], "hello");
        // Saving again replaces the file in place.
        project.clips.clear();
        project.save(&path).unwrap();
        assert!(EditorProject::load(&path).unwrap().clips.is_empty());
    }

    #[test]
    fn a_newer_version_is_refused() {
        let td = tempfile::tempdir().unwrap();
        let path = td.path().join("project.json");
        std::fs::write(&path, format!("{{\"version\":{}}}", VERSION + 1)).unwrap();
        assert!(EditorProject::load(&path).unwrap_err().contains("understands up to"));
        std::fs::write(&path, "{nope").unwrap();
        assert!(EditorProject::load(&path).unwrap_err().contains("not a valid editor project"));
    }

    #[test]
    fn transitions_need_a_pair_and_fit_between_the_clips() {
        let mut project = EditorProject::default();
        assert!(project.set_transition(0, 0.5).is_err(), "no clips yet");
        project.add_clip(clip(2.0)).unwrap();
        assert!(project.set_transition(0, 0.5).is_err(), "only one clip");
        project.add_clip(clip(4.0)).unwrap();
        assert!(project.set_transition(0, 0.0).is_err());
        assert!(project.set_transition(0, 99.0).unwrap_err().contains("at most 1"));
        project.set_transition(0, 1.0).unwrap();
        // The same boundary is replaced, never duplicated.
        project.set_transition(0, 0.25).unwrap();
        assert_eq!(project.transitions, [Transition { after: 0, seconds: 0.25, ..Default::default() }]);
        // A second boundary stays sorted.
        project.add_clip(clip(2.0)).unwrap();
        project.set_transition(1, 0.5).unwrap();
        assert_eq!(project.transitions.iter().map(|t| t.after).collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn clips_and_texts_are_validated() {
        let mut project = EditorProject::default();
        assert!(project.add_clip(clip(0.0)).is_err());
        assert!(project.add_clip(clip(f32::NAN)).is_err());
        assert!(project.add_clip(clip(1.0)).is_ok());

        assert!(project.add_text(Text { text: "  ".into(), ..Default::default() }).is_err());
        assert!(project.add_text(Text { text: "x".into(), start: -1.0, ..Default::default() }).is_err());
        assert!(project.add_text(Text { text: "x".into(), start: 2.0, end: 2.0, ..Default::default() }).is_err());
        assert!(project.add_text(Text { text: "x".into(), font_size: 0, ..Default::default() }).is_err());
        assert!(project.add_text(Text { text: "x".into(), color: "".into(), ..Default::default() }).is_err());
        assert_eq!(project.add_text(Text { text: "x".into(), ..Default::default() }).unwrap(), 0);
    }

    #[test]
    fn the_summary_measures_the_shortened_timeline() {
        let mut project = EditorProject::default();
        project.add_clip(clip(2.0)).unwrap();
        project.add_clip(clip(4.0)).unwrap();
        let s = project.summary();
        assert_eq!((s.clips, s.transitions, s.texts, s.exports), (2, 0, 0, 0));
        assert_eq!(s.seconds, 6.0);
        project.set_transition(0, 1.0).unwrap();
        assert_eq!(project.summary().seconds, 5.0);
        project.add_text(Text { text: "x".into(), ..Default::default() }).unwrap();
        project.record_export(Export::default());
        let s = project.summary();
        assert_eq!((s.transitions, s.texts, s.exports), (1, 1, 1));
    }

    #[test]
    fn export_validates_before_touching_ffmpeg() {
        let td = tempfile::tempdir().unwrap();
        let out = td.path().join("out.mp4");
        let mut project = EditorProject::default();
        assert!(project.export(&out, "").unwrap_err().contains("at least 2"));
        project.add_clip(Clip { path: td.path().join("a.mp4"), ..Default::default() }).unwrap();
        project.add_clip(Clip { path: td.path().join("b.mp4"), ..Default::default() }).unwrap();
        // Unknown preset first, then missing files.
        assert!(project.export(&out, "nope").unwrap_err().contains("unknown preset"));
        assert!(project.export(&out, "").unwrap_err().contains("not found"));
        std::fs::write(td.path().join("a.mp4"), "x").unwrap();
        assert!(project.export(&out, "").unwrap_err().contains("not found"));
    }

    #[test]
    fn a_clip_takes_its_name_from_the_file() {
        let td = tempfile::tempdir().unwrap();
        let path = td.path().join("holiday.mp4");
        std::fs::write(&path, "x").unwrap();
        let c = Clip::new(&path);
        assert_eq!(c.name, "holiday.mp4");
        assert_eq!(c.seconds, 5.0, "no readable duration falls back to five seconds");
        assert_eq!(c.speed, 1.0);
    }
}
