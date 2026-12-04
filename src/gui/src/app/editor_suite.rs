use eframe::egui::{self, RichText};

use super::App;
use crate::config::Page;
use crate::flows::FlowId;
use crate::icons;
use crate::ui::{self, amber, green};

impl App {
    pub(super) fn editor_suite_page(&mut self, ui: &mut egui::Ui) {
        let root = self.repo.as_ref().map(|r| r.paths.root.clone());
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui::page_header(ui, icons::MOVIE_OPEN_PLAY, "Video Editor Suite", "Edit video, assemble projects, and apply AI tools from one place.");
            self.workspace_bar(ui);
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::TUNE, "Editing mode", Some("choose how much AI automation you want"));
                let mode = self.cfg.forms.editor.mode.clone();
                ui.horizontal_wrapped(|ui| {
                    for (id,label,desc) in [("approval","Edit approval mode","AI proposes edits, you approve before export"),("auto","Fully automatic","AI applies edits and exports end-to-end"),("assisted","Assisted AI + manual","Manual timeline/editing with AI tools on demand")] {
                        let selected = mode==id;
                        if ui.selectable_label(selected, label).on_hover_text(desc).clicked() { self.cfg.forms.editor.mode = id.to_string(); self.save_config(); }
                    }
                });
                let m = self.cfg.forms.editor.mode.as_str();
                ui.label(RichText::new(match m { "auto"=>"Fully automatic: best for fast drafts.", "approval"=>"Edit approval mode: review before final export.", _=>"Assisted AI + manual: full control with AI helpers." }).small().weak());
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::FOLDER_OPEN, "Project / media bin", Some("workspace files"));
                if let Some(root) = &root {
                    let ws = self.active_workspace();
                    let assets = ws.as_ref().map(|w| if w.assets_dir.is_empty() { root.join("workflows") } else { std::path::PathBuf::from(&w.assets_dir) }).unwrap_or_else(|| root.join("workflows"));
                    let exports = ws.as_ref().map(|w| if w.exports_dir.is_empty() { root.join("editor").join("out") } else { std::path::PathBuf::from(&w.exports_dir) }).unwrap_or_else(|| root.join("editor").join("out"));
                    ui.label(RichText::new(format!("Assets: {}", assets.display())).small().weak());
                    ui.label(RichText::new(format!("Exports: {}", exports.display())).small().weak());
                    ui.horizontal_wrapped(|ui| {
                        if ui::button(ui, icons::FOLDER_OPEN, "Open assets").clicked() { crate::sys::open(&assets); }
                        if ui::button(ui, icons::FOLDER_OPEN, "Open exports").clicked() { crate::sys::open(&exports); }
                        if ui::button(ui, icons::PLUS, "Import / edit media").clicked() { self.select(Page::Flow(FlowId::Editor)); }
                    });
                } else { ui.colored_label(amber(), "Open a workspace first."); }
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::TOOLS, "Edit actions", Some("core timeline/export tools"));
                ui.horizontal_wrapped(|ui| {
                    for (label, flow, icon) in [
                        ("Open full editor", FlowId::Editor, icons::MOVIE_OPEN_PLAY),
                        ("Trim/Cut", FlowId::Trim, icons::CONTENT_CUT),
                        ("Merge clips", FlowId::Merge, icons::PLAYLIST_PLUS),
                        ("Transform/crop", FlowId::Transform, icons::CROP_ROTATE),
                        ("Speed/Reverse", FlowId::Speed, icons::SPEEDOMETER),
                        ("Text/overlay", FlowId::Overlay, icons::FORMAT_TEXTBOX),
                        ("Color/filters", FlowId::Adjust, icons::TUNE),
                        ("Audio edit", FlowId::AudioEdit, icons::WAVEFORM),
                    ] { if ui::button(ui, icon, label).clicked() { self.select(Page::Flow(flow)); } }
                });
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::ROBOT, "AI tools", Some("sprinkled where useful"));
                ui.horizontal_wrapped(|ui| {
                    for (label, flow, icon) in [
                        ("Auto captions", FlowId::Captions, icons::TEXT_BOX_EDIT),
                        ("Chapters / highlights", FlowId::Chapters, icons::BOOKMARK_OUTLINE),
                        ("Thumbnail/poster", FlowId::Thumbnail, icons::FILE_DOCUMENT_EDIT),
                        ("Audio cleanup/mix", FlowId::AudioMix, icons::VOLUME_HIGH),
                        ("Remove silence/QA", FlowId::MediaQa, icons::FILE_SEARCH_OUTLINE),
                        ("Social exports", FlowId::SocialExport, icons::SHARE_VARIANT),
                    ] { if ui::button(ui, icon, label).clicked() { self.select(Page::Flow(flow)); } }
                });
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::PLAYLIST_PLAY, "Timeline / sequence", Some("simple plan for this edit"));
                ui.horizontal_wrapped(|ui| {
                    if ui::button(ui, icons::PLUS, "Add clip marker").clicked() { self.editor_timeline.push(format!("Clip {}: source segment", self.editor_timeline.len()+1)); }
                    if ui::button(ui, icons::CLOSE, "Clear").clicked() { self.editor_timeline.clear(); }
                });
                // animated playhead / preview strip
                let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(720.0), 44.0), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8.0, ui.visuals().extreme_bg_color);
                let n = self.editor_timeline.len().max(1);
                let w = rect.width() / n as f32;
                for i in 0..n {
                    let r = egui::Rect::from_min_size(rect.min + egui::vec2(i as f32 * w + 2.0, 4.0), egui::vec2(w - 4.0, rect.height()-8.0));
                    let c = if i % 2 == 0 { ui::accent() } else { ui::green() };
                    painter.rect_filled(r, 6.0, c.gamma_multiply(0.25));
                    painter.rect_stroke(r, 6.0, egui::Stroke::new(1.0, c.gamma_multiply(0.7)), egui::StrokeKind::Inside);
                }
                let t = ui.input(|i| i.time) as f32;
                let speed = if self.cfg.forms.editor.mode == "auto" { 0.18 } else { 0.08 };
                let phase = (t * speed) % 1.0;
                let x = rect.left() + rect.width() * phase;
                painter.line_segment([egui::pos2(x, rect.top()+2.0), egui::pos2(x, rect.bottom()-2.0)], egui::Stroke::new(2.0, ui::amber()));
                painter.circle_filled(egui::pos2(x, rect.top()+5.0), 4.0, ui::amber());
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                if self.editor_timeline.is_empty() { ui.label(RichText::new("No clips yet. Add markers or import media.").small().weak()); }
                let mut remove = None;
                for (i, item) in self.editor_timeline.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}", i+1)).small().weak());
                        ui.label(item);
                        if ui.small_button("Remove").clicked() { remove = Some(i); }
                    });
                }
                if let Some(i) = remove { self.editor_timeline.remove(i); }
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::ROBOT, "AI edit plan", Some("approval/auto/manual workflow"));
                let mode = self.cfg.forms.editor.mode.clone();
                ui.horizontal_wrapped(|ui| {
                    if ui::button(ui, icons::ROBOT, "Generate AI suggestions").clicked() {
                        self.editor_plan = vec![
                            "Trim dead air at start/end".into(),
                            "Normalize audio levels".into(),
                            "Add captions and chapter markers".into(),
                            "Apply color cleanup and gentle contrast".into(),
                            "Export master + social cut".into(),
                        ];
                        if mode == "auto" { self.notify("Auto mode: suggestions generated and marked ready to run.".to_string(), false); }
                        else { self.notify("Suggestions generated. Review before running.".to_string(), false); }
                    }
                    if mode != "auto" && ui::button(ui, icons::CHECK_CIRCLE, "Approve plan").clicked() {
                        self.notify("Plan approved. Open the editor/export actions when ready.".to_string(), false);
                    }
                    if ui::button(ui, icons::PLAY, "Run selected workflow").clicked() { self.select(Page::Flow(FlowId::Editor)); }
                });
                if self.editor_plan.is_empty() { ui.label(RichText::new("No AI plan yet.").small().weak()); }
                for step in &self.editor_plan {
                    ui.horizontal(|ui| { ui.label("•"); ui.label(step); });
                }
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::HISTORY, "Recent exports / runs", Some("this workspace"));
                let mut any = false;
                for e in self.cfg.run_history.iter().take(8) {
                    any = true;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(self.cfg.forms.get(e.flow).title()).small().strong());
                        ui.label(RichText::new(&e.state).small().color(if e.state=="ok"{green()} else {amber()}));
                        if !e.out_dir.is_empty() && ui.small_button("Open").clicked() { crate::jobs::open_dir(std::path::Path::new(&e.out_dir)); }
                    });
                }
                if !any { ui.label(RichText::new("No runs yet.").small().weak()); }
            });
            ui.add_space(10.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::INFORMATION_OUTLINE, "How this suite is organized", None);
                ui.label("• Video Editor: one render for trim/speed/transform/color/text/audio.");
                ui.label("• Studio: all specialized workflows (generate, publish, tools).");
                ui.label("• Preferences: workspace defaults, export/import folders, AI/provider/setup.");
                ui.label("• Models: downloads, storage, cleanup.");
            });
        });
    }

    pub(super) fn active_workspace(&self) -> Option<crate::config::Workspace> {
        let active = self.cfg.active_workspace.trim();
        if !active.is_empty()
            && let Some(w) = self.cfg.workspaces.iter().find(|w| w.name == active) { return Some(w.clone()); }
        let root = self.repo.as_ref()?.paths.root.display().to_string();
        self.cfg.workspaces.iter().find(|w| w.path == root).cloned()
    }

    pub(super) fn workspace_bar(&mut self, ui: &mut egui::Ui) {
        ui::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Workspace:").strong());
                let active = if self.cfg.active_workspace.is_empty() { "(none)".to_string() } else { self.cfg.active_workspace.clone() };
                egui::ComboBox::from_id_salt("active-workspace").selected_text(active).show_ui(ui, |ui| {
                    let names: Vec<String> = self.cfg.workspaces.iter().map(|w| w.name.clone()).collect();
                    for name in names {
                        if ui.selectable_label(self.cfg.active_workspace == name, &name).clicked() {
                            self.cfg.active_workspace = name.clone();
                            if let Some(w) = self.cfg.workspaces.iter().find(|w| w.name == name).cloned() {
                                let p = std::path::PathBuf::from(&w.path);
                                if p.exists() { self.open_repo(p); }
                            }
                        }
                    }
                });
                if ui::button(ui, icons::FOLDER_OPEN, "Open workspace folder").clicked()
                    && let Some(w) = self.active_workspace() { crate::sys::open(std::path::Path::new(&w.path)); }
                if ui::button(ui, icons::COG, "Preferences / setup").clicked() { self.select(Page::Preferences); }
            });
        });
    }
}
