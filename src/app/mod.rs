mod editor_suite;
mod flow_page;
mod health_panel;
mod home;
mod models_page;
mod preferences;
mod coding_page;
mod docs_page;
mod queue_page;
mod tutorial;
mod settings_page;
mod setup;
#[cfg(test)]
mod ui_tests;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, RichText};

use crate::config::{Config, Page};
use crate::console;
use crate::envfile::EnvFile;
use crate::flows::{FlowId, Llm, Needs, Provider};
use crate::health::Health;
use crate::icons;
use crate::jobs::{self, JobHandle, Launch, State};
use crate::models::{Models, Status, ollama_id};
use crate::paths::{self, Paths};
use crate::servers::{self, Server, Servers};
use crate::taskbar::sound::{self, Cue};
use crate::taskbar::{Progress, Taskbar};
use crate::theme;
use crate::tray::Tray;
use crate::ui::{self, amber, green, red};

/// Repo-bound state, created once the local-llm folder is known.
pub struct Repo {
    pub paths: Paths,
    pub env: EnvFile,
    pub models: Models,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct TrashItem {
    original: std::path::PathBuf,
    trashed: std::path::PathBuf,
    label: String,
    /// Unix seconds when it was moved, so the list survives a restart.
    at: u64,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
}

/// Where the trash list is remembered between runs.
fn trash_manifest_path(dir: &std::path::Path) -> std::path::PathBuf {
    dir.join(".trash_gui").join("manifest.json")
}

/// Writes the trash list next to the trashed files (best effort from the callers).
fn trash_save(dir: &std::path::Path, items: &[TrashItem]) -> std::io::Result<()> {
    let file = trash_manifest_path(dir);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(items).unwrap_or_else(|_| "[]".into());
    std::fs::write(file, json)
}

/// Reads the trash list back, dropping entries whose trashed file is gone.
fn trash_load(dir: &std::path::Path) -> Vec<TrashItem> {
    std::fs::read_to_string(trash_manifest_path(dir))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<TrashItem>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.trashed.exists())
        .collect()
}

/// Frame-sequence capture from the environment: `LOCAL_LLM_SHOT_SEQ` is the output folder and
/// `LOCAL_LLM_SHOT_FRAMES` the frame count (default 30). `None` when the folder is not set.
fn shot_seq_from_env() -> Option<ShotSeq> {
    let dir = std::env::var_os("LOCAL_LLM_SHOT_SEQ").map(PathBuf::from).filter(|d| !d.as_os_str().is_empty())?;
    let frames = std::env::var("LOCAL_LLM_SHOT_FRAMES")
        .ok()
        .and_then(|n| n.trim().parse::<usize>().ok())
        .unwrap_or(30)
        .max(1);
    let _ = std::fs::create_dir_all(&dir);
    Some(ShotSeq { dir, frames, next: 0, saved: Arc::new(AtomicUsize::new(0)) })
}

/// Writes one captured frame as `frame_%03d.png` into the sequence folder.
fn save_shot(dir: &std::path::Path, index: usize, image: &egui::ColorImage) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let [w, h] = image.resolution();
    image::save_buffer(dir.join(format!("frame_{index:03}.png")), image.as_raw(), w as u32, h as u32, image::ColorType::Rgba8)
        .map_err(|e| std::io::Error::other(e.to_string()))
}

pub struct App {
    ctx: egui::Context,
    cfg: Config,
    repo: Option<Repo>,
    /// Settings of the active workspace, read from its own `.local-llm/workspace.json`.
    ws_settings: Option<crate::config::WorkspaceSettings>,
    servers: Servers,
    health: Health,
    /// Latest run of each flow (its log stays visible on the flow's page).
    jobs: HashMap<FlowId, JobHandle>,
    /// Only one flow runs at a time (GPU); the rest waits here and runs in order.
    running: Option<FlowId>,
    queue: VecDeque<(FlowId, Launch)>,
    /// The queue is on hold: waiting runs don't start by themselves until Start is pressed.
    held: bool,
    taskbar: Taskbar,
    /// Notification-area icon: open, unload/stop the llama.cpp router, quit.
    tray: Tray,
    coding: coding_page::Shared,
    /// Command lines and output of the router, Ollama and the editors (Coding page).
    console: console::Shared,
    /// The run whose log is shown on the Queue page (its job's address).
    queue_open: Option<usize>,
    /// Preset name typed on each flow's page.
    preset_name: HashMap<FlowId, String>,
    /// Windows started from buttons (setup.bat, git, editors, servers), so they aren't opened twice.
    launched: crate::sys::Launched,
    /// Runs started this session, newest first (the running one included), for the Queue page.
    recent: VecDeque<(FlowId, Launch, JobHandle)>,
    /// Flow whose setup dialog is open.
    prompt: Option<FlowId>,
    prompted: Option<FlowId>,
    /// Run whose "cancel this run?" dialog is open (the handle, so a run started meanwhile isn't hit).
    confirm_cancel: Option<(FlowId, JobHandle)>,
    /// "Quit while a flow is running?" dialog is open.
    confirm_quit: bool,
    /// Model id whose "delete this file?" dialog is open.
    confirm_delete_model: Option<String>,
    /// Filter text on the Models page.
    models_filter: String,
    /// Which section of the Models page is shown.
    models_tab: models_page::ModelsTab,
    /// The running interactive tutorial (if any) and its animated spotlight.
    tutorial: Option<tutorial::TutorialRun>,
    /// Sidebar row rects of this frame, for the tutorial spotlight.
    nav_rects: HashMap<Page, egui::Rect>,
    /// Named page regions of this frame, for the tutorial spotlight.
    tutorial_rects: HashMap<tutorial::Area, egui::Rect>,
    /// The guide open on the Docs page and the search over all of them.
    docs_selected: Option<String>,
    docs_search: String,
    /// Selected flow for "download only what this flow needs".
    models_flow_pick: FlowId,
    /// Storage path whose "delete this?" dialog is open.
    confirm_delete_storage: Option<std::path::PathBuf>,
    /// Deleted items moved to trash for undo.
    trash: Vec<TrashItem>,
    /// Set right before re-sending the close command, so that close isn't intercepted a second time.
    allow_close: bool,
    /// Unsaved text typed into env var fields (setup dialog and settings).
    env_edit: HashMap<&'static str, String>,
    /// Keys whose value is shown un-masked in Settings (the eye button next to the field).
    revealed: HashSet<&'static str>,
    /// MCP servers editor (multiple config targets).
    mcp_servers: Vec<(String, String, Vec<String>)>,
    mcp_name: String,
    mcp_command: String,
    mcp_args: String,
    mcp_loaded: bool,
    mcp_target: String,
    mcp_test_result: String,
    /// Answer of the last "Check key" on the OpenRouter card.
    key_check: Arc<Mutex<settings_page::KeyCheck>>,
    free_models: Arc<Mutex<FreeModels>>,
    llm_test: Arc<Mutex<String>>,
    bench_status: Arc<Mutex<String>>,
    bench_result: Arc<Mutex<Option<crate::config::BenchmarkResult>>>,
    notice: Option<(String, bool, Instant)>,
    last_tick: Instant,
    saved_json: String,
    ollama_was_up: bool,
    anim: crate::anim::AnimState,
    flow_search: String,
    show_all_flows: bool,
    editor_plan: Vec<String>,
    /// Decoded meter levels of the selected clip (path + one value per bar).
    editor_levels: Option<(std::path::PathBuf, Vec<f32>)>,
    /// Which clip `editor_levels` belongs to, so it is decoded only once per selection.
    editor_levels_clip: Option<usize>,
    /// Program monitor frame: (clip index, half-second bucket, texture, aspect ratio).
    editor_frame: Option<(usize, u32, egui::TextureHandle, f32)>,
    editor_timeline: Vec<EditorClip>,
    /// Crossfades between adjacent timeline clips.
    editor_transitions: Vec<Transition>,
    /// Text overlays on the lane under the clips.
    editor_texts: Vec<TextClip>,
    /// Transition kind picker: (index into `editor_transitions`, where it is shown).
    editor_transition_menu: Option<(usize, egui::Pos2)>,
    /// Project file the timeline was loaded from, with the parts the timeline has no lanes for.
    editor_project: Option<LoadedProject>,
    /// Crossfade handle being dragged: (index into `editor_transitions`, seconds at the grab).
    editor_crossfade_drag: Option<(usize, f32)>,
    /// Spring velocity of every crossfade handle, so a drag settles with a little overshoot.
    editor_crossfade_vel: Vec<f32>,
    /// Files in the workspace's assets folder, refreshed lazily by the media bin.
    editor_media: Vec<(String, u64)>,
    editor_media_at: Option<Instant>,
    editor_playhead: f32,
    editor_playhead_target: f32,
    editor_playhead_vel: f32,
    editor_snap: bool,
    editor_selected_clip: Option<usize>,
    /// Text overlay selected on the text lane.
    editor_selected_text: Option<usize>,
    editor_trim_drag: Option<usize>,
    editor_zoom: f32,
    editor_playing: bool,
    editor_playback_rate: f32,
    editor_snap_flash: f32,
    editor_select_pulse: f32,
    editor_scrub_inertia: f32,
    editor_trim_bounce: f32,
    editor_loop_in: f32,
    editor_loop_out: f32,
    editor_loop_enabled: bool,
    editor_markers: Vec<f32>,
    editor_marker_bounce: f32,
    /// Razor tool: the next timeline click cuts the clip under the pointer instead of selecting it.
    editor_razor: bool,
    /// Frame rate the editor quantizes to when nudging clips or the playhead.
    editor_fps: f32,
    /// Animated crossfade demo (`LOCAL_LLM_EDITOR_DEMO_TRANSITION_ANIM`): the handle springs to
    /// `target` from `start`, one fixed step per frame.
    editor_crossfade_demo: Option<CrossfadeDemo>,
    /// Frames drawn since the animated demo started (the live pass counter; a capture uses the
    /// saved-frame counter instead).
    editor_demo_frame: usize,
    /// Frame-sequence capture (`LOCAL_LLM_SHOT_SEQ`): one screenshot per frame, then close.
    shot_seq: Option<ShotSeq>,
}

/// Frame time of the animated demo: one fixed step per frame, so a recorded sequence is
/// reproducible no matter how fast the frames are rendered.
pub const DEMO_FRAME_DT: f32 = 1.0 / 30.0;

/// The animated crossfade demo's spring: where the handle starts and where it is pulled to.
#[derive(Clone, Copy)]
struct CrossfadeDemo {
    start: f32,
    target: f32,
}

/// Frame-sequence capture: writes `frame_000.png`, `frame_001.png`, ... into a folder and
/// closes the window after `frames` of them.
struct ShotSeq {
    dir: PathBuf,
    frames: usize,
    /// Index of the next frame to request (the previous request's callback has finished).
    next: usize,
    /// Frames already written, bumped by the screenshot callback.
    saved: Arc<AtomicUsize>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EditorClip {
    pub name: String,
    pub seconds: f32,
    pub speed: f32,
    pub muted: bool,
    pub solo: bool,
    /// The file behind the clip when it came from the media bin; a plain timeline block has none.
    pub path: Option<PathBuf>,
}

/// An editor project file opened into the timeline. The export log has no lane, so its count is
/// kept here for the project summary.
#[derive(Clone, Debug)]
struct LoadedProject {
    path: PathBuf,
    exports: usize,
}

#[derive(Default)]
pub enum FreeModels {
    #[default]
    NotLoaded,
    Loading,
    /// The free vision models OpenRouter still serves, plus whether the id in the field exists at all
    /// (OpenRouter answers a dead id with 400 "not a valid model ID").
    Loaded { free: Vec<String>, current_ok: bool },
    Failed(String),
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = Config::load();
        egui_extras::install_image_loaders(&cc.egui_ctx);
        crate::fonts::install(&cc.egui_ctx);
        crate::theme::install(&cc.egui_ctx, if cfg.dark { theme::Mode::Dark } else { theme::Mode::Light });
        let saved_json = cfg.to_json();
        let mut app = Self {
            ctx: cc.egui_ctx.clone(),
            servers: Servers::spawn(cc.egui_ctx.clone()),
            health: Health::spawn(cc.egui_ctx.clone()),
            repo: None,
            ws_settings: None,
            jobs: HashMap::new(),
            running: None,
            queue: VecDeque::new(),
            held: false,
            taskbar: Taskbar::new(cc),
            tray: Tray::new(cc.egui_ctx.clone()),
            coding: Default::default(),
            console: Default::default(),
            queue_open: None,
            preset_name: HashMap::new(),
            launched: Default::default(),
            recent: VecDeque::new(),
            prompt: None,
            prompted: None,
            confirm_cancel: None,
            confirm_quit: false,
            confirm_delete_model: None,
            models_filter: String::new(),
            models_tab: models_page::ModelsTab::from_key(&cfg.models_tab),
            tutorial: None,
            nav_rects: HashMap::new(),
            tutorial_rects: HashMap::new(),
            docs_selected: None,
            docs_search: String::new(),
            models_flow_pick: FlowId::Img2Video,
            confirm_delete_storage: None,
            trash: Vec::new(),
            allow_close: false,
            env_edit: HashMap::new(),
            revealed: HashSet::new(),
            key_check: Arc::default(),
            free_models: Arc::default(),
            llm_test: Arc::new(Mutex::new(String::new())),
            bench_status: Arc::new(Mutex::new(String::new())),
            bench_result: Arc::new(Mutex::new(None)),
            notice: None,
            last_tick: Instant::now(),
            saved_json,
            ollama_was_up: false,
            anim: crate::anim::AnimState::default(),
            flow_search: String::new(),
            show_all_flows: cfg.preferences.show_advanced_flows,
            editor_plan: Vec::new(),
            editor_levels: None,
            editor_levels_clip: None,
            editor_frame: None,
            editor_timeline: cfg.editor_timeline.clone(),
            editor_transitions: cfg.editor_transitions.clone(),
            editor_texts: cfg.editor_texts.clone(),
            editor_transition_menu: None,
            editor_project: None,
            editor_crossfade_drag: None,
            editor_crossfade_vel: Vec::new(),
            editor_media: Vec::new(),
            editor_media_at: None,
            editor_playhead: 0.0,
            editor_playhead_target: 0.0,
            editor_playhead_vel: 0.0,
            editor_snap: true,
            editor_selected_clip: None,
            editor_selected_text: None,
            editor_trim_drag: None,
            editor_zoom: 1.0,
            editor_playing: false,
            editor_playback_rate: 1.0,
            editor_snap_flash: 0.0,
            editor_select_pulse: 0.0,
            editor_scrub_inertia: 0.0,
            editor_trim_bounce: 0.0,
            editor_loop_in: 0.0,
            editor_loop_out: 1.0,
            editor_loop_enabled: false,
            editor_markers: Vec::new(),
            editor_marker_bounce: 0.0,
            editor_razor: false,
            editor_fps: 30.0,
            editor_crossfade_demo: None,
            editor_demo_frame: 0,
            shot_seq: shot_seq_from_env(),
            mcp_servers: Vec::new(),
            mcp_name: String::new(),
            mcp_command: String::new(),
            mcp_args: String::new(),
            mcp_loaded: false,
            mcp_target: "repo".to_string(),
            mcp_test_result: String::new(),
            cfg,
        };
        console::init(cc.egui_ctx.clone());
        if !crate::sys::mock_mode() {
            console::tail(app.console.clone(), servers::ollama_log(), "ollama");
        }
        if !crate::sys::mock_mode() {
            if let Some(root) = paths::find_repo(app.cfg.repo.as_deref()) {
                app.open_repo(root);
            }
        } else if let Some(root) = app.cfg.repo.clone().filter(|p| p.exists()) {
            app.open_repo(root);
        }
        // Demo/screenshot hook: open the editor with a real clip already selected. Options:
        //   LOCAL_LLM_EDITOR_DEMO_RAZOR=1         turn the razor tool on
        //   LOCAL_LLM_EDITOR_DEMO_MARKER=<0..1>   drop one marker at that timeline position
        //   LOCAL_LLM_EDITOR_DEMO_MARKERS="a,b"   drop several markers (comma list, 0..1)
        //   LOCAL_LLM_EDITOR_DEMO_NUDGE=<frames>  lengthen the selected clip by that many frames
        //   LOCAL_LLM_EDITOR_DEMO_TRANSITION=<s>  seed a second clip and a crossfade after clip 0
        //   LOCAL_LLM_EDITOR_DEMO_TRANSITION_KIND=<name>  transition type of that crossfade
        //   LOCAL_LLM_EDITOR_DEMO_TRANSITION_ANIM=1  spring the crossfade handle for a frame sequence
        //   LOCAL_LLM_EDITOR_DEMO_TEXT=<text>     seed a text clip on the text lane (no media needed)
        if let Some(path) = std::env::var_os("LOCAL_LLM_EDITOR_DEMO") {
            let path = std::path::PathBuf::from(path);
            app.add_asset_clip(path.clone());
            app.select(Page::EditorSuite);
            // Screenshot hooks: show the razor tool and markers without a mouse.
            if std::env::var_os("LOCAL_LLM_EDITOR_DEMO_RAZOR").is_some() {
                app.editor_razor = true;
            }
            let markers = std::env::var("LOCAL_LLM_EDITOR_DEMO_MARKERS").unwrap_or_default();
            let single = std::env::var("LOCAL_LLM_EDITOR_DEMO_MARKER").unwrap_or_default();
            for pos in markers.split(',').chain([single.as_str()]).filter_map(|p| p.trim().parse::<f32>().ok()) {
                app.editor_markers.push(pos.clamp(0.0, 1.0));
            }
            if let Some(frames) = std::env::var("LOCAL_LLM_EDITOR_DEMO_NUDGE").ok().and_then(|n| n.parse::<i32>().ok())
                && let Some(clip) = app.editor_selected_clip.and_then(|i| app.editor_timeline.get_mut(i))
            {
                clip.seconds = nudge_frames(clip.seconds, frames, app.editor_fps);
            }
            if let Some(seconds) = std::env::var("LOCAL_LLM_EDITOR_DEMO_TRANSITION").ok().and_then(|s| s.trim().parse::<f32>().ok()) {
                // A fade needs two neighbours: seed a second clip of the same media.
                if app.editor_timeline.len() == 1 {
                    app.add_asset_clip(path);
                    if let Some(second) = app.editor_timeline.get_mut(1) {
                        second.name = "Clip 2".to_string();
                    }
                }
                if app.editor_timeline.len() >= 2 {
                    let kind = std::env::var("LOCAL_LLM_EDITOR_DEMO_TRANSITION_KIND").unwrap_or_else(|_| default_transition_kind());
                    app.editor_transitions.retain(|t| t.after != 0);
                    app.editor_transitions.push(Transition { after: 0, seconds: seconds.max(0.0), kind });
                    app.editor_transitions.sort_by_key(|t| t.after);
                    // Select the first clip so the fade affordance in the header is visible.
                    app.editor_selected_clip = Some(0);
                }
            }
            // Animated capture: start the crossfade handle mid-spring. Every frame steps it
            // toward the longest fade the clips allow, so a frame sequence shows the motion.
            if std::env::var_os("LOCAL_LLM_EDITOR_DEMO_TRANSITION_ANIM").is_some()
                && let Some(t) = app.editor_transitions.first().cloned()
            {
                let max = crossfade_max(&app.editor_timeline, t.after);
                app.editor_crossfade_demo = Some(CrossfadeDemo { start: t.seconds, target: max * 0.96 });
                app.editor_crossfade_vel = vec![0.0];
                app.editor_demo_frame = 0;
            }
        }
        // Text lane hook (works without media too): one text clip, with the playhead in its
        // middle so the monitor previews its animation in a capture.
        if let Some(text) = std::env::var("LOCAL_LLM_EDITOR_DEMO_TEXT").ok().filter(|t| !t.trim().is_empty()) {
            let total = timeline_spans(&app.editor_timeline, &app.editor_transitions).1.max(1.0);
            let end = total.clamp(0.5, 3.0);
            app.editor_texts.push(TextClip { text, start: 0.0, end, ..Default::default() });
            app.editor_selected_text = Some(app.editor_texts.len() - 1);
            let mid = (end * 0.5 / total).clamp(0.0, 1.0);
            app.editor_playhead = mid;
            app.editor_playhead_target = mid;
            app.editor_playhead_vel = 0.0;
            app.select(Page::EditorSuite);
        }
        // Project hook: open an editor project file (the JSON `local-llm-tools editor-mcp` edits)
        // and land on the editor page. Later than the demo hooks, so an explicit project wins.
        if let Some(path) = std::env::var_os("LOCAL_LLM_EDITOR_PROJECT") {
            match app.load_editor_project(std::path::Path::new(&path)) {
                Ok(()) => app.select(Page::EditorSuite),
                Err(e) => app.notify(e, true),
            }
        }
        // Tutorial hook for captures, else the first run walks through the basics once.
        if let Some((index, step)) = tutorial::demo_tutorial() {
            app.start_tutorial_at(index, step);
        } else if let Some(index) = tutorial::first_run_tutorial(app.cfg.tour_done, &app.cfg.tutorials_done, app.cfg.page) {
            app.start_tutorial(index);
        }
        app
    }

    fn open_repo(&mut self, root: PathBuf) {
        let paths = Paths { root: root.clone() };
        let env = EnvFile::load(&paths.env_file());
        let models = Models::new(&self.ctx, &root);
        let root_str = root.display().to_string();
        self.cfg.repo = Some(root.clone());
        self.cfg.recent_workspaces.retain(|p| p != &root_str);
        self.cfg.recent_workspaces.insert(0, root_str);
        self.cfg.recent_workspaces.truncate(12);
        self.repo = Some(Repo { paths, env, models });
        // A folder opened as a project is a workspace: register it and read its own settings file.
        // The source checkout keeps its settings in memory only, so nothing is written into git.
        self.ws_settings = Some(if paths::is_repo(&root) {
            crate::config::WorkspaceSettings::load(&root)
        } else {
            self.cfg.register_workspace(&root)
        });
        // The workspace owns the starting editing mode; the editor can still change it for this session.
        if let Some(mode) = self.ws_settings.as_ref().and_then(|s| s.editor_mode()) {
            self.cfg.forms.editor.mode = mode.to_string();
        }
        self.migrate_model_folders();
        self.configure_models();
        // The trash list of a previous run, so deletes stay restorable after a restart.
        self.trash = trash_load(&self.models_dir());
        self.env_edit.clear();
        self.load_mcp_servers();
    }

    /// Older versions kept separate ComfyUI/Ollama folders in the GUI config: the ComfyUI one becomes
    /// MODELS_DIR, the Ollama one an old store whose files are offered to be moved.
    fn migrate_model_folders(&mut self) {
        let Some(r) = &mut self.repo else { return };
        let comfy = self.cfg.models_dir.take();
        if let Some(o) = self.cfg.ollama_dir.take() {
            self.cfg.ollama_prev.get_or_insert(o);
        }
        if let Some(d) = comfy
            && !r.env.is_set(paths::MODELS_KEY)
        {
            r.env.set(paths::MODELS_KEY, &d.display().to_string());
            if let Err(e) = r.env.save() {
                self.notify(format!("Could not write .env: {e}"), true);
            }
        }
    }

    /// The one folder for every model (MODELS_DIR in .env, default <repo>/models).
    fn models_dir(&self) -> PathBuf {
        self.repo.as_ref().map(|r| r.paths.models(&r.env.get(paths::MODELS_KEY))).unwrap_or_default()
    }

    /// Points servers, flows and the Models page at the models folder. ComfyUI's own folder stays a
    /// second root until its files are moved, so nothing is fetched twice.
    fn configure_models(&self) {
        static EXPORTED: Mutex<Option<PathBuf>> = Mutex::new(None);
        let Some(r) = &self.repo else { return };
        let dir = self.models_dir();
        let _ = std::fs::create_dir_all(&dir);
        paths::set_models(&dir);
        let ollama = dir.join(paths::OLLAMA);
        // Ollama started outside the GUI (tray app, autostart) reads the user environment
        let mut exported = EXPORTED.lock().unwrap();
        if exported.as_ref() != Some(&ollama) && std::env::var_os("OLLAMA_MODELS").is_none_or(|v| v != ollama) {
            let _ = crate::sys::setx("OLLAMA_MODELS", &ollama.display().to_string());
        }
        *exported = Some(ollama.clone());
        drop(exported);
        crate::models::remove_extra_paths(&r.paths.comfy());
        let mut roots = vec![dir.clone()];
        if r.paths.comfy_models() != dir {
            roots.push(r.paths.comfy_models());
        }
        let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
        let prev = paths::Previous { models: self.cfg.models_prev.as_deref(), ollama: self.cfg.ollama_prev.as_deref() };
        let old = paths::old_stores(&r.paths, &dir, &home, |k| std::env::var_os(k).map(PathBuf::from), prev);
        r.models.configure(roots, ollama, dir, old, r.env.get("HF_TOKEN"));
        r.models.track(&ollama_id(&self.llm().ollama_model));
        r.models.rescan();
    }

    pub fn llm(&self) -> Llm {
        match &self.repo {
            Some(r) => Llm {
                provider: Provider::from_env(&r.env.get("LLM_PROVIDER"), r.env.is_set("OPENROUTER_API_KEY")),
                ollama_model: Some(r.env.get("OLLAMA_MODEL")).filter(|m| !m.trim().is_empty()).unwrap_or_else(|| "qwen3-vl:4b".into()),
            },
            None => Llm { provider: Provider::OpenRouter, ollama_model: "qwen3-vl:4b".into() },
        }
    }

    pub fn needs(&self, id: FlowId) -> Needs {
        let mut n = self.cfg.forms.get(id).needs(&self.llm());
        n.servers.dedup();
        n
    }

    /// Env vars and models a flow still lacks.
    pub fn missing(&self, n: &Needs) -> (Vec<&'static str>, Vec<String>) {
        let Some(r) = &self.repo else { return (Vec::new(), Vec::new()) };
        let env = n.env.iter().copied().filter(|k| !r.env.is_set(k)).collect();
        let models = n.models.iter().filter(|m| !r.models.status(m).usable()).cloned().collect();
        (env, models)
    }

    pub fn ready(&self, id: FlowId) -> bool {
        let (env, models) = self.missing(&self.needs(id));
        env.is_empty() && models.is_empty()
    }

    /// Opens a console/app window from a button, unless the one it opened before is still open.
    pub(super) fn launch_once(&mut self, key: &str, cmd: &mut std::process::Command, what: &str) {
        match self.launched.spawn(key, cmd, Duration::from_secs(3)) {
            Ok(true) => {}
            Ok(false) => self.notify(format!("{what} is already open - close its window to start it again"), false),
            Err(e) => self.notify(format!("could not start {what}: {e}"), true),
        }
    }

    pub fn notify(&mut self, text: impl Into<String>, error: bool) {
        self.notice = Some((text.into(), error, Instant::now()));
    }

    fn running_job(&self) -> Option<(FlowId, &JobHandle)> {
        let id = self.running?;
        self.jobs.get(&id).map(|h| (id, h))
    }

    /// Starts the next queued run when nothing is running. Called every frame; a finished job repaints.
    fn pump_queue(&mut self) {
        if let Some(id) = self.running {
            let h = self.jobs.get(&id).cloned();
            if let Some(h) = h {
                let mut j = h.job.lock().unwrap();
                if j.running() {
                    return;
                }
                if !j.history_merged {
                    j.history_merged = true;
                    let steps = std::mem::take(&mut j.steps);
                    let title = j.title.clone();
                    let out_dir = j.out_dir.clone();
                    let state = j.state.clone();
                    let cue = match state {
                        State::Finished(0) if self.queue.is_empty() => Some(Cue::QueueDone),
                        State::Finished(0) => Some(Cue::RunDone),
                        State::Finished(_) | State::Failed(_) => Some(Cue::RunFailed),
                        State::Cancelled | State::Running => None,
                    };
                    drop(j);
                    self.merge_step_history(id, steps);
                    let secs = h.job.lock().unwrap().elapsed().as_secs_f32();
                    let state_str = match &state { State::Finished(0) => "ok".to_string(), State::Finished(c) => format!("exit {c}"), State::Failed(e) => format!("failed: {e}"), State::Cancelled => "cancelled".to_string(), State::Running => "running".to_string() };
                    self.cfg.run_history.insert(0, crate::config::RunHistoryEntry {
                        flow: id,
                        title: title.clone(),
                        state: state_str,
                        seconds: secs,
                        out_dir: out_dir.display().to_string(),
                        ts: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
                    });
                    self.cfg.run_history.truncate(100);
                    if matches!(state, State::Finished(0)) {
                        self.notify(format!("{title} finished. Output: {}", out_dir.display()), false);
                        if let Some(dir) = output_to_open(self.cfg.preferences.auto_open_output, &state, &out_dir) {
                            crate::sys::open(&dir);
                        }
                        let origin = self.ctx.content_rect().center_top() + eframe::egui::vec2(0.0, 80.0);
                        let count = if self.queue.is_empty() { 120 } else { 60 };
                        self.anim.burst_confetti(origin, count);
                    }
                    if let Some(cue) = cue.filter(|_| self.cfg.sounds) {
                        sound::play(cue);
                    }
                }
            }
        }
        self.running = None;
        if self.queue.is_empty() {
            self.held = false;
        } else if !self.held
            && let Some((id, launch)) = self.queue.pop_front()
        {
            self.start(id, launch);
        }
    }

    /// The running flow's progress for the taskbar button; paused while the queue waits on hold.
    fn taskbar_progress(&self) -> Progress {
        match self.running_job() {
            Some((_, h)) => h.job.lock().unwrap().progress.fraction().map_or(Progress::Busy, Progress::Value),
            None if self.held => Progress::Paused,
            None => Progress::None,
        }
    }

    fn start(&mut self, id: FlowId, launch: Launch) {
        let h = jobs::start(&self.ctx, launch.clone());
        self.recent.push_front((id, launch, h.clone()));
        self.recent.truncate(MAX_RECENT);
        self.jobs.insert(id, h);
        self.running = Some(id);
    }

    /// Asks before cancelling the flow's running run.
    fn ask_cancel(&mut self, id: FlowId) {
        if let Some(h) = self.jobs.get(&id).filter(|h| h.job.lock().unwrap().running()) {
            self.confirm_cancel = Some((id, h.clone()));
        }
    }

    /// Cheap periodic work, run at most every 2 s and only while frames are drawn.
    fn tick(&mut self) {
        if self.last_tick.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.last_tick = Instant::now();
        let mut reconfigure = false;
        if let Some(r) = &mut self.repo {
            if r.env.reload_if_changed() {
                self.env_edit.clear();
                reconfigure = true;
            }
        } else if let Some(root) = paths::find_repo(self.cfg.repo.as_deref()) {
            self.open_repo(root);
        }
        let up = self.servers.up(Server::Ollama);
        if up != self.ollama_was_up {
            self.ollama_was_up = up;
            reconfigure = true;
        }
        if reconfigure {
            self.configure_models();
        }
        self.save_config();
        self.poll_llama_router();
    }

    /// Frame-sequence capture: requests one screenshot per frame and closes the window once the
    /// last one is written. Does nothing unless `LOCAL_LLM_SHOT_SEQ` is set.
    fn drive_shot_seq(&mut self, ctx: &egui::Context) {
        let Some(seq) = &mut self.shot_seq else { return };
        let saved = seq.saved.load(Ordering::SeqCst);
        if saved >= seq.frames {
            self.shot_seq = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // One request at a time: the previous frame's callback has run once `saved` caught up.
        if seq.next == saved {
            let index = saved;
            let dir = seq.dir.clone();
            let counter = Arc::clone(&seq.saved);
            ctx.request_screenshot(move |image: Arc<egui::ColorImage>| {
                let _ = save_shot(&dir, index, &image);
                counter.fetch_add(1, Ordering::SeqCst);
            });
            seq.next += 1;
        }
        // Keep frames coming: the sequence advances one screenshot per painted frame.
        ctx.request_repaint();
    }

    /// Blends a finished run's step durations into the flow's saved history (exponential moving
    /// average), so the next run's ETA is informed even before its own progress counters kick in.
    fn merge_step_history(&mut self, id: FlowId, steps: Vec<(String, Duration)>) {
        if steps.is_empty() {
            return;
        }
        let saved = self.cfg.step_times.entry(id).or_default();
        for (tag, dur) in steps {
            let secs = dur.as_secs_f32();
            saved.entry(tag).and_modify(|avg| *avg = *avg * 0.7 + secs * 0.3).or_insert(secs);
        }
    }

    fn save_config(&mut self) {
        let json = self.cfg.to_json();
        if json != self.saved_json {
            Config::save_json(&json);
            self.saved_json = json;
        }
    }

    /// Folder of the active workspace, else the open repo.
    pub(super) fn workspace_dir(&self) -> Option<PathBuf> {
        self.cfg
            .active_workspace()
            .map(|w| w.dir())
            .filter(|p| p.is_dir())
            .or_else(|| self.repo.as_ref().map(|r| r.paths.root.clone()))
    }

    /// Settings read from the active workspace's own file.
    pub(super) fn workspace_settings(&self) -> Option<crate::config::WorkspaceSettings> {
        self.ws_settings.clone().or_else(|| self.workspace_dir().map(|d| crate::config::WorkspaceSettings::load(&d)))
    }

    /// Writes the workspace settings into the workspace folder and keeps the registry in sync.
    pub(super) fn save_workspace_settings(&mut self, settings: &crate::config::WorkspaceSettings) {
        let Some(dir) = self.workspace_dir() else { return };
        match settings.save(&dir) {
            Ok(_) => {
                if let Some(w) = self.cfg.workspaces.iter_mut().find(|w| w.dir() == dir) {
                    w.name = settings.name.clone();
                    if self.cfg.active_workspace.is_empty() {
                        self.cfg.active_workspace = settings.name.clone();
                    }
                }
                self.ws_settings = Some(settings.clone());
                self.save_config();
                self.notify(format!("Workspace settings saved to {}", crate::config::WorkspaceSettings::file(&dir).display()), false);
            }
            Err(e) => self.notify(format!("Could not save workspace settings: {e}"), true),
        }
    }

    /// Adds a media file to the timeline and selects it (the entry point for demos and tests, so
    /// the meters can be shown with real levels without a mouse).
    pub fn add_asset_clip(&mut self, path: std::path::PathBuf) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        self.editor_timeline.push(EditorClip { name, seconds: 5.0, speed: 1.0, muted: false, solo: false, path: Some(path) });
        self.editor_selected_clip = Some(self.editor_timeline.len() - 1);
        self.editor_select_pulse = 1.0;
    }

    /// Opens an editor project file into the timeline and text lane (`local-llm-tools
    /// editor-mcp` edits the same JSON). The export log has no lane: it is counted in the project
    /// summary instead. On any error the current timeline is left untouched.
    pub fn load_editor_project(&mut self, path: &std::path::Path) -> Result<(), String> {
        if !path.is_file() {
            // EditorProject::load treats a missing file as a fresh project; opening one must not.
            return Err(format!("editor project not found: {}", path.display()));
        }
        let project = local_llm_media::editor::EditorProject::load(path)?;
        let (mut clips, mut transitions) = timeline_from_project(&project);
        for (i, clip) in clips.iter_mut().enumerate() {
            if clip.name.trim().is_empty() {
                clip.name = format!("Clip {}", i + 1);
            }
        }
        for t in &mut transitions {
            t.seconds = t.seconds.min(crossfade_max(&clips, t.after));
        }
        prune_transitions(&mut transitions, clips.len());
        self.editor_timeline = clips;
        self.editor_transitions = transitions;
        self.editor_texts = texts_from_project(&project);
        self.editor_project = Some(LoadedProject { path: path.to_path_buf(), exports: project.exports.len() });
        // The old selection, drags and playhead belong to the timeline that just went away.
        self.editor_selected_clip = None;
        self.editor_selected_text = None;
        self.editor_transition_menu = None;
        self.editor_crossfade_drag = None;
        self.editor_crossfade_vel.clear();
        self.editor_trim_drag = None;
        self.editor_playhead = 0.0;
        self.editor_playhead_target = 0.0;
        self.editor_playhead_vel = 0.0;
        self.editor_playing = false;
        Ok(())
    }

    /// Number of clips on the timeline (also the entry point for headless UI tests).
    pub fn clip_count(&self) -> usize {
        self.editor_timeline.len()
    }

    /// Text overlays and exports of the loaded project file, `None` when no project was opened.
    pub fn project_counts(&self) -> Option<(usize, usize)> {
        self.editor_project.as_ref().map(|p| (self.editor_texts.len(), p.exports))
    }

    /// The decoded meter levels of the selected clip (empty until the editor has drawn once).
    pub fn editor_levels(&self) -> &[f32] {
        self.editor_levels.as_ref().map(|(_, l)| l.as_slice()).unwrap_or_default()
    }

    /// Whether the razor tool is on (also the entry point for headless UI tests).
    pub fn razor_enabled(&self) -> bool {
        self.editor_razor
    }

    /// How many markers sit on the timeline.
    pub fn marker_count(&self) -> usize {
        self.editor_markers.len()
    }

    /// The crossfades on the timeline (also the entry point for headless UI tests).
    pub fn transitions(&self) -> &[Transition] {
        &self.editor_transitions
    }

    /// The text overlays on the text lane (also the entry point for headless UI tests).
    pub fn texts(&self) -> &[TextClip] {
        &self.editor_texts
    }

    /// Duration of the selected clip in seconds, `None` when nothing is selected.
    pub fn selected_clip_seconds(&self) -> Option<f32> {
        self.editor_selected_clip.and_then(|i| self.editor_timeline.get(i)).map(|c| c.seconds)
    }

    /// Switches to a page (also the entry point for headless UI tests).
    pub fn select(&mut self, page: Page) {
        self.cfg.page = page;
        if let Page::Flow(id) = page {
            // ask for missing env vars / models right when the flow is picked (once per visit)
            if self.prompted != Some(id) && !self.ready(id) {
                self.prompt = Some(id);
            }
            self.prompted = Some(id);
        } else {
            self.prompted = None;
        }
        if page == Page::Models
            && let Some(r) = &self.repo
        {
            r.models.rescan();
            r.models.scan_storage();
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("local-llm").size(17.0).strong().color(theme::text()));
            if ui.link(RichText::new(format!("v{}", setup::VERSION)).small()).on_hover_text("GUI version - open the releases").clicked() {
                crate::sys::open_url(setup::RELEASES_URL);
            }
            if ui::tool(ui, icons::GITHUB, "local-llm on GitHub").clicked() {
                crate::sys::open_url(setup::REPO_WEB);
            }
            ui.add_space(4.0);
            for server in [Server::Ollama, Server::Comfy] {
                let up = self.servers.up(server);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    if up { ui::dot_pulse(ui, green()); } else { ui::dot(ui, theme::faint()); }
                    ui.label(RichText::new(server.name()).color(if up { theme::text() } else { theme::muted() })).on_hover_text(if up {
                        "running"
                    } else {
                        "not running - started automatically when a flow needs it"
                    });
                    if up {
                        if server == Server::Comfy && ui::tool(ui, icons::OPEN_IN_NEW, "open ComfyUI in the browser").clicked() {
                            crate::sys::open_url(&crate::paths::comfy_base());
                        }
                    } else if servers::starting(server) {
                        ui.spinner().on_hover_text(format!("{} is starting ...", server.name()));
                    } else if let Some(r) = &self.repo
                        && ui::tool(ui, icons::POWER, &format!("start {}", server.name())).clicked()
                    {
                        let root = r.paths.root.clone();
                        if let Err(e) = servers::start(server, &root) {
                            self.notify(e, true);
                        }
                    }
                });
                ui.add_space(4.0);
            }
            ui.separator();
            let llm = self.llm();
            let (icon, text) = match (llm.provider, &self.repo) {
                (Provider::OpenRouter, Some(r)) => {
                    (icons::CLOUD_OUTLINE, or_default(&r.env.get("OPENROUTER_MODEL"), DEFAULT_OPENROUTER_MODEL))
                }
                (Provider::OpenCode, Some(r)) => {
                    (icons::CLOUD_OUTLINE, or_default(&r.env.get("OPENCODE_MODEL"), "opencode/deepseek-v4.1-flash-free"))
                }
                (Provider::LlamaCpp, Some(r)) => {
                    (icons::DESKTOP_TOWER, crate::llamacpp::model_id(&r.env.get(crate::llamacpp::MODEL_KEY)))
                }
                (Provider::LocalAI, _) => (icons::DESKTOP_TOWER, "Local AI (Ollama/llama.cpp)".into()),
                _ => (icons::DESKTOP_TOWER, llm.ollama_model.clone()),
            };
            let weak = ui.visuals().weak_text_color();
            ui::icon(ui, icon, weak);
            if ui.link(text).on_hover_text("writer for the flows - change on the Coding page or in Settings").clicked() {
                self.select(Page::Coding);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // one compact indicator for the whole queue; details on the Queue page
                let held = if self.held { " on hold" } else { "" };
                let waiting = match self.queue.len() {
                    0 => String::new(),
                    n => format!(" · +{n} queued{held}"),
                };
                if let Some((id, h)) = self.running_job() {
                    let history = self.cfg.step_times.get(&id);
                    let mut j = h.job.lock().unwrap();
                    let frac = j.progress.fraction();
                    let eta = j.eta(history, self.cfg.bench_speed_factor);
                    let text = format!(
                        "{} {}{}{waiting}",
                        j.title,
                        mmss(j.elapsed()),
                        eta.map(|e| format!(" · {} left", mmss(e))).unwrap_or_default()
                    );
                    drop(j);
                    // a progress bar only senses hover by itself
                    let width = ui.available_width().min(300.0);
                    let bar = ui::progress(ui, frac, width, &text, ui::accent()).interact(egui::Sense::click());
                    let bar = bar.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if bar.on_hover_text("open the queue").clicked() {
                        self.select(Page::Queue);
                    }
                    ui.ctx().request_repaint_after(Duration::from_secs(1));
                } else if !self.queue.is_empty() && ui.link(format!("{} queued{held}", self.queue.len())).clicked() {
                    self.select(Page::Queue);
                }
                if let Some(r) = &self.repo
                    && r.models.busy()
                    && ui::tool(ui, icons::PROGRESS_DOWNLOAD, "models are downloading - open Models").clicked()
                {
                    self.select(Page::Models);
                }
            });
        });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.add(icons::ROCKET_LAUNCH.image(22.0, ui::accent()));
            ui.label(RichText::new("local-llm").size(18.0).strong());
        });
        ui.add_space(2.0);
        ui.label(RichText::new("  local AI studio").small().weak());
        ui.add_space(10.0);

        let mut clicked = None;
        for (icon, label, page) in [
            (icons::HOME, "Home", Page::Home),
            (icons::MOVIE_OPEN_PLAY, "Video Editor", Page::EditorSuite),
            (icons::WRENCH, "Studio", Page::Studio),
            (icons::PLAYLIST_PLAY, "Queue", Page::Queue),
            (icons::DATABASE, "Models", Page::Models),
            (icons::COG, "Preferences / Setup", Page::Preferences),
            (icons::BOOK_OPEN_PAGE_VARIANT, "Docs / Guides", Page::Docs),
            (icons::HELP_CIRCLE_OUTLINE, "Tutorials", Page::Tour),
            (icons::ROBOT, "Coding / LLM", Page::Coding),
        ] {
            let row = Self::nav_row(ui, icon, label, self.cfg.page == page, false);
            self.nav_rects.insert(page, row.rect);
            if row.clicked() {
                clicked = Some(page);
            }
        }
        // The running job stays one click away - everything else lives in Studio.
        if let Some(r) = self.running
            && Self::nav_row(ui, r.icon(), &format!("Running · {}", self.cfg.forms.get(r).title()), self.cfg.page == Page::Flow(r), true).clicked()
        {
            clicked = Some(Page::Flow(r));
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        egui::ScrollArea::vertical().id_salt("nav").auto_shrink([false, false]).show(ui, |ui| {
            self.nav_footer(ui);
        });
        if let Some(p) = clicked { self.select(p); }
    }

    /// One sidebar row, painted at an exact size so long labels can never push the rail around.
    fn nav_row(ui: &mut egui::Ui, icon: icons::Icon, label: &str, selected: bool, busy: bool) -> egui::Response {
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 30.0), egui::Sense::click());
        let t = ui.ctx().animate_bool(resp.id.with("hover"), resp.hovered() || selected);
        let p = ui.painter();
        if t > 0.01 || selected {
            let c = ui::accent();
            let bg = if selected {
                theme::surface()
            } else {
                Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (18.0 * t) as u8)
            };
            p.rect_filled(rect, 8.0, bg);
        }
        if selected {
            let bar = egui::Rect::from_min_size(egui::pos2(rect.left() + 2.0, rect.center().y - 8.0), egui::vec2(3.0, 16.0));
            p.rect_filled(bar, 2.0, ui::accent());
        }
        let active = selected || resp.hovered();
        let color = if active { ui::accent() } else { theme::muted() };
        icon.image(16.0, color).paint_at(ui, egui::Rect::from_center_size(egui::pos2(rect.left() + 20.0, rect.center().y), egui::vec2(16.0, 16.0)));
        let text_color = if active { theme::text() } else { theme::muted() };
        p.text(
            egui::pos2(rect.left() + 36.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.5),
            text_color,
        );
        if busy {
            let a = 0.55 + 0.45 * (ui.input(|i| i.time) as f32 * 4.0).sin();
            p.circle_filled(egui::pos2(rect.right() - 14.0, rect.center().y), 4.0, green().gamma_multiply(a));
            ui.ctx().request_repaint_after(Duration::from_millis(80));
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// Bottom of the sidebar: what the local model is doing, and how it is tuned.
    fn nav_footer(&mut self, ui: &mut egui::Ui) {
        let (url, model, _) = self.llama_config();
        let status = self.coding.lock().unwrap().llama.status.clone();
        let running = matches!(status, Some(Ok(ref r)) if r.running);
        let (color, text) = match status {
            Some(Ok(r)) if r.loaded(&model) => (green(), format!("{} ready", crate::llamacpp::display_name(&model))),
            Some(Ok(r)) if r.loading(&model) => (amber(), format!("loading {} ...", crate::llamacpp::display_name(&model))),
            Some(Ok(r)) if r.running => (amber(), "router running, no model".into()),
            Some(Ok(_)) => (theme::faint(), "router not running".into()),
            Some(Err(_)) => (red(), "router not answering".into()),
            None => (theme::faint(), format!("asking {url} ...")),
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if running { ui::dot_pulse(ui, color); } else { ui::dot(ui, color); }
            ui.label(RichText::new(text).small().color(theme::muted()));
        })
        .response
        .on_hover_text(self.llama_tip());
        let profile = self.profile();
        let tuned = format!("Tuned for {} · {}k context", profile.label(), self.llama_ctx() / 1024);
        if ui.link(RichText::new(tuned).small()).on_hover_text("change on the Coding page").clicked() {
            self.select(Page::Coding);
        }
        ui.add_space(6.0);
        ui.separator();
    }

    /// Asked once when the window is closed while a flow is running or queued.
    fn confirm_quit_dialog(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut quit = false;
        let modal = egui::Modal::new(egui::Id::unique("confirm_quit")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.heading("Quit local-llm?");
            ui.label("A flow is still running - quitting stops it and loses its progress.");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::image_and_text(icons::STOP.image(16.0, red()), RichText::new("Quit anyway").color(red()))).clicked() {
                    quit = true;
                }
                if ui.button("Keep running").clicked() {
                    close = true;
                }
            });
        });
        if modal.should_close() {
            close = true;
        }
        if quit {
            self.confirm_quit = false;
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if close {
            self.confirm_quit = false;
        }
    }

    fn trash_dir(&self) -> Option<std::path::PathBuf> {
        Some(self.models_dir().join(".trash_gui"))
    }

    fn move_to_trash(&mut self, path: &std::path::Path, label: String) -> Result<(), String> {
        let trash = self.trash_dir().ok_or("No models dir")?;
        std::fs::create_dir_all(&trash).map_err(|e| e.to_string())?;
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        let dest = trash.join(format!("{ts}_{}", name));
        if path.is_dir() {
            // move dir: try rename, else copy+remove
            if std::fs::rename(path, &dest).is_err() {
                Self::copy_dir_all(path, &dest).map_err(|e| e.to_string())?;
                std::fs::remove_dir_all(path).map_err(|e| e.to_string())?;
            }
        } else {
            if std::fs::rename(path, &dest).is_err() {
                std::fs::copy(path, &dest).map_err(|e| e.to_string())?;
                std::fs::remove_file(path).map_err(|e| e.to_string())?;
            }
        }
        self.trash.push(TrashItem { original: path.to_path_buf(), trashed: dest, label, at: now_secs() });
        self.trash.retain(|t| now_secs().saturating_sub(t.at) < 30 * 60);
        let _ = trash_save(&trash, &self.trash);
        Ok(())
    }

    fn restore_trash(&mut self, idx: usize) -> Result<(), String> {
        if idx >= self.trash.len() { return Err("Trash item not found".into()); }
        let item = self.trash.remove(idx);
        if let Some(parent) = item.original.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        if std::fs::rename(&item.trashed, &item.original).is_err() {
            if item.trashed.is_dir() {
                Self::copy_dir_all(&item.trashed, &item.original).map_err(|e| e.to_string())?;
                std::fs::remove_dir_all(&item.trashed).map_err(|e| e.to_string())?;
            } else {
                std::fs::copy(&item.trashed, &item.original).map_err(|e| e.to_string())?;
                std::fs::remove_file(&item.trashed).map_err(|e| e.to_string())?;
            }
        }
        if let Some(dir) = self.trash_dir() {
            let _ = trash_save(&dir, &self.trash);
        }
        Ok(())
    }

    
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() { Self::copy_dir_all(&entry.path(), &to)?; }
        else { std::fs::copy(entry.path(), to)?; }
    }
    Ok(())
}
    fn confirm_delete_model_dialog(&mut self, ctx: &egui::Context) {
        let Some(id) = self.confirm_delete_model.clone() else { return };
        let Some(repo) = self.repo.as_ref().map(|r| (r.models.clone(), r.models.comfy_model(&id).map(|m| format!("{}/{}", m.dir, m.file)), r.models.local_model(&id).map(|m| format!("{}/{}", m.dir, m.file)), r.models.share(&id))) else { self.confirm_delete_model = None; return };
        let (models, comfy_name, local_name, share) = repo;
        let name = id.strip_prefix("ollama:").map(str::to_owned).or(comfy_name).or(local_name).unwrap_or_else(|| id.clone());
        let mut close = false;
        let mut trash_it = false;
        let mut delete_perm = false;
        let mut dry_run = false;
        let modal = egui::Modal::new(egui::Id::unique("confirm_delete_model")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading("Delete model file?");
            ui.label(format!("Target: {name}"));
            match &share {
                Some(crate::models::Share::Shared(with)) => {
                    ui.colored_label(amber(), format!("Warning: shared/hard-linked with {with}. Deleting may affect shared storage; verify before deleting."));
                }
                Some(crate::models::Share::Duplicate { with, bytes }) => {
                    ui.colored_label(amber(), format!("Warning: duplicate of {with} ({}). Removing one copy is usually safe, but verify.", crate::sys::human(*bytes)));
                }
                None => {}
            }
            if id.starts_with("ollama:") {
                ui.label(RichText::new("Ollama: uses `ollama rm` when running; otherwise removes manifest. Not trash-restorable.").small().weak());
            } else {
                ui.label(RichText::new("File-based model: you can move to trash for undo.").small().weak());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Dry run").clicked() { dry_run = true; }
                if !id.starts_with("ollama:") && ui.button("Move to trash").clicked() { trash_it = true; }
                if ui.add(egui::Button::image_and_text(icons::DELETE_OUTLINE.image(16.0, red()), RichText::new("Delete permanently").color(red()))).clicked() {
                    delete_perm = true;
                }
                if ui.button("Cancel").clicked() { close = true; }
            });
        });
        if modal.should_close() { close = true; }
        if dry_run {
            self.notify(format!("Dry run: would delete {name}. Shared state: {:?}. No files changed.", share), false);
            close = false;
        }
        if trash_it || delete_perm {
            let models = models.clone();
            let result = if id.starts_with("ollama:") {
                models.delete_model(&id)
            } else if trash_it {
                let status = models.status(&id);
                let path = match status { crate::models::Status::Present(p) | crate::models::Status::SizeDiffers { path: p, .. } => Some(p), _ => None };
                if let Some(p) = path { self.move_to_trash(&p, name.clone()).map(|_| { models.rescan(); models.scan_storage(); }) }
                else { models.delete_model(&id) }
            } else {
                models.delete_model(&id)
            };
            self.confirm_delete_model = None;
            match result {
                Ok(()) => { self.notify(format!("Deleted/moved to trash: {name}"), false); models.rescan(); models.scan_storage(); }
                Err(e) => self.notify(format!("Could not delete {name}: {e}"), true),
            }
        } else if close {
            self.confirm_delete_model = None;
        }
    }

    fn confirm_delete_storage_dialog(&mut self, ctx: &egui::Context) {
        let Some(path) = self.confirm_delete_storage.clone() else { return };
        let Some(_r) = &self.repo else { self.confirm_delete_storage = None; return };
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let size = if path.is_dir() { crate::models::store::dir_size(&path) } else { std::fs::metadata(&path).map_or(0, |m| m.len()) };
        let mut close = false;
        let mut trash_it = false;
        let mut delete_perm = false;
        let mut dry_run = false;
        let modal = egui::Modal::new(egui::Id::unique("confirm_delete_storage")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading("Delete from models folder?");
            ui.label(format!("{} ({})", name, crate::sys::human(size)));
            ui.label(RichText::new(path.display().to_string()).small().weak());
            ui.colored_label(amber(), "Warning: if this file is hard-linked/shared by other tools, verify impact before deleting.");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Dry run").clicked() { dry_run = true; }
                if ui.button("Move to trash").clicked() { trash_it = true; }
                if ui.add(egui::Button::image_and_text(icons::DELETE_OUTLINE.image(16.0, red()), RichText::new("Delete permanently").color(red()))).clicked() { delete_perm = true; }
                if ui.button("Cancel").clicked() { close = true; }
            });
        });
        if modal.should_close() { close = true; }
        if dry_run {
            self.notify(format!("Dry run: would delete {} ({}). No files changed.", path.display(), crate::sys::human(size)), false);
        } else if trash_it || delete_perm {
            let models = self.repo.as_ref().map(|r| r.models.clone());
            let Some(models) = models else { self.confirm_delete_storage = None; return; };
            let result = if trash_it { self.move_to_trash(&path, name.clone()) } else { models.delete_path(&path) };
            self.confirm_delete_storage = None;
            match result {
                Ok(()) => { self.notify(format!("Deleted/moved to trash: {name}"), false); models.rescan(); models.scan_storage(); }
                Err(e) => self.notify(format!("Could not delete {name}: {e}"), true),
            }
        } else if close {
            self.confirm_delete_storage = None;
        }
    }

    fn notice_ui(&mut self, ctx: &egui::Context) {
        let Some((text, error, at)) = self.notice.clone() else { return };
        let age = at.elapsed().as_secs_f32();
        if age > 8.0 {
            self.notice = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(32));
        let slide = (1.0 - (age / 0.28).min(1.0)).powf(2.0) * 40.0;
        let fade = if age > 7.2 { ((8.0 - age) / 0.8).clamp(0.0, 1.0) } else { 1.0 };
        let (icon, base) = if error { (icons::ALERT_CIRCLE, red()) } else { (icons::CHECK_CIRCLE, green()) };
        let alpha = (fade * 255.0) as u8;
        let color = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha);
        egui::Area::new(egui::Id::unique("notice"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0 + slide, -18.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_opacity(fade);
                let shadow = egui::epaint::Shadow {
                    offset: [0, 4],
                    blur: 14,
                    spread: 0,
                    color: Color32::from_black_alpha((90.0 * fade) as u8),
                };
                egui::Frame::new()
                    .fill(theme::surface_high())
                    .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.6)))
                    .corner_radius(theme::RADIUS)
                    .inner_margin(12)
                    .shadow(shadow)
                    .show(ui, |ui| {
                        ui.set_max_width(520.0);
                        ui.horizontal(|ui| {
                            ui::icon(ui, icon, color);
                            ui.label(text.as_str());
                            if ui.small_button("×").on_hover_text("Dismiss").clicked() {
                                self.notice = None;
                            }
                        });
                    });
            });
    }
}

pub fn clamp_clip_seconds(s:f32)->f32{ s.clamp(0.5,120.0) }

pub fn clamp_clip_speed(s:f32)->f32{ s.clamp(0.25,4.0) }

pub fn split_clip_seconds(seconds: f32, ratio: f32) -> Option<(f32, f32)> {
    let ratio = ratio.clamp(0.1, 0.9);
    if seconds < 1.0 { return None; }
    let left = (seconds * ratio).max(0.5);
    let right = (seconds - left).max(0.5);
    if (left + right - seconds).abs() > 0.01 {
        // adjust to preserve total
        let left = clamp_clip_seconds(seconds * ratio);
        let right = clamp_clip_seconds(seconds - left);
        if left < 0.5 || right < 0.5 { return None; }
        return Some((left, right));
    }
    Some((left, right))
}

/// What a razor cut leaves of a clip: `Both` keeps the two halves, `Left`/`Right` drop one
/// side, like OpenShot's Shift/Ctrl razor modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RazorKeep { Both, Left, Right }

/// The two sides a razor cut at `local` (0..1 through the clip) leaves behind, `None` for a
/// side the keep modifier drops. Cuts under half a second from either edge are refused, the
/// same way OpenShot never cuts on a clip edge.
pub fn razor_parts(seconds: f32, local: f32, keep: RazorKeep) -> Option<(Option<f32>, Option<f32>)> {
    let left = seconds * local.clamp(0.0, 1.0);
    let right = seconds - left;
    if seconds < 1.0 || left < 0.5 || right < 0.5 { return None; }
    match keep {
        RazorKeep::Both => Some((Some(left), Some(right))),
        RazorKeep::Left => Some((Some(left), None)),
        RazorKeep::Right => Some((None, Some(right))),
    }
}

/// The clip under a timeline fraction: its index and how far into it the position is (0..1).
/// `total` is the same timeline duration the canvas is drawn with. `None` past the last clip.
pub fn clip_at(clips: &[EditorClip], pos: f32, total: f32) -> Option<(usize, f32)> {
    if clips.is_empty() || total <= 0.0 { return None; }
    let at = pos.clamp(0.0, 1.0) * total;
    let mut start = 0.0;
    for (i, c) in clips.iter().enumerate() {
        let len = c.seconds.max(0.5);
        let end = start + len;
        if at < end || (i + 1 == clips.len() && at <= end) {
            return Some((i, ((at - start) / len).clamp(0.0, 1.0)));
        }
        start = end;
    }
    None
}

/// Frame rate for the editor's frame grid, clamped to something usable.
pub fn editor_fps(fps: f32) -> f32 {
    if fps.is_finite() { fps.clamp(1.0, 240.0) } else { 30.0 }
}

/// A duration rounded to the nearest frame, never shorter than one frame.
pub fn quantize_to_frame(seconds: f32, fps: f32) -> f32 {
    let fps = editor_fps(fps);
    (seconds.max(0.0) * fps).round().max(1.0) / fps
}

/// Nudge a clip duration by whole frames (OpenShot's frame nudge), clamped to the clip range.
pub fn nudge_frames(seconds: f32, frames: i32, fps: f32) -> f32 {
    let fps = editor_fps(fps);
    (quantize_to_frame(seconds, fps) + frames as f32 / fps).clamp(0.5, 120.0)
}

/// Nudge the playhead by whole frames, quantized to the frame grid and clamped to the timeline.
pub fn nudge_playhead(playhead: f32, frames: i32, fps: f32, total: f32) -> f32 {
    if total <= 0.0 {
        return playhead.clamp(0.0, 1.0);
    }
    let frames_total = (total * editor_fps(fps)).max(1.0);
    let at = (playhead.clamp(0.0, 1.0) * frames_total).round() + frames as f32;
    at.clamp(0.0, frames_total) / frames_total
}

/// Add a marker unless one already sits on the same frame (OpenShot never stacks markers on
/// one frame), keeping the list sorted. Returns true when it was added.
pub fn add_marker(markers: &mut Vec<f32>, pos: f32, total: f32, fps: f32) -> bool {
    let pos = pos.clamp(0.0, 1.0);
    let frame = if total > 0.0 { 1.0 / (total * editor_fps(fps)) } else { 0.001 };
    if markers.iter().any(|m| (m - pos).abs() < frame * 0.5) { return false; }
    markers.push(pos);
    markers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    true
}

pub fn trim_seconds(seconds: f32, delta_seconds: f32) -> f32 {
    clamp_clip_seconds(seconds + delta_seconds)
}

#[allow(dead_code)]
pub fn reorder_clip(len: usize, from: usize, to: usize) -> Option<(usize, usize)> {
    if from >= len || to >= len || from == to { return None; }
    Some((from, to))
}

pub fn nearest_marker(markers: &[f32], pos: f32, dir: i32) -> Option<f32> {
    let pos = pos.clamp(0.0,1.0);
    if dir >= 0 {
        markers.iter().copied().filter(|m| *m > pos + 0.001).min_by(|a,b| a.partial_cmp(b).unwrap())
    } else {
        markers.iter().copied().filter(|m| *m < pos - 0.001).max_by(|a,b| a.partial_cmp(b).unwrap())
    }
}

pub fn normalize_loop_range(a: f32, b: f32) -> (f32, f32) {
    let a = a.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    if (a-b).abs() < 0.01 { return (0.0, 1.0); }
    if a <= b { (a,b) } else { (b,a) }
}

pub fn damp_inertia(v: f32, dt: f32) -> f32 {
    let dt = dt.clamp(0.0, 0.05);
    let v = v * (1.0 - (6.0 * dt)).max(0.0);
    if v.abs() < 0.001 { 0.0 } else { v }
}

pub fn spring_step(pos: f32, vel: f32, target: f32, dt: f32) -> (f32, f32) {
    let dt = dt.clamp(0.0, 0.05);
    let stiffness = 120.0;
    let damping = 18.0;
    let force = (target - pos) * stiffness - vel * damping;
    let vel = vel + force * dt;
    let pos = (pos + vel * dt).clamp(0.0, 1.0);
    let vel = if (target-pos).abs() < 0.0005 && vel.abs() < 0.01 { 0.0 } else { vel };
    (pos, vel)
}

pub fn snap_playhead(p: f32, marks: &[f32], radius: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    let mut best = p;
    let mut best_d = radius;
    for m in marks.iter().copied() {
        let d = (m - p).abs();
        if d <= best_d { best = m; best_d = d; }
    }
    best
}

fn default_transition_kind() -> String {
    "fade".into()
}

/// A crossfade between two adjacent timeline clips.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Transition {
    /// Index of the clip before the fade.
    pub after: usize,
    pub seconds: f32,
    /// Transition type from the `xfade` catalog (`fade`, `wipe-left`, ...). Unknown names and
    /// old saved timelines without the field fall back to a plain fade.
    #[serde(default = "default_transition_kind")]
    pub kind: String,
}

impl Default for Transition {
    fn default() -> Self {
        Self { after: 0, seconds: 0.0, kind: default_transition_kind() }
    }
}

impl Transition {
    /// The catalog entry for [`kind`](Self::kind); an unknown name is a plain fade.
    pub fn xfade(&self) -> local_llm_media::xfade::Transition {
        local_llm_media::xfade::Transition::from_name(&self.kind).unwrap_or_default()
    }

    /// Friendly catalog name, what the band shows.
    pub fn kind_name(&self) -> &'static str {
        self.xfade().name()
    }
}

/// A text overlay on the editor's text lane: what to draw, its window in seconds on the
/// output timeline, and where in output pixels from the top-left.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TextClip {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub x: i32,
    pub y: i32,
    pub font_size: u32,
    pub color: String,
    pub anim: local_llm_media::text::TextAnim,
}

impl Default for TextClip {
    fn default() -> Self {
        Self {
            text: String::new(),
            start: 0.0,
            end: 3.0,
            x: 40,
            y: 40,
            font_size: 48,
            color: "white".into(),
            anim: local_llm_media::text::TextAnim::Fade,
        }
    }
}

/// Alpha of a text overlay at `progress` (0..1 through its start..end window), mirroring
/// `text::alpha_expr`: a fade in and out over the first and last 15% of the window, while the
/// typewriter stays fully opaque until it has revealed everything.
pub fn text_alpha(anim: local_llm_media::text::TextAnim, progress: f32) -> f32 {
    use local_llm_media::text::TextAnim;
    if !(0.0..=1.0).contains(&progress) {
        return 0.0;
    }
    match anim {
        TextAnim::Fade | TextAnim::SlideLeft => (progress / 0.15).min((1.0 - progress) / 0.15).clamp(0.0, 1.0),
        TextAnim::Typewriter => 1.0,
    }
}

/// Horizontal offset in pixels from the final x at `progress`, mirroring `text::slide_x_expr`:
/// a slide-in starts `distance` to the right and eases to 0 over the first 20% of the window.
pub fn text_offset(anim: local_llm_media::text::TextAnim, progress: f32, distance: f32) -> f32 {
    use local_llm_media::text::TextAnim;
    if !(0.0..=1.0).contains(&progress) {
        return 0.0;
    }
    match anim {
        TextAnim::SlideLeft => distance * (1.0 - (progress / 0.2).clamp(0.0, 1.0)),
        _ => 0.0,
    }
}

/// The transition kind picker after a band click: opens at `pos`, or closes when the band that
/// is already open is clicked again.
pub fn toggle_transition_menu(
    current: Option<(usize, egui::Pos2)>,
    after: usize,
    pos: egui::Pos2,
) -> Option<(usize, egui::Pos2)> {
    match current {
        Some((open, _)) if open == after => None,
        _ => Some((after, pos)),
    }
}

/// The editor project file view of the current timeline. `solo` is a GUI-only monitoring flag and
/// is not part of the project format; the transition list is written in timeline order.
pub fn project_from_timeline(
    clips: &[EditorClip],
    transitions: &[Transition],
    texts: &[TextClip],
) -> local_llm_media::editor::EditorProject {
    let mut fades: Vec<local_llm_media::editor::Transition> = transitions
        .iter()
        .map(|t| local_llm_media::editor::Transition { after: t.after, seconds: t.seconds, kind: t.kind.clone() })
        .collect();
    fades.sort_by_key(|t| t.after);
    fades.dedup_by_key(|t| t.after);
    local_llm_media::editor::EditorProject {
        clips: clips
            .iter()
            .map(|c| local_llm_media::editor::Clip {
                path: c.path.clone().unwrap_or_default(),
                name: c.name.clone(),
                seconds: c.seconds,
                speed: c.speed,
                muted: c.muted,
            })
            .collect(),
        transitions: fades,
        texts: texts
            .iter()
            .map(|t| local_llm_media::editor::Text {
                text: t.text.clone(),
                start: t.start,
                end: t.end,
                x: t.x,
                y: t.y,
                font_size: t.font_size,
                color: t.color.clone(),
                anim: t.anim,
            })
            .collect(),
        ..Default::default()
    }
}

/// The timeline view of a project file. The export log stays in the project; placeholder
/// clips have no path.
pub fn timeline_from_project(project: &local_llm_media::editor::EditorProject) -> (Vec<EditorClip>, Vec<Transition>) {
    let clips = project
        .clips
        .iter()
        .map(|c| EditorClip {
            name: if c.name.is_empty() {
                c.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Clip".into())
            } else {
                c.name.clone()
            },
            seconds: c.seconds,
            speed: c.speed,
            muted: c.muted,
            solo: false,
            path: (!c.path.as_os_str().is_empty()).then(|| c.path.clone()),
        })
        .collect();
    let transitions = project.transitions.iter().map(|t| Transition { after: t.after, seconds: t.seconds, kind: t.kind.clone() }).collect();
    (clips, transitions)
}

/// The text lane view of a project file's overlays.
pub fn texts_from_project(project: &local_llm_media::editor::EditorProject) -> Vec<TextClip> {
    project
        .texts
        .iter()
        .map(|t| TextClip {
            text: t.text.clone(),
            start: t.start,
            end: t.end,
            x: t.x,
            y: t.y,
            font_size: t.font_size,
            color: t.color.clone(),
            anim: t.anim,
        })
        .collect()
}

/// One step of the spring behind a crossfade handle: it chases `target`, clamped to
/// `[0, max]` (half of the shorter neighbouring clip), and returns the new length and velocity.
pub fn crossfade_handle_step(seconds: f32, vel: f32, target: f32, max: f32, dt: f32) -> (f32, f32) {
    let max = max.max(0.0);
    if max <= 0.0 {
        return (0.0, 0.0);
    }
    // `spring_step` works on [0, 1]: normalize by the limit so the whole fade range is usable
    // (a 5 s clip pair allows 2.5 s, not just 1 s) and a zero limit can never divide.
    let (p, v) = spring_step(seconds / max, vel / max, target.clamp(0.0, max) / max, dt);
    ((p * max).clamp(0.0, max), v * max)
}

/// The crossfade handle after `frame` frames of the animated demo: the handle spring from
/// `start` toward `target`, stepped with a fixed frame time so a sequence is reproducible.
pub fn crossfade_demo_pos(frame: usize, start: f32, target: f32, max: f32) -> (f32, f32) {
    let mut p = start;
    let mut v = 0.0;
    for _ in 0..frame {
        (p, v) = crossfade_handle_step(p, v, target, max, DEMO_FRAME_DT);
    }
    (p, v)
}

/// The longest crossfade the two clips around `after` allow: half of the shorter one.
pub fn crossfade_max(clips: &[EditorClip], after: usize) -> f32 {
    match (clips.get(after), clips.get(after + 1)) {
        (Some(a), Some(b)) => a.seconds.max(0.5).min(b.seconds.max(0.5)) * 0.5,
        _ => 0.0,
    }
}

/// Index of the nearest crossfade handle to `x` when it lies within `radius` pixels.
pub fn crossfade_handle_at(centres: &[f32], x: f32, radius: f32) -> Option<usize> {
    centres
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let d = (c - x).abs();
            (d <= radius).then_some((i, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Crossfade length a horizontal drag asks for: the length at the grab plus the pointer
/// distance converted to seconds, snapped to the frame grid and clamped to `[0, max]`.
pub fn crossfade_drag_seconds(start: f32, dx: f32, width: f32, total: f32, max: f32, fps: f32, snap: bool) -> f32 {
    let max = max.max(0.0);
    if width <= 0.0 || total <= 0.0 {
        return start.clamp(0.0, max);
    }
    let raw = (start + dx / width * total).clamp(0.0, max);
    if snap { quantize_to_frame(raw, fps).min(max) } else { raw }
}

/// Drops transitions that no longer sit between two clips (a removed clip, a zero length)
/// and keeps at most one per boundary, in timeline order.
pub fn prune_transitions(transitions: &mut Vec<Transition>, clip_count: usize) {
    transitions.retain(|t| t.after + 1 < clip_count && t.seconds > 0.0);
    transitions.sort_by_key(|t| t.after);
    transitions.dedup_by_key(|t| t.after);
}

/// Offsets of the `xfade` chain for clips of the given lengths, crossfading by `seconds`:
/// each fade starts `seconds` before the end of the material so far, so the sequence shrinks
/// like [`timeline_spans`] says it does.
pub fn xfade_offsets(durations: &[f32], seconds: f32) -> Vec<f32> {
    let mut offsets = Vec::new();
    if durations.len() < 2 || seconds <= 0.0 {
        return offsets;
    }
    let mut total = durations[0].max(0.5);
    for d in &durations[1..] {
        offsets.push((total - seconds).max(0.0));
        total += d.max(0.5) - seconds;
    }
    offsets
}

/// The `xfade` video chain for clips of the given lengths, ending in `[v]`.
pub fn xfade_chain(durations: &[f32], seconds: f32) -> Option<String> {
    let offsets = xfade_offsets(durations, seconds);
    if offsets.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    let mut prev = "[v0]".to_string();
    for (i, offset) in offsets.iter().enumerate() {
        let out = if i + 1 == offsets.len() { "[v]".to_string() } else { format!("[vx{}]", i + 1) };
        parts.push(format!("{prev}[v{}]xfade=transition=fade:duration={seconds}:offset={offset}{out}", i + 1));
        prev = out;
    }
    Some(parts.join(";"))
}

/// Start offset and length of every clip once the crossfades overlap them, plus the total
/// duration. A fade is clamped to half of both neighbouring clips, so it can never swallow one.
pub fn timeline_spans(clips: &[EditorClip], transitions: &[Transition]) -> (Vec<(f32, f32)>, f32) {
    let mut spans = Vec::with_capacity(clips.len());
    let mut start = 0.0f32;
    for (i, c) in clips.iter().enumerate() {
        let len = c.seconds.max(0.5);
        spans.push((start, len));
        start += len;
        if let Some(t) = transitions.iter().find(|t| t.after == i) {
            start -= t.seconds.max(0.0).min(crossfade_max(clips, i));
        }
    }
    (spans, start)
}

/// Max width of the monitor's proxy frames: small when the preview proxy preference is on.
pub fn proxy_max_width(preview_proxy: bool) -> u32 {
    if preview_proxy { 480 } else { 0 }
}

/// Where in the selected clip the playhead is, in seconds: the fraction of the whole timeline
/// mapped into the clip that starts at `clip_start` and lasts `clip_seconds`.
pub fn frame_time(playhead: f32, total: f32, clip_start: f32, clip_seconds: f32) -> f64 {
    if total <= 0.0 || clip_seconds <= 0.0 {
        return 0.0;
    }
    let at = (playhead.clamp(0.0, 1.0) * total - clip_start).clamp(0.0, clip_seconds);
    at as f64
}

/// Advances the playhead fraction in real time: `dt` seconds at `rate` over a `total`-second
/// timeline, so playback takes as long as the sequence no matter the frame rate.
pub fn advance_playhead(playhead: f32, dt: f32, rate: f32, total: f32) -> f32 {
    if total <= 0.0 {
        return playhead;
    }
    (playhead + dt * rate.clamp(0.25, 4.0) / total).min(1.0)
}

/// Assistant plan for the current timeline: a step per clip, the audio balance when
/// mute/solo is used, captions for long cuts, crossfades between clips and the export.
pub fn plan_from_timeline(clips: &[EditorClip], total_seconds: f32) -> Vec<String> {
    let mut plan: Vec<String> = clips
        .iter()
        .map(|c| {
            if c.path.is_some() {
                format!("Trim {}", c.name)
            } else {
                format!("Replace placeholder {}", c.name)
            }
        })
        .collect();
    if clips.iter().any(|c| c.muted || c.solo) {
        plan.push("Balance audio (mute/solo)".into());
    }
    if clips.len() > 1 {
        plan.push("Crossfade the joins".into());
    }
    if total_seconds > 60.0 {
        plan.push("Captions + chapters".into());
    }
    plan.push("Export master + social".into());
    plan
}

/// The output folder to open when a run ends: only after success, and only when the
/// `auto_open_output` preference is on.
pub fn output_to_open(auto_open: bool, state: &jobs::State, out_dir: &std::path::Path) -> Option<PathBuf> {
    (auto_open && matches!(state, jobs::State::Finished(0))).then(|| out_dir.to_path_buf())
}

/// Arguments for the timeline export: every clip file in order, re-encoded, into `out`.
///
/// Limitation: `local-llm-tools merge` takes one crossfade length for every join and always
/// renders a plain fade, so only the first transition's seconds are exported. Per-gap lengths
/// and transition kinds (wipe, slide, circle, zoom) live in the editor project and the GUI band.
pub fn timeline_export_args(clips: &[PathBuf], out: &std::path::Path, crossfade: f32) -> Vec<String> {
    let mut args = Vec::new();
    for c in clips {
        args.push("--input".to_string());
        args.push(c.display().to_string());
    }
    args.push("--reencode".to_string());
    if crossfade > 0.0 {
        args.push("--crossfade".to_string());
        args.push(format!("{crossfade}"));
    }
    args.push("--out".to_string());
    args.push(out.display().to_string());
    args
}

const MAX_RECENT: usize = 20;

pub fn mmss(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub fn or_default(value: &str, default: &str) -> String {
    if value.trim().is_empty() { default.to_owned() } else { value.trim().to_owned() }
}

/// Free OpenRouter vision model the flows fall back to (same default as `common/llm.py`). OpenRouter
/// retires free ids every few weeks and answers a dead one with 400, so this is kept current.
pub const DEFAULT_OPENROUTER_MODEL: &str = "nvidia/nemotron-3.5-super-vl:free";

pub fn status_text(s: &Status) -> (icons::Icon, String, Color32) {
    match s {
        Status::Present(_) => (icons::CHECK_CIRCLE, "on disk".into(), green()),
        Status::SizeDiffers { size, .. } => (icons::ALERT, format!("on disk, {} (size differs)", crate::sys::human(*size)), amber()),
        Status::Linkable(p) => (
            icons::LINK_VARIANT,
            format!("same file found ({}) - linked, no download", p.file_name().unwrap_or_default().to_string_lossy()),
            amber(),
        ),
        Status::Missing { partial: 0 } => (icons::CIRCLE_OUTLINE, "not downloaded".into(), red()),
        Status::Missing { partial } => (icons::CIRCLE_OUTLINE, format!("partly downloaded ({})", crate::sys::human(*partial)), red()),
        Status::Manual => (icons::ALERT_CIRCLE, "no public download - copy it in by hand".into(), red()),
        Status::Unknown => (icons::TIMER_SAND, "checking...".into(), Color32::GRAY),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.tick();
        // The tutorial spotlight resolves targets recorded during this frame.
        self.nav_rects.clear();
        self.tutorial_rects.clear();
        self.drive_shot_seq(ui.ctx());
        self.pump_queue();
        self.anim.tick_and_paint(ui.ctx());
        self.taskbar.set(self.taskbar_progress());
        self.tray.set_tip(self.llama_tip());
        self.tray.set_router(&self.llama_config().0);

        if ui.ctx().input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.running.is_some() || !self.queue.is_empty() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.confirm_quit = true;
            } else {
                self.allow_close = true;
            }
        }

        let dropped: Vec<PathBuf> = ui.ctx().input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());

        if self.repo.is_none() {
            if let Some(dir) = dropped.iter().find(|p| p.is_dir()).cloned() {
                self.open_workspace_dir(dir);
                return;
            }
            egui::CentralPanel::default().show(ui, |ui| self.setup_screen(ui));
            return;
        }

        if !dropped.is_empty()
            && let Page::Flow(id) = self.cfg.page
        {
            self.cfg.forms.get_mut(id).drop_files(dropped);
        }

        let top = egui::Frame::new()
            .fill(theme::chrome())
            .inner_margin(egui::Margin::symmetric(16, 7))
            .stroke(egui::Stroke::new(1.0, theme::border()));
        egui::Panel::top("top").frame(top).show(ui, |ui| self.top_bar(ui));
        let side = egui::Frame::new().fill(theme::chrome()).inner_margin(egui::Margin::symmetric(10, 12));
        egui::Panel::left("nav").resizable(false).exact_size(230.0).frame(side).show(ui, |ui| self.nav(ui));
        let page = egui::Frame::new().fill(theme::bg()).inner_margin(egui::Margin::symmetric(22, 16));
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            match self.cfg.page {
                Page::Home => self.home_page(ui),
                Page::Studio => self.studio_page(ui),
                Page::EditorSuite => self.editor_suite_screen(ui),
                Page::Preferences => self.preferences_page(ui),
                Page::Docs => self.docs_page(ui),
                Page::Tour => self.tutorial_page(ui),
                Page::Flow(id) => self.flow_page(ui, id),
                Page::Queue => self.queue_page(ui),
                Page::Coding => self.coding_page(ui),
                Page::Models => self.models_page(ui),
                Page::Settings => self.settings_page(ui),
            }
        });
        {
            let ctx = ui.ctx().clone();
            self.notice_ui(&ctx);
        }
        // The coach marks sit above the page but under dialogs.
        self.tutorial_overlay(ui.ctx());
        if let Some(id) = self.prompt {
            let ctx = ui.ctx().clone();
            self.setup_dialog(&ctx, id);
        }
        if self.confirm_cancel.is_some() {
            let ctx = ui.ctx().clone();
            self.confirm_cancel_dialog(&ctx);
        }
        if self.confirm_delete_model.is_some() {
            let ctx = ui.ctx().clone();
            self.confirm_delete_model_dialog(&ctx);
        }
        if self.confirm_delete_storage.is_some() {
            let ctx = ui.ctx().clone();
            self.confirm_delete_storage_dialog(&ctx);
        }
        if self.confirm_quit {
            let ctx = ui.ctx().clone();
            self.confirm_quit_dialog(&ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_config();
    }
}
