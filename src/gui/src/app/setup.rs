use std::process::Command;

use eframe::egui::{self, RichText};

use super::{App, status_text};
use crate::envfile;
use crate::flows::{FlowId, Provider};
use crate::icons;
use crate::models::Dl;
use crate::models::Task;
use crate::paths;
use crate::sys;
use crate::ui::{self, accent, amber, green};

pub const REPO_WEB: &str = "https://github.com/PXNX/local-llm";
pub const REPO_URL: &str = const_format::concatcp!(REPO_WEB, ".git");
pub const RELEASES_URL: &str = const_format::concatcp!(REPO_WEB, "/releases");
/// GUI version from gui/Cargo.toml (release.bat bumps it, the release tag is v<VERSION>)
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

impl App {
    /// Dialog listing what a flow still lacks: env vars to type in and models to download.
    pub(super) fn setup_dialog(&mut self, ctx: &egui::Context, id: FlowId) {
        let needs = self.needs(id);
        let (env, models) = self.missing(&needs);
        let title = self.cfg.forms.get(id).title();
        let mut close = false;
        let mut run = false;
        let modal = egui::Modal::new(egui::Id::unique("setup")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.heading(format!("Set up {title}"));
            if env.is_empty() && models.is_empty() {
                ui::status(ui, icons::CHECK_CIRCLE, green(), "Everything this flow needs is ready.");
            }

            if !env.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new("Settings (saved to .env, never committed)").strong());
                egui::Grid::new("env").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    for key in &env {
                        let var = envfile::var(key);
                        ui.label(var.map_or(*key, |v| v.label));
                        ui.vertical(|ui| {
                            let value = self.env_edit.entry(key).or_default();
                            ui.add(
                                egui::TextEdit::singleline(value)
                                    .password(var.is_some_and(|v| v.secret))
                                    .desired_width(320.0)
                                    .hint_text(*key),
                            );
                            if let Some(v) = var {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(v.help).small().weak());
                                    if !v.url.is_empty() {
                                        ui.hyperlink_to(RichText::new("get it").small(), v.url);
                                    }
                                });
                            }
                        });
                        ui.end_row();
                    }
                });
                if env.contains(&"OPENROUTER_API_KEY") && ui.link("or use the local Ollama model instead of OpenRouter").clicked() {
                    self.save_env(&[("LLM_PROVIDER", Provider::Ollama.env_value().into())]);
                }
            }

            if !models.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new("Models").strong());
                let r = self.repo.as_ref().expect("repo");
                let bytes = r.models.missing_bytes(&models);
                egui::Grid::new("models").num_columns(3).spacing([10.0, 4.0]).striped(true).show(ui, |ui| {
                    for m in &models {
                        let name = r.models.comfy_model(m).map_or_else(|| m.trim_start_matches("ollama:").to_owned(), |c| c.file.clone());
                        ui.label(name);
                        ui.label(r.models.size_of(m).map(sys::human).unwrap_or_else(|| "?".into()));
                        match r.models.download(m) {
                            Some(Dl::Queued) => {
                                ui.label("queued");
                            }
                            Some(Dl::Running { done, total, .. }) => {
                                let frac = total.map(|t| done as f32 / t.max(1) as f32);
                                ui::progress(ui, frac, 160.0, "", ui::accent());
                            }
                            Some(Dl::Failed(e)) => {
                                ui.colored_label(amber(), e.clone()).on_hover_text(e);
                            }
                            None => {
                                let (icon, text, color) = status_text(&r.models.status(m));
                                ui::status(ui, icon, color, text);
                            }
                        }
                        ui.end_row();
                    }
                });
                let target = r.models.target_root().unwrap_or_default();
                let free = sys::free_space(&target);
                ui.label(
                    RichText::new(format!(
                        "{} to download into {}{}",
                        sys::human(bytes),
                        target.display(),
                        free.map(|f| format!(" ({} free)", sys::human(f))).unwrap_or_default()
                    ))
                    .small()
                    .weak(),
                );
                if free.is_some_and(|f| f < bytes) {
                    ui.colored_label(amber(), "Not enough free space - choose another models folder in Settings.");
                }
                if r.models.needs_token(&models) && !r.env.is_set("HF_TOKEN") {
                    ui.horizontal(|ui| {
                        ui.label("Hugging Face token (gated model):");
                        let value = self.env_edit.entry("HF_TOKEN").or_default();
                        ui.add(egui::TextEdit::singleline(value).password(true).desired_width(240.0));
                        ui.hyperlink_to("get it", "https://huggingface.co/settings/tokens");
                    });
                }
                let r = self.repo.as_ref().expect("repo");
                if ui::button(ui, icons::DOWNLOAD, &format!("Download missing ({})", sys::human(bytes))).clicked() {
                    for m in &models {
                        r.models.enqueue(m, Task::Download);
                    }
                }
            }

            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                let typed = self.env_edit.iter().any(|(_, v)| !v.trim().is_empty());
                if ui::button_enabled(ui, typed, icons::CHECK_CIRCLE, "Save").clicked() {
                    self.save_typed_env();
                }
                if ui::primary(ui, env.is_empty() && models.is_empty(), icons::PLAY, "Run now").clicked() {
                    run = true;
                }
                if ui.button("Later").clicked() {
                    close = true;
                }
            });
            if self.repo.as_ref().is_some_and(|r| r.models.busy()) {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            }
        });
        if modal.should_close() {
            close = true;
        }
        if run {
            self.prompt = None;
            self.enqueue(id, false);
        } else if close {
            self.prompt = None;
        }
    }

    /// Writes the non-empty values typed into env fields to .env.
    pub(super) fn save_typed_env(&mut self) {
        let typed: Vec<(&'static str, String)> = self.env_edit.drain().filter(|(_, v)| !v.trim().is_empty()).collect();
        self.save_env(&typed);
    }

    pub(super) fn save_env(&mut self, values: &[(&str, String)]) {
        let Some(r) = &mut self.repo else { return };
        for (k, v) in values {
            r.env.set(k, v);
        }
        match r.env.save() {
            Ok(()) => self.notify("Saved to .env", false),
            Err(e) => self.notify(format!("Could not write .env: {e}"), true),
        }
        self.configure_models();
    }

    fn workspace_marker(dir: &std::path::Path) -> Option<std::path::PathBuf> {
        std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().and_then(|x| x.to_str()) == Some("workspace"))
    }

    fn init_workspace(dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
        if let Some(m) = Self::workspace_marker(dir) { return Ok(m); }
        let empty = std::fs::read_dir(dir).map_err(|e| e.to_string())?.next().is_none();
        if !empty && !paths::is_repo(dir) {
            return Err("Choose an empty folder for a new workspace, or a folder containing a .workspace file.".into());
        }
        if paths::is_repo(dir) {
            let name = dir.file_name().and_then(|x| x.to_str()).unwrap_or("workspace");
            let marker = dir.join(format!("{name}.workspace"));
            if !marker.exists() { std::fs::write(&marker, "local-llm workspace\n").map_err(|e| e.to_string())?; }
            return Ok(marker);
        }
        let name = dir.file_name().and_then(|x| x.to_str()).filter(|s| !s.trim().is_empty()).unwrap_or("workspace");
        let marker = dir.join(format!("{name}.workspace"));
        std::fs::write(&marker, "local-llm workspace\n").map_err(|e| e.to_string())?;
        // Every workspace carries its own settings file.
        crate::config::WorkspaceSettings::load(dir).save(dir).map_err(|e| e.to_string())?;
        Ok(marker)
    }

    pub(super) fn open_workspace_dir(&mut self, dir: std::path::PathBuf) {
        if paths::is_repo(&dir) || Self::workspace_marker(&dir).is_some() {
            if Self::workspace_marker(&dir).is_none() {
                let _ = Self::init_workspace(&dir);
            }
            self.open_repo(dir);
            return;
        }
        let empty = std::fs::read_dir(&dir).ok().and_then(|mut d| d.next()).is_none();
        if empty {
            match Self::init_workspace(&dir) {
                Ok(_) => { self.notify(format!("Created workspace in {}", dir.display()), false); self.open_repo(dir); }
                Err(e) => self.notify(e, true),
            }
        } else {
            self.notify(format!("{} is not a workspace. Use an empty folder or a folder with a .workspace file.", dir.display()), true);
        }
    }

    /// First start: pick or create a workspace, studio splash style.
    pub(super) fn setup_screen(&mut self, ui: &mut egui::Ui) {
        use crate::theme;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let width = (ui.available_width() - 40.0).clamp(360.0, 1040.0);
            let pad = ((ui.available_width() - width) / 2.0).max(0.0);
            ui.add_space(36.0);
            ui.horizontal_top(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(width);

                    // Hero: brand, what this is, version.
                    ui.horizontal(|ui| {
                        ui.add(icons::MOVIE_OPEN_PLAY.image(40.0, accent()));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("local-llm studio").size(30.0).strong().color(theme::text()));
                            ui.label(RichText::new("A local video editing suite with AI tools built in.").size(14.0).color(theme::muted()));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("v{}", VERSION)).small().color(theme::muted()));
                        });
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new("Every workspace is just a folder: an empty one becomes a new workspace, a folder with a .workspace file opens as-is, and an existing local-llm repo works too.").small().color(theme::muted()));
                    ui.add_space(18.0);

                    let gap = 14.0;
                    let left_w = ((width - gap) * 0.54).floor();
                    let right_w = width - gap - left_w;
                    ui.horizontal_top(|ui| {
                        // Start actions.
                        ui.vertical(|ui| {
                            ui.set_width(left_w);
                            ui::card(ui, |ui| {
                                ui::card_title(ui, icons::FOLDER_OPEN, "Start", Some("pick one"));
                                let mut open_pick = false;
                                let mut create_pick = false;
                                let mut clone_pick = false;
                                if action_row(ui, icons::FOLDER_OPEN, "Open workspace folder", "Use a folder with a .workspace file, an empty folder or a local-llm repo.", "Open", accent()) {
                                    open_pick = true;
                                }
                                if action_row(ui, icons::FOLDER_PLUS, "Create new workspace", "Pick where it should live; the folder and its .workspace file are created for you.", "Create", green()) {
                                    create_pick = true;
                                }
                                if action_row(ui, icons::DOWNLOAD, "Clone local-llm repo", "Get the full repo with all workflows and the studio, then open it.", "Clone", amber()) {
                                    clone_pick = true;
                                }
                                if open_pick
                                    && let Some(dir) = rfd::FileDialog::new().set_title("Open workspace folder").pick_folder() {
                                    self.open_workspace_dir(dir);
                                }
                                if create_pick
                                    && let Some(parent) = rfd::FileDialog::new().set_title("Choose where to create the workspace").pick_folder() {
                                    let name = "local-llm-workspace";
                                    let mut dir = parent.join(name);
                                    let mut n = 2;
                                    while dir.exists() { dir = parent.join(format!("{name}-{n}")); n += 1; }
                                    if let Err(e) = std::fs::create_dir_all(&dir) {
                                        self.notify(format!("Could not create workspace: {e}"), true);
                                    } else {
                                        self.open_workspace_dir(dir);
                                    }
                                }
                                if clone_pick
                                    && let Some(parent) = rfd::FileDialog::new().set_title("Folder to clone local-llm into").pick_folder() {
                                    let target = parent.join("local-llm");
                                    let mut cmd = Command::new("git");
                                    cmd.args(["clone", REPO_URL]).arg(&target);
                                    sys::new_console(&mut cmd);
                                    match self.launched.spawn("git-clone", &mut cmd, std::time::Duration::ZERO) {
                                        Ok(_) => {
                                            self.cfg.repo = Some(target.clone());
                                            self.notify(format!("Cloning into {}. Open it after the clone finishes.", target.display()), false);
                                        }
                                        Err(e) => self.notify(format!("git not found ({e}) - install Git for Windows"), true),
                                    }
                                }
                                ui.add_space(6.0);
                                ui.label(RichText::new("Tip: you can also drop a folder onto this window.").small().color(theme::muted()));
                            });
                        });
                        ui.add_space(gap);
                        // Recent workspaces.
                        ui.vertical(|ui| {
                            ui.set_width(right_w);
                            ui::card(ui, |ui| {
                                ui::card_title(ui, icons::HISTORY, "Recent workspaces", Some("click to open"));
                                let recents = self.cfg.recent_workspaces.clone();
                                if recents.is_empty() {
                                    ui.add_space(6.0);
                                    ui.label(RichText::new("Nothing here yet — open or create a workspace on the left.").small().color(theme::muted()));
                                    return;
                                }
                                let mut open = None;
                                let mut remove = None;
                                for p in &recents {
                                    let path = std::path::PathBuf::from(p);
                                    let exists = path.exists();
                                    let marker = Self::workspace_marker(&path).is_some();
                                    let repo = paths::is_repo(&path);
                                    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or(p).to_string();
                                    let kind = if !exists { "missing" } else if repo { "local-llm repo" } else if marker { "workspace" } else { "folder" };
                                    let kind_color = if exists { theme::muted() } else { amber() };
                                    ui.horizontal(|ui| {
                                        ui.add(icons::FOLDER_OPEN.image(18.0, if exists { accent() } else { theme::muted() }));
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(name).strong());
                                                ui.label(RichText::new(kind).small().color(kind_color));
                                            });
                                            ui.add(egui::Label::new(RichText::new(p).small().color(theme::muted())).truncate());
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.small_button("Remove").clicked() { remove = Some(p.clone()); }
                                            if ui.add_enabled(exists, egui::Button::new("Open")).clicked() { open = Some(path.clone()); }
                                        });
                                    });
                                    ui.add_space(2.0);
                                    ui.separator();
                                }
                                if let Some(p) = open { self.open_workspace_dir(p); }
                                if let Some(p) = remove {
                                    self.cfg.recent_workspaces.retain(|x| x != &p);
                                    self.save_config();
                                }
                            });
                        });
                    });

                    ui.add_space(14.0);
                    ui::card(ui, |ui| {
                        ui::card_title(ui, icons::CHECK_CIRCLE, "How it works", None);
                        ui.columns(3, |cols| {
                            for (col, (step, text)) in cols.iter_mut().zip([
                                ("1 · Pick a folder", "An empty folder becomes a new workspace; the marker file is created for you."),
                                ("2 · Bring your media", "Import clips, audio and images into the workspace's assets folder."),
                                ("3 · Edit and export", "Timeline, AI tools and the export queue live in the studio."),
                            ]) {
                                col.label(RichText::new(step).strong());
                                col.label(RichText::new(text).small().color(theme::muted()));
                            }
                        });
                    });

                    ui.add_space(10.0);
                    self.notice_ui(ui.ctx());
                });
            });
        });
    }
}

/// One action in the start card: icon, title, description and a button on the right.
fn action_row(ui: &mut egui::Ui, icon: crate::icons::Icon, title: &str, desc: &str, button: &str, color: egui::Color32) -> bool {
    use crate::theme;
    let mut clicked = false;
    egui::Frame::new()
        .fill(theme::surface_high())
        .stroke(egui::Stroke::new(1.0, theme::border()))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add(icon.image(20.0, color));
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).strong());
                    ui.label(RichText::new(desc).small().color(theme::muted()));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    clicked = ui::button(ui, icon, button).clicked();
                });
            });
        });
    ui.add_space(6.0);
    clicked
}
