//! Where a local-llm checkout and its one models folder live.
//!
//! These helpers are shared by the GUI and the CLI so both resolve `MODELS_DIR`, the old model
//! stores and the repo root the same way.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// `.env` key of the one folder that holds every model (ComfyUI, Ollama, Hugging Face, torch, rembg, Kokoro).
pub const MODELS_KEY: &str = "MODELS_DIR";

/// Subfolders of the models folder for the tools that are not ComfyUI (whose folders sit directly in it).
pub const OLLAMA: &str = "ollama";
pub const HUGGINGFACE: &str = "huggingface";
pub const TORCH: &str = "torch";
pub const U2NET: &str = "u2net";

/// Env vars that point every tool at the models folder (the same as `common/models-env.bat` and
/// `common/storage.py`).
pub fn models_env(dir: &Path) -> Vec<(&'static str, PathBuf)> {
    vec![
        (MODELS_KEY, dir.to_path_buf()),
        ("OLLAMA_MODELS", dir.join(OLLAMA)),
        ("HF_HOME", dir.join(HUGGINGFACE)),
        ("TORCH_HOME", dir.join(TORCH)),
        ("U2NET_HOME", dir.join(U2NET)),
    ]
}

static CURRENT: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Sets the models folder that servers and flows started from now on get.
pub fn set_models(dir: &Path) {
    *CURRENT.lock().unwrap() = Some(dir.to_path_buf());
}

pub fn current_env() -> Vec<(&'static str, PathBuf)> {
    CURRENT.lock().unwrap().as_deref().map(models_env).unwrap_or_default()
}

/// A folder where a tool kept its models before, and where they belong inside the models folder.
#[derive(Clone, Debug, PartialEq)]
pub struct OldStore {
    pub label: &'static str,
    pub from: PathBuf,
    pub to: PathBuf,
}

/// Case-insensitive on Windows: env vars and dialogs do not agree on drive letter case.
fn inside(p: &Path, dir: &Path) -> bool {
    let norm = |p: &Path| p.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect::<Vec<_>>();
    norm(p).starts_with(&norm(dir))
}

/// Folders the models were in before the models folder was changed (same layout) or set by an older GUI version.
#[derive(Clone, Copy, Default)]
pub struct Previous<'a> {
    pub models: Option<&'a Path>,
    pub ollama: Option<&'a Path>,
}

/// The old stores that exist and are not the models folder already. `home` is the user profile,
/// `var` reads the environment (injected for tests).
pub fn old_stores(root: &Path, comfy_models: &Path, dir: &Path, home: &Path, var: impl Fn(&str) -> Option<PathBuf>, prev: Previous) -> Vec<OldStore> {
    let store = |label, from: PathBuf, to: PathBuf| OldStore { label, from, to };
    let mut out = vec![
        store("ComfyUI", comfy_models.to_path_buf(), dir.to_path_buf()),
        store("Kokoro", root.join("workflows").join("comedy").join("models"), dir.join("kokoro")),
        store("Kokoro", root.join("comedy").join("models"), dir.join("kokoro")),
        // written by an older GUI version that resolved the Kokoro folder against the checkout
        store("Kokoro", root.join("kokoro"), dir.join("kokoro")),
    ];
    if let Some(m) = prev.models {
        out.push(store("previous models folder", m.to_path_buf(), dir.to_path_buf()));
    }
    let ollama = [Some(home.join(".ollama").join("models")), var("OLLAMA_MODELS"), prev.ollama.map(Path::to_path_buf)];
    for o in ollama.into_iter().flatten() {
        for sub in ["blobs", "manifests"] {
            out.push(store("Ollama", o.join(sub), dir.join(OLLAMA).join(sub)));
        }
    }
    let cache = home.join(".cache");
    // only the model stores of the shared caches: their tokens and settings stay for other programs
    out.push(store(
        "Hugging Face",
        var("HF_HOME").unwrap_or_else(|| cache.join("huggingface")).join("hub"),
        dir.join(HUGGINGFACE).join("hub"),
    ));
    out.push(store("torch", var("TORCH_HOME").unwrap_or_else(|| cache.join("torch")).join("hub"), dir.join(TORCH).join("hub")));
    out.push(store("rembg", var("U2NET_HOME").unwrap_or_else(|| home.join(".u2net")), dir.join(U2NET)));
    let mut seen: Vec<PathBuf> = Vec::new();
    out.retain(|s| {
        let keep = s.from.is_dir() && !inside(&s.from, dir) && !inside(dir, &s.from) && !seen.iter().any(|p| inside(&s.from, p));
        seen.push(s.from.clone());
        keep
    });
    out
}

/// A checkout has the shared Python helpers plus at least one workflow folder.
pub fn is_repo(p: &Path) -> bool {
    p.join("common").join("llm.py").is_file()
        && p.join("common").join("storage.py").is_file()
        && (p.join("workflows").is_dir() || p.join("stickers").is_dir())
}

/// The configured folder, else the first ancestor of the exe or the working directory that is a checkout.
pub fn find_repo(configured: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = configured.filter(|p| is_repo(p)) {
        return Some(p.to_path_buf());
    }
    let starts = [std::env::current_exe().ok(), std::env::current_dir().ok()];
    starts.into_iter().flatten().find_map(|s| s.ancestors().find(|a| is_repo(a)).map(Path::to_path_buf))
}

/// Walks up from `start` until a checkout is found.
pub fn find_repo_from(start: &Path) -> Option<PathBuf> {
    let start = if start.is_file() { start.parent()? } else { start };
    start.ancestors().find(|a| is_repo(a)).map(Path::to_path_buf)
}

/// Reads one key from `<root>/.env` (quotes trimmed, blank values ignored).
pub fn read_dotenv(root: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.join(".env")).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let Some((k, v)) = line.split_once('=') else { continue };
        if k.trim().eq_ignore_ascii_case(key) {
            let v = v.trim().trim_matches('"').trim_matches('\'').to_string();
            if !v.is_empty() { return Some(v); }
        }
    }
    None
}

/// Makes `p` absolute against `root` and resolves `.`/`..` without requiring the path to exist.
pub fn absolutize(root: &Path, p: PathBuf) -> PathBuf {
    let p = if p.is_absolute() { p } else { root.join(p) };
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => { out.pop(); }
            _ => out.push(c.as_os_str()),
        }
    }
    out
}

/// Path to the Rust workflow/tools binary.
pub fn tools_bin(root: &Path) -> PathBuf {
    let name = if cfg!(windows) { "local-llm-tools.exe" } else { "local-llm-tools" };
    // Workspace layout first (src/target, target), then a crate-local target for older checkouts.
    for base in ["src/target", "target", "src/tools/target", "tools/target"] {
        for profile in ["release", "debug"] {
            let p = root.join(base).join(profile).join(name);
            if p.is_file() { return p; }
        }
    }
    root.join("src").join("target").join("release").join(name)
}

/// Base URL of the local Ollama API; `LOCAL_LLM_OLLAMA_URL` points the GUI at the mock server.
pub const OLLAMA_URL_KEY: &str = "LOCAL_LLM_OLLAMA_URL";
/// Base URL of the local ComfyUI; `LOCAL_LLM_COMFY_URL` points the GUI at the mock server.
pub const COMFY_URL_KEY: &str = "LOCAL_LLM_COMFY_URL";

/// Joins a service base URL and an API path without doubling or dropping the slash.
pub fn join_url(base: &str, path: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'))
}

fn base_url(key: &str, default: &str) -> String {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => v.trim().trim_end_matches('/').to_string(),
        _ => default.to_string(),
    }
}

pub fn ollama_base() -> String {
    base_url(OLLAMA_URL_KEY, "http://127.0.0.1:11434")
}

pub fn comfy_base() -> String {
    base_url(COMFY_URL_KEY, "http://127.0.0.1:8188")
}

pub fn ollama_url(path: &str) -> String {
    join_url(&ollama_base(), path)
}

pub fn comfy_url(path: &str) -> String {
    join_url(&comfy_base(), path)
}

/// Port of a base URL, for the "is it up" socket check; falls back to the scheme default.
pub fn url_port(base: &str) -> u16 {
    let rest = base.split_once("://").map(|(_, r)| r).unwrap_or(base);
    let host_port = rest.split('/').next().unwrap_or(rest);
    match host_port.rsplit_once(':') {
        Some((_, p)) => p.parse().unwrap_or(443),
        None if base.starts_with("https") => 443,
        None => 80,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("llm-core-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn models_env_points_at_subfolders() {
        let env = models_env(Path::new("D:/ai"));
        assert!(env.contains(&("OLLAMA_MODELS", PathBuf::from("D:/ai/ollama"))));
        assert!(env.contains(&("HF_HOME", PathBuf::from("D:/ai/huggingface"))));
        assert!(env.contains(&("TORCH_HOME", PathBuf::from("D:/ai/torch"))));
        assert!(env.contains(&("U2NET_HOME", PathBuf::from("D:/ai/u2net"))));
    }

    #[test]
    fn is_repo_needs_common_and_a_workflow_dir() {
        let root = tmp("repo");
        assert!(!is_repo(&root));
        std::fs::create_dir_all(root.join("common")).unwrap();
        std::fs::write(root.join("common/llm.py"), "").unwrap();
        std::fs::write(root.join("common/storage.py"), "").unwrap();
        assert!(!is_repo(&root));
        std::fs::create_dir_all(root.join("workflows")).unwrap();
        assert!(is_repo(&root));
    }

    #[test]
    fn absolutize_makes_absolute() {
        let root = PathBuf::from("C:/repo");
        let p = absolutize(&root, PathBuf::from("models"));
        assert!(p.is_absolute());
        assert!(p.ends_with("models"));
    }

    #[test]
    fn read_dotenv_missing_is_none() {
        let td = tmp("dotenv");
        assert!(read_dotenv(&td, MODELS_KEY).is_none());
    }

    #[test]
    fn read_dotenv_reads_key() {
        let td = tmp("dotenv2");
        std::fs::write(td.join(".env"), "MODELS_DIR=D:/m\n").unwrap();
        assert_eq!(read_dotenv(&td, MODELS_KEY).unwrap(), "D:/m");
    }

    #[test]
    fn service_urls_join_cleanly() {
        assert_eq!(join_url("http://127.0.0.1:11434/", "/api/tags"), "http://127.0.0.1:11434/api/tags");
        assert_eq!(join_url("http://127.0.0.1:8188", "system_stats"), "http://127.0.0.1:8188/system_stats");
        assert_eq!(url_port("http://127.0.0.1:11434"), 11434);
        assert_eq!(url_port("https://example.test"), 443);
        assert_eq!(url_port("http://box:9000/"), 9000);
    }
}
