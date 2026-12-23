use std::path::{Path, PathBuf};

// The shared model-folder rules live in `local-llm-core`; the GUI re-exports them so the rest of
// the app keeps using `crate::paths::...`.
#[allow(unused_imports)]
pub use local_llm_core::paths::{
    comfy_base, comfy_url, current_env, join_url, models_env, ollama_base, ollama_url, set_models, url_port, OldStore, Previous,
    COMFY_URL_KEY, HUGGINGFACE, MODELS_KEY, OLLAMA, OLLAMA_URL_KEY, TORCH, U2NET,
};

/// Locations inside a local-llm checkout.
#[derive(Clone)]
pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    pub fn python(&self) -> PathBuf {
        self.root.join("ComfyUI_windows_portable").join("python_embeded").join("python.exe")
    }

    pub fn comfy(&self) -> PathBuf {
        self.root.join("ComfyUI_windows_portable").join("ComfyUI")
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

    pub fn env_file(&self) -> PathBuf {
        self.root.join(".env")
    }

    pub fn script(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }
}

/// The old stores that exist and are not the models folder already.
pub fn old_stores(paths: &Paths, dir: &Path, home: &Path, var: impl Fn(&str) -> Option<PathBuf>, prev: Previous) -> Vec<OldStore> {
    local_llm_core::paths::old_stores(&paths.root, &paths.comfy_models(), dir, home, var, prev)
}

pub fn is_repo(p: &Path) -> bool {
    local_llm_core::paths::is_repo(p)
}

/// The configured folder, else the first ancestor of the exe or the working directory that is a checkout.
pub fn find_repo(configured: Option<&Path>) -> Option<PathBuf> {
    local_llm_core::paths::find_repo(configured)
}

/// Path to the Rust workflow/tools binary: the one built in the checkout, else the copy embedded
/// in this exe (extracted once into the app data folder).
pub fn tools_bin(root: &Path) -> PathBuf {
    let found = local_llm_core::paths::tools_bin(root);
    if found.is_file() {
        return found;
    }
    crate::tools_embed::extracted().unwrap_or(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("llm-gui-paths-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn models_folder_and_env() {
        let p = Paths { root: PathBuf::from("C:/repo") };
        assert_eq!(p.models(""), PathBuf::from("C:/repo/models"));
        assert_eq!(p.models(" big "), PathBuf::from("C:/repo/big"));
        assert_eq!(p.models("D:/ai"), PathBuf::from("D:/ai"));
        let env = models_env(Path::new("D:/ai"));
        assert!(env.contains(&("OLLAMA_MODELS", PathBuf::from("D:/ai/ollama"))));
        assert!(env.contains(&("HF_HOME", PathBuf::from("D:/ai/huggingface"))));
        assert!(env.contains(&("TORCH_HOME", PathBuf::from("D:/ai/torch"))));
        assert!(env.contains(&("U2NET_HOME", PathBuf::from("D:/ai/u2net"))));
    }

    #[test]
    fn finds_old_stores() {
        let root = tmp("repo");
        let home = tmp("home");
        let paths = Paths { root: root.clone() };
        let dir = root.join("models");
        for d in [
            paths.comfy_models(),
            root.join("workflows/comedy/models"),
            root.join("comedy/models"),
            root.join("kokoro"),
            home.join(".ollama/models/blobs"),
            home.join(".cache/huggingface/hub"),
            home.join(".u2net"),
            dir.join("ollama/manifests"),
        ] {
            std::fs::create_dir_all(d).unwrap();
        }
        // OLLAMA_MODELS already pointing into the models folder is no old store
        let var = |k: &str| (k == "OLLAMA_MODELS").then(|| dir.join("ollama"));
        let found = old_stores(&paths, &dir, &home, var, Previous::default());
        let pairs: Vec<(&str, PathBuf, PathBuf)> = found.iter().map(|s| (s.label, s.from.clone(), s.to.clone())).collect();
        assert_eq!(
            pairs,
            vec![
                ("ComfyUI", paths.comfy_models(), dir.clone()),
                ("Kokoro", root.join("workflows/comedy/models"), dir.join("kokoro")),
                ("Kokoro", root.join("comedy/models"), dir.join("kokoro")),
                ("Kokoro", root.join("kokoro"), dir.join("kokoro")),
                ("Ollama", home.join(".ollama/models/blobs"), dir.join("ollama/blobs")),
                ("Hugging Face", home.join(".cache/huggingface/hub"), dir.join("huggingface/hub")),
                ("rembg", home.join(".u2net"), dir.join("u2net")),
            ]
        );
        // the models folder set to ComfyUI's own folder: that one is not moved
        let found = old_stores(&paths, &paths.comfy_models(), &home, |_| None, Previous::default());
        assert!(found.iter().all(|s| s.label != "ComfyUI"));
        // a changed models folder: the old one moves as a whole, unless the new one is inside it
        let new = home.join("big");
        let prev = Previous { models: Some(&dir), ollama: None };
        assert!(old_stores(&paths, &new, &home, |_| None, prev).iter().any(|s| s.from == dir && s.to == new));
        assert!(old_stores(&paths, &dir.join("sub"), &home, |_| None, prev).iter().all(|s| s.from != dir));
    }
}
