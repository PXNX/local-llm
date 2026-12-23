//! Media workflows implemented natively in Rust.
//!
//! Each module exposes a plain `Options` struct and `run(&Options) -> Result<PathBuf, String>`.
//! The CLI (`local-llm-tools`) and the GUI both call these functions, so a workflow behaves the
//! same no matter where it was started from.

pub mod adjust;
pub mod assets;
pub mod audio;
pub mod chapters;
pub mod compare;
pub mod editor;
pub mod extract;
pub mod gallery;
pub mod levels;
pub mod merge;
pub mod overlay;
pub mod qa;
pub mod slideshow;
pub mod social;
pub mod speed;
pub mod text;
pub mod transform;
pub mod trim;
pub mod xfade;

use std::path::{Path, PathBuf};

/// `out` when set, else `<base>/out` relative to the working directory.
pub(crate) fn out_dir(out: Option<PathBuf>, base: &str) -> PathBuf {
    out.unwrap_or_else(|| PathBuf::from(base).join("out"))
}

/// Creates `dir` and returns it.
pub(crate) fn ensure_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))
}

/// `file_stem` with a fallback so weird names never produce an empty file name.
pub(crate) fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "output".into())
}

pub(crate) fn ext(p: &Path) -> String {
    p.extension().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_else(|| "mp4".into())
}

/// Writes a pretty JSON sidecar next to an output, best effort.
pub(crate) fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| format!("could not write {}: {e}", path.display()))
}

/// Whether the file carries an audio stream (false when ffprobe is missing or fails).
pub(crate) fn has_audio(p: &Path) -> bool {
    let Some(probe) = local_llm_core::proc::ffprobe() else { return false };
    let out = std::process::Command::new(probe)
        .args(["-v", "error", "-select_streams", "a", "-show_entries", "stream=index", "-of", "csv=p=0"])
        .arg(p)
        .output();
    out.map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_dir_defaults_to_flow_folder() {
        assert_eq!(out_dir(None, "trim"), PathBuf::from("trim/out"));
        assert_eq!(out_dir(Some(PathBuf::from("D:/x")), "trim"), PathBuf::from("D:/x"));
    }

    #[test]
    fn stem_and_ext_fall_back() {
        assert_eq!(stem(Path::new("a.mp4")), "a");
        assert_eq!(stem(Path::new("")), "output");
        assert_eq!(ext(Path::new("A.MP4")), "mp4");
        assert_eq!(ext(Path::new("noext")), "mp4");
    }
}
