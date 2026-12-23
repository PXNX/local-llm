//! A resolved checkout: repo root, models folder, embedded Python.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths;

#[derive(Clone, Debug)]
pub struct Repo {
    pub root: PathBuf,
}

impl Repo {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The configured checkout, else the checkout that contains the exe or the working directory.
    pub fn discover(configured: Option<&Path>) -> Option<Self> {
        paths::find_repo(configured).map(Self::new)
    }

    /// Walks up from `start` (file or folder) to the nearest checkout.
    pub fn discover_from(start: &Path) -> Option<Self> {
        paths::find_repo_from(start).map(Self::new)
    }

    pub fn python(&self) -> PathBuf {
        self.root.join("ComfyUI_windows_portable").join("python_embeded").join("python.exe")
    }

    pub fn comfy_portable(&self) -> PathBuf {
        self.root.join("ComfyUI_windows_portable")
    }

    pub fn comfy(&self) -> PathBuf {
        self.comfy_portable().join("ComfyUI")
    }

    pub fn default_models(&self) -> PathBuf {
        self.root.join("models")
    }

    /// ComfyUI's own models folder: where downloads went before the one models folder.
    pub fn comfy_models(&self) -> PathBuf {
        self.comfy().join("models")
    }

    /// The models folder from `MODELS_DIR` (relative = inside the checkout), else `<repo>/models`.
    pub fn models(&self, value: &str) -> PathBuf {
        match value.trim() {
            "" => self.default_models(),
            v => self.root.join(v),
        }
    }

    /// `MODELS_DIR` from the environment, then `.env`, then `<repo>/models`.
    pub fn models_dir(&self) -> PathBuf {
        if let Ok(v) = std::env::var(paths::MODELS_KEY)
            && !v.trim().is_empty()
        {
            return paths::absolutize(&self.root, PathBuf::from(v.trim()));
        }
        if let Some(v) = paths::read_dotenv(&self.root, paths::MODELS_KEY) {
            return paths::absolutize(&self.root, PathBuf::from(v));
        }
        self.default_models()
    }

    pub fn env_file(&self) -> PathBuf {
        self.root.join(".env")
    }

    pub fn script(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    pub fn workflows(&self) -> PathBuf {
        self.root.join("workflows")
    }

    /// Points a child process at the models folder (creating it first).
    pub fn apply_env(&self, cmd: &mut Command) {
        let dir = self.models_dir();
        let _ = std::fs::create_dir_all(&dir);
        for (k, v) in paths::models_env(&dir) {
            cmd.env(k, v);
        }
    }

    /// The ComfyUI launch command: embedded Python, the models folder and the old-models extra
    /// paths config, run from `ComfyUI_windows_portable` with the models env applied.
    pub fn comfy_command(&self) -> Command {
        let portable = self.comfy_portable();
        let mut cmd = Command::new(self.python());
        cmd.arg("-s").arg(self.comfy().join("main.py"))
            .arg("--windows-standalone-build")
            .arg("--lowvram")
            .arg("--models-directory").arg(self.models_dir())
            .arg("--extra-model-paths-config").arg(self.root.join("config").join("comfyui-old-models.yaml"))
            .current_dir(&portable);
        self.apply_env(&mut cmd);
        cmd
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_relative_and_absolute() {
        let r = Repo::new("C:/repo");
        assert_eq!(r.models(""), PathBuf::from("C:/repo/models"));
        assert_eq!(r.models(" big "), PathBuf::from("C:/repo/big"));
        assert_eq!(r.models("D:/ai"), PathBuf::from("D:/ai"));
    }

    #[test]
    fn known_folders_hang_off_the_root() {
        let r = Repo::new("C:/repo");
        assert!(r.python().ends_with("python_embeded/python.exe"));
        assert!(r.comfy_models().ends_with("ComfyUI/models"));
        assert!(r.workflows().ends_with("workflows"));
    }
}
