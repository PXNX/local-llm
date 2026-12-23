use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::flows::{FlowId, Forms};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Page {
    /// browse workflows by category
    Studio,
    /// full video editing suite
    EditorSuite,
    Flow(FlowId),
    /// running, waiting and recently finished runs
    Queue,
    /// local coding models: speed/quality toggle, setup, open the editors
    Coding,
    Models,
    Settings,
    /// preferences / setup
    Preferences,
    /// architecture notes and a guide for every tool
    Docs,
    /// the interactive tutorials hub and their overlay
    Tour,
    /// overview: quick start + status; also where an unknown saved page lands
    #[serde(other)]
    Home,
}

/// The **general** settings file, kept outside the repo (%APPDATA%\local-llm-gui) so nothing
/// private is ever committed. Workspace-specific settings live inside each workspace instead
/// (`WorkspaceSettings`).
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub repo: Option<PathBuf>,
    /// Older versions' custom ComfyUI folder: moved to MODELS_DIR in .env on start, then None.
    pub models_dir: Option<PathBuf>,
    /// Older versions' custom Ollama folder: becomes `ollama_prev` on start, then None.
    pub ollama_dir: Option<PathBuf>,
    /// An old Ollama folder whose models are offered to be moved into the models folder.
    pub ollama_prev: Option<PathBuf>,
    /// The models folder before it was changed, until its files are moved.
    pub models_prev: Option<PathBuf>,
    pub page: Page,
    pub forms: Forms,
    /// Average seconds spent in each `[tag]` step of a flow's last few runs, used to estimate ETA
    /// even before the script reports its own progress fraction.
    pub step_times: HashMap<FlowId, HashMap<String, f32>>,
    /// A sound when a queued run ends and another when the queue is through.
    pub sounds: bool,
    /// Dark palette (default) or light. Changed in Settings > Appearance.
    pub dark: bool,
    /// Named form settings per flow, saved and loaded on the flow's page.
    pub presets: HashMap<FlowId, BTreeMap<String, serde_json::Value>>,
    /// Recent prompts per flow (prompt history), newest first.
    #[serde(default)]
    pub prompt_history: HashMap<FlowId, Vec<String>>,
    /// Finished run history (persistent), newest first.
    #[serde(default)]
    pub run_history: Vec<RunHistoryEntry>,
    /// Per-repo system prompt presets for coding.
    #[serde(default)]
    pub project_system_prompts: HashMap<String, String>,
    /// Local model benchmark results.
    #[serde(default)]
    pub benchmarks: Vec<BenchmarkResult>,
    /// Speed factor from benchmark (1.0 = baseline), used to scale ETA.
    #[serde(default = "default_speed_factor")]
    pub bench_speed_factor: f32,
    /// Recently opened workspaces (paths).
    #[serde(default)]
    pub recent_workspaces: Vec<String>,
    /// The known workspaces. Each one keeps its own settings file inside its folder.
    #[serde(default)]
    pub workspaces: Vec<Workspace>,
    /// Active workspace name.
    #[serde(default)]
    pub active_workspace: String,
    /// App-wide preferences; a workspace can override them in its own file.
    #[serde(default)]
    pub preferences: Preferences,
    /// Last section of the Models page (`overview`, `models`, `storage`, `processes`).
    #[serde(default)]
    pub models_tab: String,
    /// The editor timeline, kept between runs.
    #[serde(default)]
    pub editor_timeline: Vec<crate::app::EditorClip>,
    /// The guided tour was finished or skipped (kept for old configs; synced with
    /// `tutorials_done` when the basics tutorial ends).
    #[serde(default)]
    pub tour_done: bool,
    /// Tutorials already finished or skipped, by id.
    #[serde(default)]
    pub tutorials_done: Vec<String>,
    /// Crossfades between timeline clips.
    #[serde(default)]
    pub editor_transitions: Vec<crate::app::Transition>,
    /// Text overlays on the editor's text lane.
    #[serde(default)]
    pub editor_texts: Vec<crate::app::TextClip>,
}

fn default_speed_factor() -> f32 { 1.0 }

/// A workspace in the general settings: only the registry entry. The settings live in the folder.
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Workspace {
    pub name: String,
    pub path: String,
}

impl Workspace {
    pub fn dir(&self) -> PathBuf {
        PathBuf::from(&self.path)
    }
}

/// Settings stored **inside a workspace** at `.local-llm/workspace.json`.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct WorkspaceSettings {
    /// Shown in the UI; defaults to the folder name.
    pub name: String,
    /// Absolute folder of the workspace (kept in sync on load).
    pub path: String,
    /// Media the editor imports from.
    pub assets_dir: String,
    /// Where renders and exports go.
    pub exports_dir: String,
    /// Free-form notes for the project.
    pub notes: String,
    /// `approval`, `auto` or `assisted`.
    pub edit_mode: String,
    /// Per-workspace overrides of the general preferences.
    pub preferences: Preferences,
}

impl Default for WorkspaceSettings {
    fn default() -> Self {
        Self {
            name: String::new(),
            path: String::new(),
            assets_dir: String::new(),
            exports_dir: String::new(),
            notes: String::new(),
            edit_mode: "approval".into(),
            preferences: Preferences::default(),
        }
    }
}

impl WorkspaceSettings {
    /// Relative location inside a workspace folder.
    pub const FILE: &'static str = ".local-llm/workspace.json";

    pub fn file(dir: &Path) -> PathBuf {
        dir.join(Self::FILE)
    }

    /// Sensible defaults for a folder: a checkout imports from `workflows/`, a fresh workspace
    /// from `assets/`.
    pub fn defaults(dir: &Path) -> Self {
        let name = dir.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string();
        let assets = if dir.join("workflows").is_dir() { dir.join("workflows") } else { dir.join("assets") };
        let exports = if dir.join("exports").is_dir() { dir.join("exports") } else { dir.join("editor").join("out") };
        Self {
            name,
            path: dir.display().to_string(),
            assets_dir: assets.display().to_string(),
            exports_dir: exports.display().to_string(),
            ..Default::default()
        }
    }

    /// The editing mode if it is one the editor knows (`approval`, `auto`, `assisted`).
    pub fn editor_mode(&self) -> Option<&str> {
        matches!(self.edit_mode.as_str(), "approval" | "auto" | "assisted").then_some(self.edit_mode.as_str())
    }

    /// Loads the workspace file, filling gaps from the folder's defaults.
    pub fn load(dir: &Path) -> Self {
        let mut s = Self::defaults(dir);
        if let Ok(text) = std::fs::read_to_string(Self::file(dir))
            && let Ok(stored) = serde_json::from_str::<WorkspaceSettings>(&text)
        {
            // A renamed folder keeps its settings but adopts the new name.
            let folder_name = s.name.clone();
            s = stored;
            if s.name.trim().is_empty() { s.name = folder_name; }
        }
        s.path = dir.display().to_string();
        if s.assets_dir.trim().is_empty() { s.assets_dir = Self::defaults(dir).assets_dir; }
        if s.exports_dir.trim().is_empty() { s.exports_dir = Self::defaults(dir).exports_dir; }
        s
    }

    /// Atomic write: temp file next to the target, then rename.
    pub fn save(&self, dir: &Path) -> std::io::Result<PathBuf> {
        let file = Self::file(dir);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self).unwrap_or_default();
        let tmp = file.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &file)?;
        Ok(file)
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Preferences {
    pub default_export_dir: String,
    pub default_import_dir: String,
    pub autosave_projects: bool,
    pub show_advanced_flows: bool,
    pub hw_accel: bool,
    pub preview_proxy: bool,
    pub auto_open_output: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            default_export_dir: String::new(),
            default_import_dir: String::new(),
            autosave_projects: true,
            show_advanced_flows: false,
            hw_accel: true,
            preview_proxy: false,
            auto_open_output: false,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct RunHistoryEntry {
    pub flow: FlowId,
    pub title: String,
    pub state: String,
    pub seconds: f32,
    pub out_dir: String,
    pub ts: u64,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct BenchmarkResult {
    pub model: String,
    pub backend: String,
    pub tokens_per_s: f32,
    pub first_token_ms: f32,
    pub vram_peak_mb: f32,
    pub quality_score: f32,
    pub ts: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            repo: None,
            models_dir: None,
            ollama_dir: None,
            ollama_prev: None,
            models_prev: None,
            page: Page::Home,
            forms: Forms::default(),
            step_times: HashMap::new(),
            sounds: true,
            dark: true,
            presets: HashMap::new(),
            prompt_history: HashMap::new(),
            run_history: Vec::new(),
            project_system_prompts: HashMap::new(),
            benchmarks: Vec::new(),
            bench_speed_factor: 1.0,
            recent_workspaces: Vec::new(),
            workspaces: Vec::new(),
            active_workspace: String::new(),
            preferences: Preferences::default(),
            models_tab: String::new(),
            editor_timeline: Vec::new(),
            tour_done: false,
            tutorials_done: Vec::new(),
            editor_transitions: Vec::new(),
            editor_texts: Vec::new(),
        }
    }
}

/// Path of the general settings file.
pub fn file() -> Option<PathBuf> {
    // `LOCAL_LLM_GUI_CONFIG` points the GUI at another config file: visual tests and MOCK_MODE runs
    // start from a blank state without touching the real one.
    if let Some(p) = std::env::var_os("LOCAL_LLM_GUI_CONFIG") {
        return Some(PathBuf::from(p));
    }
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("local-llm-gui").join("config.json"))
}

impl Config {
    pub fn load() -> Self {
        file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Atomic write (temp file + rename), so a crash never leaves a half-written config.
    pub fn save_json(json: &str) {
        let Some(f) = file() else { return };
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(tmp, f);
        }
    }

    /// Registers a folder as a workspace (idempotent) and makes it active.
    pub fn register_workspace(&mut self, dir: &Path) -> WorkspaceSettings {
        let path = dir.display().to_string();
        let name = dir.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string();
        let mut settings = WorkspaceSettings::load(dir);
        if settings.name.trim().is_empty() { settings.name = name.clone(); }
        let _ = settings.save(dir);
        match self.workspaces.iter_mut().find(|w| w.path == path) {
            Some(w) => { w.name = settings.name.clone(); }
            None => self.workspaces.push(Workspace { name: settings.name.clone(), path: path.clone() }),
        }
        self.active_workspace = settings.name.clone();
        self.recent_workspaces.retain(|p| p != &path);
        self.recent_workspaces.insert(0, path);
        self.recent_workspaces.truncate(12);
        settings
    }

    /// The active workspace registry entry, if it is still known.
    pub fn active_workspace(&self) -> Option<&Workspace> {
        let name = self.active_workspace.trim();
        if name.is_empty() { return None; }
        self.workspaces.iter().find(|w| w.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("llm-gui-config-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn workspace_settings_default_and_roundtrip() {
        let dir = tmp("ws");
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        std::fs::create_dir_all(dir.join("exports")).unwrap();
        let mut s = WorkspaceSettings::load(&dir);
        assert_eq!(s.name, dir.file_name().unwrap().to_string_lossy());
        assert!(s.assets_dir.ends_with("assets"));
        assert!(s.exports_dir.ends_with("exports"));
        s.notes = "cut the intro".into();
        s.edit_mode = "assisted".into();
        let file = s.save(&dir).unwrap();
        assert!(file.is_file());
        let back = WorkspaceSettings::load(&dir);
        assert_eq!(back.notes, "cut the intro");
        assert_eq!(back.edit_mode, "assisted");
        assert_eq!(back.editor_mode(), Some("assisted"));
        let junk = WorkspaceSettings { edit_mode: "nonsense".into(), ..Default::default() };
        assert_eq!(junk.editor_mode(), None);
    }

    #[test]
    fn checkout_defaults_import_from_workflows() {
        let dir = tmp("repo-ws");
        std::fs::create_dir_all(dir.join("workflows")).unwrap();
        let s = WorkspaceSettings::load(&dir);
        assert!(s.assets_dir.ends_with("workflows"));
        assert!(s.exports_dir.ends_with("editor/out") || s.exports_dir.ends_with("editor\\out"));
    }

    #[test]
    fn register_workspace_is_idempotent_and_active() {
        let dir = tmp("reg");
        let mut cfg = Config::default();
        cfg.register_workspace(&dir);
        cfg.register_workspace(&dir);
        assert_eq!(cfg.workspaces.len(), 1);
        assert_eq!(cfg.active_workspace(), Some(&cfg.workspaces[0]));
        assert!(WorkspaceSettings::file(&dir).is_file());
    }
}
