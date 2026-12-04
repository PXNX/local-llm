use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::flows::{FlowId, Forms};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
    /// overview: quick start + status; also where an unknown saved page lands
    #[serde(other)]
    Home,
}

/// GUI-only settings, kept outside the repo (%APPDATA%\local-llm-gui) so nothing private is ever committed.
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
    /// Recently opened workspaces.
    #[serde(default)]
    pub recent_workspaces: Vec<String>,
    /// Named workspaces with their own settings.
    #[serde(default)]
    pub workspaces: Vec<Workspace>,
    /// Active workspace name.
    #[serde(default)]
    pub active_workspace: String,
    /// User preferences.
    #[serde(default)]
    pub preferences: Preferences,
}

fn default_speed_factor() -> f32 { 1.0 }

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
#[serde(default)]
pub struct Workspace {
    pub name: String,
    pub path: String,
    pub assets_dir: String,
    pub exports_dir: String,
    pub notes: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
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
        }
    }
}

fn file() -> Option<PathBuf> {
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
}
