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
use crate::ui::{self, amber, green};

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
        Ok(marker)
    }

    fn open_workspace_dir(&mut self, dir: std::path::PathBuf) {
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

    /// First start: pick or create a workspace.
    pub(super) fn setup_screen(&mut self, ui: &mut egui::Ui) {
        use crate::theme;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(28.0);
            let width = ui.available_width().min(760.0);
            let margin = ((ui.available_width() - width) / 2.0).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_max_width(width);
                    ui.label(RichText::new("local-llm").size(30.0).strong().color(theme::text()));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Video editing suite workspace").size(15.0).color(theme::muted()));
                    ui.label(RichText::new("Pick an empty folder, a folder with a .workspace file, or an existing local-llm repo.").small().color(theme::muted()));
                    ui.add_space(16.0);
                    ui::card(ui, |ui| {
                        ui::card_title(ui, icons::FOLDER_OPEN, "Choose workspace", Some("simple and explicit"));
                        ui.horizontal_wrapped(|ui| {
                            if ui::button(ui, icons::FOLDER_OPEN, "Open workspace folder").clicked()
                                && let Some(dir) = rfd::FileDialog::new().set_title("Open workspace folder").pick_folder() {
                                    self.open_workspace_dir(dir);
                                }
                            if ui::button(ui, icons::FOLDER_PLUS, "Create new workspace").clicked()
                                && let Some(parent) = rfd::FileDialog::new().set_title("Choose where to create the workspace").pick_folder() {
                                    let name = "local-llm-workspace";
                                    let mut dir = parent.join(name);
                                    let mut n = 2;
                                    while dir.exists() { dir = parent.join(format!("{name}-{n}")); n += 1; }
                                    if let Err(e) = std::fs::create_dir_all(&dir) { self.notify(format!("Could not create workspace: {e}"), true); }
                                    else { self.open_workspace_dir(dir); }
                                }
                            if ui::button(ui, icons::DOWNLOAD, "Clone local-llm repo").clicked()
                                && let Some(parent) = rfd::FileDialog::new().set_title("Folder to clone local-llm into").pick_folder() {
                                    let target = parent.join("local-llm");
                                    let mut cmd = Command::new("git");
                                    cmd.args(["clone", REPO_URL]).arg(&target);
                                    sys::new_console(&mut cmd);
                                    match self.launched.spawn("git-clone", &mut cmd, std::time::Duration::ZERO) {
                                        Ok(_) => { self.cfg.repo = Some(target.clone()); self.notify(format!("Cloning into {}. Open it after clone finishes.", target.display()), false); }
                                        Err(e) => self.notify(format!("git not found ({e}) - install Git for Windows"), true),
                                    }
                                }
                        });
                    });
                    ui.add_space(12.0);
                    ui::card(ui, |ui| {
                        ui::card_title(ui, icons::HISTORY, "Recent workspaces", Some("click to open"));
                        let recents = self.cfg.recent_workspaces.clone();
                        if recents.is_empty() {
                            ui.label(RichText::new("No recent workspaces yet.").small().weak());
                        } else {
                            let mut open = None;
                            let mut remove = None;
                            for p in &recents {
                                let path = std::path::PathBuf::from(p);
                                let exists = path.exists();
                                let marker = Self::workspace_marker(&path).is_some();
                                let repo = paths::is_repo(&path);
                                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        let label = if repo { "Repo" } else if marker { "Workspace" } else { "Folder" };
                                        ui.label(RichText::new(label).small().color(theme::muted()));
                                        if !exists { ui.label(RichText::new("missing").small().color(amber())); }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.small_button("Remove").clicked() { remove = Some(p.clone()); }
                                            if ui.add_enabled(exists, egui::Button::new("Open")).clicked() { open = Some(path.clone()); }
                                        });
                                    });
                                    ui.label(RichText::new(p).small());
                                });
                                ui.add_space(4.0);
                            }
                            if let Some(p) = open { self.open_workspace_dir(p); }
                            if let Some(p) = remove { self.cfg.recent_workspaces.retain(|x| x != &p); self.save_config(); }
                        }
                    });
                    ui.add_space(10.0);
                    self.notice_ui(ui.ctx());
                });
            });
        });
    }
}
