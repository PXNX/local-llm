use std::path::PathBuf;

use eframe::egui::{self, RichText};

use super::App;
use crate::config::WorkspaceSettings;
use crate::icons;
use crate::theme::muted;
use crate::ui::{self, amber, green};

impl App {
    pub(super) fn preferences_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui::page_header(ui, icons::COG, "Preferences & Setup", "General settings for the app, plus one settings file inside every workspace.");
            self.general_settings(ui);
            ui.add_space(8.0);
            self.workspace_manager(ui);
            ui.add_space(8.0);
            self.workspace_settings_card(ui);
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::TOOLS, "Setup & maintenance", Some("install / repair / diagnostics"));
                ui.horizontal_wrapped(|ui| {
                    if ui::button(ui, icons::DOWNLOAD, "Run setup").clicked() { self.run_setup_bat(); }
                    if ui::button(ui, icons::FOLDER_OPEN, "Open app data folder").clicked()
                        && let Some(dir) = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("local-llm-gui")) { let _ = std::fs::create_dir_all(&dir); crate::sys::open(&dir); }
                    if ui::button(ui, icons::REFRESH, "Rescan models").clicked() && let Some(r)=&self.repo { r.models.rescan(); r.models.scan_storage(); }
                });
                ui.label(RichText::new("Advanced provider/model/runtime settings remain in Settings.").small().weak());
            });
        });
    }

    /// The general settings file: app-wide preferences and where the file lives.
    fn general_settings(&mut self, ui: &mut egui::Ui) {
        let mut p = self.cfg.preferences.clone();
        let mut changed = false;
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::TUNE, "General settings", Some("applies to every workspace"));
            if let Some(file) = crate::config::file() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("File").small().color(muted()));
                    ui.label(RichText::new(file.display().to_string()).small().monospace());
                    if ui.small_button("Open folder").clicked()
                        && let Some(dir) = file.parent() { let _ = std::fs::create_dir_all(dir); crate::sys::open(dir); }
                });
            }
            egui::Grid::new("prefs-grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label("Default import folder"); changed |= ui.text_edit_singleline(&mut p.default_import_dir).changed(); ui.end_row();
                ui.label("Default export folder"); changed |= ui.text_edit_singleline(&mut p.default_export_dir).changed(); ui.end_row();
            });
            changed |= ui.checkbox(&mut p.autosave_projects, "Autosave project/workspace settings").changed();
            changed |= ui.checkbox(&mut p.auto_open_output, "Auto-open output folder after successful run").changed();
            changed |= ui.checkbox(&mut p.hw_accel, "Prefer hardware acceleration when available").changed();
            changed |= ui.checkbox(&mut p.preview_proxy, "Use proxy previews for heavy media").changed();
            changed |= ui.checkbox(&mut p.show_advanced_flows, "Show advanced workflows by default in Studio").changed();
            if changed {
                self.cfg.preferences = p;
                self.show_all_flows = self.cfg.preferences.show_advanced_flows;
                self.save_config();
            }
        });
    }

    fn workspace_manager(&mut self, ui: &mut egui::Ui) {
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::FOLDER_COG, "Workspaces", Some("each workspace keeps its own settings file"));
            let mut remove = None;
            let mut activate = None;
            for (i, w) in self.cfg.workspaces.clone().iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    let active = self.cfg.active_workspace == w.name;
                    ui.label(RichText::new(&w.name).strong().color(if active { green() } else { ui.visuals().text_color() }));
                    ui.label(RichText::new(&w.path).small().weak());
                    if active {
                        ui::pill(ui, "active", green());
                    } else if ui.small_button("Activate").clicked() {
                        activate = Some(w.clone());
                    }
                    if ui.small_button("Open").clicked() { crate::sys::open(&w.dir()); }
                    if ui.small_button("Remove").clicked() { remove = Some(i); }
                });
            }
            if self.cfg.workspaces.is_empty() {
                ui.label(RichText::new("No workspaces yet - add a folder or create a new one below.").small().weak());
            }
            if let Some(w) = activate {
                self.cfg.active_workspace = w.name.clone();
                let dir = w.dir();
                self.ws_settings = Some(WorkspaceSettings::load(&dir));
                self.save_config();
                if dir.exists() { self.open_repo(dir); }
            }
            if let Some(i) = remove && i < self.cfg.workspaces.len() {
                let removed = self.cfg.workspaces.remove(i);
                if self.cfg.active_workspace == removed.name { self.cfg.active_workspace.clear(); }
                self.save_config();
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            let root = self.repo.as_ref().map(|r| r.paths.root.clone());
            ui.horizontal_wrapped(|ui| {
                if let Some(root) = &root {
                    let name = root.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string();
                    if ui::button(ui, icons::PLUS, &format!("Save '{name}' as workspace")).clicked() {
                        self.cfg.register_workspace(root);
                        self.ws_settings = Some(WorkspaceSettings::load(root));
                        self.notify("Workspace saved with its own settings file.".to_string(), false);
                        self.save_config();
                    }
                }
                if ui::button(ui, icons::FOLDER_OPEN, "Add workspace folder...").clicked()
                    && let Some(dir) = rfd::FileDialog::new().set_title("Choose workspace folder").pick_folder() {
                        self.cfg.register_workspace(&dir);
                        self.ws_settings = Some(WorkspaceSettings::load(&dir));
                        self.save_config();
                        self.open_repo(dir);
                    }
                if ui::button(ui, icons::FOLDER_PLUS, "Create new workspace...").clicked()
                    && let Some(parent) = rfd::FileDialog::new().set_title("Choose where to create the workspace").pick_folder() {
                        let name = "video-workspace";
                        let mut dir = parent.join(name);
                        let mut n = 2; while dir.exists() { dir = parent.join(format!("{name}-{n}")); n += 1; }
                        if std::fs::create_dir_all(&dir).is_ok() {
                            let _ = std::fs::create_dir_all(dir.join("assets"));
                            let _ = std::fs::create_dir_all(dir.join("exports"));
                            let settings = self.cfg.register_workspace(&dir);
                            self.ws_settings = Some(settings);
                            self.save_config();
                            self.open_repo(dir);
                        }
                    }
            });
            if root.is_none() {
                ui.colored_label(amber(), "Open a folder first to save it as a workspace.");
            }
        });
    }

    /// The active workspace's own settings file, edited in place.
    fn workspace_settings_card(&mut self, ui: &mut egui::Ui) {
        let Some(mut s) = self.workspace_settings() else { return };
        let dir = self.workspace_dir();
        let mut changed = false;
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::FOLDER_OPEN, "This workspace", Some("stored inside the workspace folder"));
            if let Some(dir) = &dir {
                let file = WorkspaceSettings::file(dir);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("File").small().color(muted()));
                    ui.label(RichText::new(file.display().to_string()).small().monospace());
                    if file.is_file() && ui.small_button("Reveal").clicked() { crate::sys::open(dir); }
                });
            }
            egui::Grid::new("workspace-grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label("Name"); changed |= ui.text_edit_singleline(&mut s.name).changed(); ui.end_row();
                ui.label("Assets folder"); changed |= ui.text_edit_singleline(&mut s.assets_dir).changed(); ui.end_row();
                ui.label("Exports folder"); changed |= ui.text_edit_singleline(&mut s.exports_dir).changed(); ui.end_row();
                ui.label("Editing mode");
                egui::ComboBox::from_id_salt("ws-edit-mode")
                    .selected_text(match s.edit_mode.as_str() {
                        "auto" => "Fully automatic",
                        "assisted" => "Assisted AI + manual",
                        _ => "Edit approval",
                    })
                    .show_ui(ui, |ui| {
                        for (key, label) in [("approval", "Edit approval"), ("auto", "Fully automatic"), ("assisted", "Assisted AI + manual")] {
                            changed |= ui.selectable_value(&mut s.edit_mode, key.to_string(), label).changed();
                        }
                    });
                ui.end_row();
            });
            ui.label(RichText::new("Notes").small().color(muted()));
            changed |= ui.add(egui::TextEdit::multiline(&mut s.notes).desired_rows(2).desired_width(f32::INFINITY)).changed();
            if changed {
                self.save_workspace_settings(&s);
            }
        });
    }
}
