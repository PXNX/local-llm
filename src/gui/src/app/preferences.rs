use eframe::egui::{self, RichText};

use super::App;
use crate::config::Workspace;
use crate::icons;
use crate::ui::{self, amber, green};

impl App {
    pub(super) fn preferences_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui::page_header(ui, icons::COG, "Preferences & Setup", "Manage workspaces, defaults, AI/provider setup, and app behavior.");
            self.workspace_manager(ui);
            ui.add_space(8.0);
            self.preferences_form(ui);
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::TOOLS, "Setup & maintenance", Some("install / repair / diagnostics"));
                ui.horizontal_wrapped(|ui| {
                    if ui::button(ui, icons::DOWNLOAD, "Run setup").clicked() { self.run_setup_bat(); }
                    if ui::button(ui, icons::FOLDER_OPEN, "Open app data folder").clicked() {
                        if let Some(dir) = std::env::var_os("APPDATA").map(|d| std::path::PathBuf::from(d).join("local-llm-gui")) { let _ = std::fs::create_dir_all(&dir); crate::sys::open(&dir); }
                    }
                    if ui::button(ui, icons::REFRESH, "Rescan models").clicked() { if let Some(r)=&self.repo { r.models.rescan(); r.models.scan_storage(); } }
                });
                ui.label(RichText::new("Advanced provider/model/runtime settings remain in Settings.").small().weak());
            });
        });
    }

    fn workspace_manager(&mut self, ui: &mut egui::Ui) {
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::FOLDER_COG, "Workspaces", Some("each workspace has its own folder and settings"));
            let mut remove = None;
            let mut activate = None;
            for (i, w) in self.cfg.workspaces.clone().iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    let active = self.cfg.active_workspace == w.name;
                    ui.label(RichText::new(&w.name).strong().color(if active { green() } else { ui.visuals().text_color() }));
                    ui.label(RichText::new(&w.path).small().weak());
                    if !active && ui.small_button("Activate").clicked() { activate = Some(w.clone()); }
                    if ui.small_button("Open").clicked() { crate::sys::open(std::path::Path::new(&w.path)); }
                    if ui.small_button("Remove").clicked() { remove = Some(i); }
                });
            }
            if let Some(w) = activate {
                self.cfg.active_workspace = w.name.clone();
                let p = std::path::PathBuf::from(&w.path);
                self.save_config();
                if p.exists() { self.open_repo(p); }
            }
            if let Some(i) = remove { if i < self.cfg.workspaces.len() { self.cfg.workspaces.remove(i); self.save_config(); } }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(RichText::new("Add current folder as workspace").small().strong());
            let root = self.repo.as_ref().map(|r| r.paths.root.clone());
            if let Some(root) = root {
                let name = root.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string();
                if ui::button(ui, icons::PLUS, &format!("Save workspace '{name}'")).clicked() {
                    let path = root.display().to_string();
                    if !self.cfg.workspaces.iter().any(|w| w.path == path) {
                        self.cfg.workspaces.push(Workspace { name: name.clone(), path: path.clone(), assets_dir: root.join("workflows").display().to_string(), exports_dir: root.join("editor").join("out").display().to_string(), notes: String::new() });
                    }
                    self.cfg.active_workspace = name;
                    self.cfg.recent_workspaces.retain(|p| p != &path);
                    self.cfg.recent_workspaces.insert(0, path);
                    self.notify("Workspace saved.".to_string(), false); self.save_config();
                }
            } else {
                ui.colored_label(amber(), "Open a folder first to save it as a workspace.");
            }

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui::button(ui, icons::FOLDER_OPEN, "Add workspace folder...").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().set_title("Choose workspace folder").pick_folder() {
                        let name = dir.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string();
                        let path = dir.display().to_string();
                        if !self.cfg.workspaces.iter().any(|w| w.path == path) {
                            self.cfg.workspaces.push(Workspace { name: name.clone(), path: path.clone(), assets_dir: dir.join("workflows").display().to_string(), exports_dir: dir.join("editor").join("out").display().to_string(), notes: String::new() });
                        }
                        self.cfg.active_workspace = name;
                        self.save_config();
                        self.open_repo(dir);
                    }
                }
                if ui::button(ui, icons::FOLDER_PLUS, "Create new workspace...").clicked() {
                    if let Some(parent) = rfd::FileDialog::new().set_title("Choose where to create the workspace").pick_folder() {
                        let name = "video-workspace";
                        let mut dir = parent.join(name);
                        let mut n=2; while dir.exists(){ dir = parent.join(format!("{name}-{n}")); n+=1; }
                        if std::fs::create_dir_all(&dir).is_ok() {
                            let _ = std::fs::write(dir.join(format!("{}.workspace", dir.file_name().and_then(|x|x.to_str()).unwrap_or("workspace"))), "local-llm workspace\n");
                            let name = dir.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string();
                            let path = dir.display().to_string();
                            self.cfg.workspaces.push(Workspace { name: name.clone(), path: path.clone(), assets_dir: dir.join("assets").display().to_string(), exports_dir: dir.join("exports").display().to_string(), notes: String::new() });
                            self.cfg.active_workspace = name;
                            let _ = std::fs::create_dir_all(dir.join("assets"));
                            let _ = std::fs::create_dir_all(dir.join("exports"));
                            self.open_repo(dir);
                        }
                    }
                }
            });
        });
    }

    fn preferences_form(&mut self, ui: &mut egui::Ui) {
        let mut p = self.cfg.preferences.clone();
        let mut changed = false;
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::TUNE, "Preferences", Some("defaults for editor and workflows"));
            egui::Grid::new("prefs-grid").num_columns(2).spacing([10.0,6.0]).show(ui, |ui| {
                ui.label("Default import folder"); changed |= ui.text_edit_singleline(&mut p.default_import_dir).changed(); ui.end_row();
                ui.label("Default export folder"); changed |= ui.text_edit_singleline(&mut p.default_export_dir).changed(); ui.end_row();
            });
            changed |= ui.checkbox(&mut p.autosave_projects, "Autosave project/workspace settings").changed();
            changed |= ui.checkbox(&mut p.auto_open_output, "Auto-open output folder after successful run").changed();
            changed |= ui.checkbox(&mut p.hw_accel, "Prefer hardware acceleration when available").changed();
            changed |= ui.checkbox(&mut p.preview_proxy, "Use proxy previews for heavy media").changed();
            changed |= ui.checkbox(&mut p.show_advanced_flows, "Show advanced workflows by default in Studio").changed();
            if changed { self.cfg.preferences = p; self.save_config(); }
        });
    }
}
