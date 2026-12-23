use std::collections::BTreeSet;

use eframe::egui::{self, RichText};

use super::App;
use crate::config::Page;
use crate::flows::FlowId;
use crate::icons;
use crate::models::Task;
use crate::sys;
use crate::ui::{self, amber, green};

impl App {
    /// Start page: simple quick-start + status.
    pub(super) fn home_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui::page_header(
                ui,
                icons::HOME,
                "Home",
                "Start with a common workflow, or open Studio to browse everything. Setup issues are surfaced only when they matter.",
            );
            self.queue_summary(ui);
            self.quick_actions(ui);
            ui.add_space(10.0);
            self.featured_flows(ui);
            ui.add_space(12.0);
            self.compact_setup(ui);
            ui.add_space(12.0);
            self.health_section(ui);
        });
    }

    pub(super) fn studio_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui::page_header(ui, icons::WRENCH, "Studio", "Browse workflows by category. Search when you know what you want; keep it simple when you don't.");
            ui.horizontal(|ui| {
                ui.label("Search:");
                ui.add(egui::TextEdit::singleline(&mut self.flow_search).desired_width(260.0).hint_text("video editor, captions, stickers..."));
                if ui.small_button("Clear").clicked() { self.flow_search.clear(); }
                if ui.checkbox(&mut self.show_all_flows, "Show advanced tools").changed() {
                    self.cfg.preferences.show_advanced_flows = self.show_all_flows;
                    self.save_config();
                }
            });
            ui.add_space(8.0);
            let q = self.flow_search.trim().to_lowercase();
            let mut pick = None;
            for cat in crate::flows::Category::ALL {
                let mut ids: Vec<FlowId> = FlowId::ALL.iter().copied().filter(|id| id.category()==cat).collect();
                if !q.is_empty() {
                    ids.retain(|id| {
                        let f = self.cfg.forms.get(*id);
                        let hay = format!("{} {}", f.title(), f.blurb()).to_lowercase();
                        hay.contains(&q)
                    });
                } else if !self.show_all_flows {
                    ids.retain(|id| id.featured() || matches!(id, FlowId::Editor|FlowId::MediaQa|FlowId::AssetLibrary|FlowId::Pipeline|FlowId::BrandKit));
                }
                if ids.is_empty() { continue; }
                ui.label(RichText::new(cat.label()).strong().size(15.0));
                ui.add_space(4.0);
                let gap = 10.0;
                let width = ((ui.available_width() - gap) / 2.0).floor().max(220.0);
                for row in ids.chunks(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for id in row {
                            let (title, text) = { let f = self.cfg.forms.get(*id); (f.title(), f.blurb()) };
                            let (env, models) = self.missing(&self.needs(*id));
                            let missing = env.len() + models.len();
                            let status = if missing == 0 { ("ready", green()) } else { ("setup needed", amber()) };
                            let selected = self.cfg.page == Page::Flow(*id);
                            if ui::tile(ui, width, id.icon(), title, text, Some(status), selected) { pick = Some(*id); }
                        }
                    });
                    ui.add_space(gap);
                }
                ui.add_space(6.0);
            }
            if let Some(id) = pick { self.select(Page::Flow(id)); }
        });
    }

    fn quick_actions(&mut self, ui: &mut egui::Ui) {
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::PLAY, "Quick start", Some("common actions"));
            ui.horizontal_wrapped(|ui| {
                if ui::button(ui, icons::MOVIE_OPEN_PLAY, "Open Video Editor Suite").clicked() { self.select(Page::EditorSuite); }
                if ui::button(ui, icons::MOVIE_OPEN_PLAY, "Create Image/Video").clicked() { self.select(Page::Flow(FlowId::Img2Video)); }
                if ui::button(ui, icons::DOWNLOAD, "Models").clicked() { self.select(Page::Models); }
                if ui::button(ui, icons::PLAYLIST_PLAY, "Queue").clicked() { self.select(Page::Queue); }
                if ui::button(ui, icons::COG, "Preferences / Setup").clicked() { self.select(Page::Preferences); }
            });
        });
    }

    fn featured_flows(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Featured workflows").strong().size(15.0));
        ui.add_space(4.0);
        let mut pick = None;
        let gap = 10.0;
        let width = ((ui.available_width() - gap) / 2.0).floor().max(220.0);
        let featured: Vec<FlowId> = FlowId::ALL.iter().copied().filter(|id| id.featured()).collect();
        for row in featured.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for id in row {
                    let (title, text) = { let f = self.cfg.forms.get(*id); (f.title(), f.blurb()) };
                    let (env, models) = self.missing(&self.needs(*id));
                    let missing = env.len() + models.len();
                    let status = if missing == 0 { ("ready", green()) } else { ("setup needed", amber()) };
                    if ui::tile(ui, width, id.icon(), title, text, Some(status), self.cfg.page == Page::Flow(*id)) { pick = Some(*id); }
                }
            });
            ui.add_space(gap);
        }
        if let Some(id) = pick { self.select(Page::Flow(id)); }
    }

    fn compact_setup(&mut self, ui: &mut egui::Ui) {
        let (python_ok, missing, stray_bytes) = {
            let Some(r) = &self.repo else { return; };
            self.poll_llama_router();
            let python_ok = r.paths.python().is_file();
            let needed: Vec<String> = FlowId::ALL.iter().flat_map(|id| self.needs(*id).models).collect::<BTreeSet<_>>().into_iter().collect();
            let missing: Vec<String> = needed.iter().filter(|m| !r.models.status(m).usable()).cloned().collect();
            let stray_bytes: u64 = r.models.move_plan().iter().map(|m| m.size).sum();
            (python_ok, missing, stray_bytes)
        };
        let issues = (!python_ok) as usize + (!missing.is_empty()) as usize + (stray_bytes > 0) as usize;
        let mut run_setup = false;
        let mut download_missing = false;
        let mut open_models = false;
        let mut open_settings = false;
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::WRENCH, "System status", Some(if issues==0 {"everything looks good"} else {"a few things need attention"}));
            if issues == 0 {
                ui.label(RichText::new("ComfyUI/Python, models, and storage look ready.").color(green()));
            } else {
                if !python_ok { ui.colored_label(amber(), "• Python/ComfyUI not installed"); }
                if !missing.is_empty() { ui.colored_label(amber(), format!("• {} required model files missing", missing.len())); }
                if stray_bytes > 0 { ui.colored_label(amber(), format!("• {} can be moved into the models folder", sys::human(stray_bytes))); }
            }
            ui.horizontal_wrapped(|ui| {
                if !python_ok && ui::button(ui, icons::DOWNLOAD, "Run setup").clicked() { run_setup = true; }
                if !missing.is_empty() && ui::button(ui, icons::DOWNLOAD, "Download missing models").clicked() { download_missing = true; }
                if stray_bytes > 0 && ui::button(ui, icons::FOLDER_OPEN, "Open Models").clicked() { open_models = true; }
                if ui::button(ui, icons::COG, "Full settings").clicked() { open_settings = true; }
            });
        });
        if run_setup { self.run_setup_bat(); }
        if download_missing {
            if let Some(r) = &self.repo { for m in &missing { r.models.enqueue(m, Task::Download); } }
            self.select(Page::Models);
        }
        if open_models { self.select(Page::Models); }
        if open_settings { self.select(Page::Settings); }
    }

}
