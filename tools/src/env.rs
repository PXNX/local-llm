use std::path::{Path, PathBuf};

pub struct Env {
    pub root: PathBuf,
    pub models_dir: PathBuf,
    pub python: PathBuf,
}

pub fn resolve(start: &Path) -> Result<Env, String> {
    let root = find_root(start).ok_or("could not find repo root (looking for gui/Cargo.toml)")?;
    let models_dir = resolve_models_dir(&root);
    let python = root.join("ComfyUI_windows_portable").join("python_embeded").join("python.exe");
    Ok(Env { root, models_dir, python })
}

fn find_root(start: &Path) -> Option<PathBuf> {
    let mut p = if start.is_file() { start.parent()?.to_path_buf() } else { start.to_path_buf() };
    loop {
        if p.join("gui").join("Cargo.toml").exists() && p.join("common").exists() { return Some(p); }
        if !p.pop() { break; }
    }
    None
}

fn resolve_models_dir(root: &Path) -> PathBuf {
    if let Ok(v) = std::env::var("MODELS_DIR") {
        let t = v.trim();
        if !t.is_empty() { return absolutize(root, PathBuf::from(t)); }
    }
    if let Some(v) = read_dotenv(root, "MODELS_DIR") {
        return absolutize(root, PathBuf::from(v));
    }
    root.join("models")
}

fn read_dotenv(root: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.join(".env")).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let (k,v) = line.split_once('=')?;
        if k.trim().eq_ignore_ascii_case(key) {
            let v=v.trim().trim_matches('"').trim_matches('\'').to_string();
            if !v.is_empty() { return Some(v); }
        }
    }
    None
}

fn absolutize(root: &Path, p: PathBuf) -> PathBuf {
    let p = if p.is_absolute() { p } else { root.join(p) };
    // normalize .. without requiring existence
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

pub fn apply_models_env(cmd: &mut std::process::Command, env: &Env) {
    let m = &env.models_dir;
    let _ = std::fs::create_dir_all(m);
    cmd.env("MODELS_DIR", m);
    cmd.env("OLLAMA_MODELS", m.join("ollama"));
    cmd.env("HF_HOME", m.join("huggingface"));
    cmd.env("TORCH_HOME", m.join("torch"));
    cmd.env("U2NET_HOME", m.join("u2net"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absolutize_makes_absolute() {
        let root = PathBuf::from("C:/repo");
        let p = absolutize(&root, PathBuf::from("models"));
        assert!(p.is_absolute());
        assert!(p.ends_with("models"));
    }
    #[test]
    fn read_dotenv_missing_is_none() {
        let td = tempfile::tempdir().unwrap();
        assert!(read_dotenv(td.path(), "MODELS_DIR").is_none());
    }
    #[test]
    fn read_dotenv_reads_key() {
        let td = tempfile::tempdir().unwrap();
        std::fs::write(td.path().join(".env"), "MODELS_DIR=D:/m\n").unwrap();
        assert_eq!(read_dotenv(td.path(), "MODELS_DIR").unwrap(), "D:/m");
    }
}
