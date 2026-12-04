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
                ui::card_title(ui, icons::PLAYLIST_PLAY, "Timeline / sequence", Some("interactive clips with springy playhead"));
                ui.horizontal_wrapped(|ui| {
                    if ui::button(ui, icons::PLUS, "Add clip").clicked() {
                        self.editor_timeline.push(crate::app::EditorClip { name: format!("Clip {}", self.editor_timeline.len()+1), seconds: 5.0 });
                    }
                    if ui::button(ui, icons::CLOSE, "Clear").clicked() { self.editor_timeline.clear(); self.editor_playhead=0.0; self.editor_playhead_target=0.0; }
                    if ui::button(ui, icons::PLAY, "Play/Pause mock").clicked() {
                        self.editor_playhead_target = if self.editor_playhead_target > 0.99 { 0.0 } else { 1.0 };
                        self.editor_playhead_vel += if self.editor_playhead_target > 0.5 { 1.8 } else { -1.8 };
                    }
                    ui.checkbox(&mut self.editor_snap, "Magnetic snap");
                });
                let total: f32 = self.editor_timeline.iter().map(|c| c.seconds.max(0.5)).sum::<f32>().max(1.0);
                let dt = ui.input(|i| i.stable_dt);
                let (p, v) = crate::app::spring_step(self.editor_playhead, self.editor_playhead_vel, self.editor_playhead_target, dt);
                self.editor_playhead = p; self.editor_playhead_vel = v;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(760.0), 54.0), egui::Sense::click_and_drag());
                if (resp.clicked() || resp.dragged())
                    && let Some(pos) = resp.interact_pointer_pos() {
                        let mut p = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let mut marks = vec![0.0, 1.0];
                        let mut acc=0.0;
                        for c in &self.editor_timeline { acc += c.seconds.max(0.5)/total; marks.push(acc.clamp(0.0,1.0)); }
                        if self.editor_snap { p = crate::app::snap_playhead(p, &marks, 0.02); }
                        self.editor_playhead_target = p;
                        self.editor_playhead_vel *= 0.35;
                    }
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8.0, ui.visuals().extreme_bg_color);
                let mut x0 = rect.left();
                let mut clicked_clip = None;
                let mut trim_delta: Option<(usize, f32)> = None;
                for (i, clip) in self.editor_timeline.iter().enumerate() {
                    let w = rect.width() * (clip.seconds.max(0.5) / total);
                    let r = egui::Rect::from_min_size(egui::pos2(x0 + 2.0, rect.top()+5.0), egui::vec2((w - 4.0).max(18.0), rect.height()-10.0));
                    let selected = self.editor_selected_clip == Some(i);
                    let c = if i % 2 == 0 { ui::accent() } else { ui::green() };
                    let fill = if selected { 0.38 } else { 0.24 };
                    painter.rect_filled(r, 7.0, c.gamma_multiply(fill));
                    painter.rect_stroke(r, 7.0, egui::Stroke::new(if selected {2.0}else{1.0}, c.gamma_multiply(if selected{1.0}else{0.75})), egui::StrokeKind::Inside);
                    painter.text(r.left_top()+egui::vec2(6.0,4.0), egui::Align2::LEFT_TOP, format!("{} {:.1}s", clip.name, clip.seconds), egui::FontId::proportional(11.0), ui.visuals().text_color());
                    // right-edge trim handle (draggable)
                    let handle = egui::Rect::from_min_max(egui::pos2(r.right()-8.0, r.top()+2.0), egui::pos2(r.right()+2.0, r.bottom()-2.0));
                    let hovered = resp.hover_pos().is_some_and(|p| handle.expand(2.0).contains(p));
                    painter.rect_filled(handle, 2.0, if hovered || self.editor_trim_drag==Some(i) { ui::amber() } else { egui::Color32::from_white_alpha(if selected {220}else{120}) });
                    if hovered { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal); }
                    if resp.drag_started() && resp.interact_pointer_pos().is_some_and(|p| handle.expand(3.0).contains(p)) {
                        self.editor_trim_drag = Some(i); self.editor_selected_clip = Some(i);
                    }
                    if self.editor_trim_drag == Some(i) && resp.dragged() {
                        let delta_px = resp.drag_delta().x;
                        let secs_delta = delta_px / rect.width().max(1.0) * total;
                        trim_delta = Some((i, secs_delta));
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    }
                    if resp.drag_stopped() && self.editor_trim_drag == Some(i) { self.editor_trim_drag = None; }
                    if resp.clicked() && resp.interact_pointer_pos().is_some_and(|p| r.contains(p)) && !handle.expand(3.0).contains(resp.interact_pointer_pos().unwrap_or(egui::pos2(-999.0,-999.0))) { clicked_clip = Some(i); }
                    x0 += w;
                }
                if let Some((i, d)) = trim_delta
                    && let Some(c) = self.editor_timeline.get_mut(i) { c.seconds = crate::app::trim_seconds(c.seconds, d); }
                if let Some(i) = clicked_clip { self.editor_selected_clip = Some(i); }
                let x = rect.left() + rect.width() * self.editor_playhead;
                let wobble = (self.editor_playhead_vel.abs() * 1.5).min(3.0);
                let dot_r = 4.5 + wobble;
                painter.line_segment([egui::pos2(x, rect.top()+2.0), egui::pos2(x, rect.bottom()-2.0)], egui::Stroke::new(2.0, ui::amber()));
                painter.circle_filled(egui::pos2(x, rect.top()+6.0), dot_r, ui::amber());
                painter.circle_stroke(egui::pos2(x, rect.top()+6.0), dot_r + 3.0 + (ui.input(|i| i.time) as f32 * 4.0).sin().abs()*1.5, egui::Stroke::new(1.0, ui::amber().gamma_multiply(0.35)));
                // snap markers
                let mut acc=0.0f32;
                for c in &self.editor_timeline { acc += c.seconds.max(0.5)/total; let mx = rect.left()+rect.width()*acc.clamp(0.0,1.0); painter.line_segment([egui::pos2(mx, rect.bottom()-6.0), egui::pos2(mx, rect.bottom()-2.0)], egui::Stroke::new(1.0, ui::green().gamma_multiply(0.7))); }
                let moving = (self.editor_playhead - self.editor_playhead_target).abs() > 0.001;
                if moving || resp.dragged() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)); }
                if self.editor_timeline.is_empty() { ui.label(RichText::new("No clips yet. Add clips, then drag/scrub the playhead.").small().weak()); }
                let mut remove = None;
                let mut move_up = None;
                let mut move_down = None;
                let mut drag_to = None;
                for (i, clip) in self.editor_timeline.iter_mut().enumerate() {
                    let selected = self.editor_selected_clip == Some(i);
                    let row = ui.horizontal(|ui| {
                        let handle = ui.add(egui::Label::new(RichText::new("↕").small().color(ui::amber())).sense(egui::Sense::drag()));
                        if handle.drag_started() { self.editor_drag_clip = Some(i); }
                        if handle.dragged() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grabbing); }
                        if handle.drag_stopped() { self.editor_drag_clip = None; }
                        if ui.selectable_label(selected, format!("{}", i+1)).clicked() { self.editor_selected_clip = Some(i); }
                        ui.label(&clip.name);
                        if ui.small_button("↑").clicked() && i>0 { move_up = Some(i); }
                        if ui.small_button("↓").clicked() { move_down = Some(i); }
                        let mut secs = clip.seconds;
                        let drag = ui.add(egui::DragValue::new(&mut secs).speed(0.05).range(0.5..=120.0).suffix("s"));
                        if drag.changed() { clip.seconds = crate::app::clamp_clip_seconds(secs); self.editor_selected_clip = Some(i); }
                        if drag.dragged() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)); }
                        if ui.small_button("Remove").clicked() { remove = Some(i); }
                    });
                    if let Some(from) = self.editor_drag_clip
                        && row.response.rect.contains(ui.input(|inp| inp.pointer.interact_pos().unwrap_or(egui::pos2(-999.0,-999.0)))) && from != i {
                            drag_to = Some((from, i));
                        }
                }
                if let Some((from,to)) = drag_to && let Some((_f,_t)) = crate::app::reorder_clip(self.editor_timeline.len(), from, to) { let item = self.editor_timeline.remove(from); let to = to.min(self.editor_timeline.len()); self.editor_timeline.insert(to, item); self.editor_drag_clip = Some(to); self.editor_selected_clip = Some(to); }
                if let Some(i) = move_up { self.editor_timeline.swap(i, i-1); self.editor_selected_clip = Some(i-1); }
                if let Some(i) = move_down && i+1 < self.editor_timeline.len() { self.editor_timeline.swap(i, i+1); self.editor_selected_clip = Some(i+1); }
                if let Some(i) = remove { self.editor_timeline.remove(i); if self.editor_selected_clip == Some(i) { self.editor_selected_clip = None; } }
            });
            ui.add_space(8.0);
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::PLAY, "Preview / Export", Some("mode-aware output"));
                let mode = self.cfg.forms.editor.mode.clone();
                let total: f32 = self.editor_timeline.iter().map(|c| c.seconds.max(0.5)).sum();
                ui.label(format!("Mode: {} • Clips: {} • Total: {:.1}s", mode, self.editor_timeline.len(), total));
                if crate::sys::mock_mode() { ui.label(RichText::new("MOCK_MODE: generation/export actions are simulated").small().color(ui::amber())); }
                let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(520.0), 14.0), egui::Sense::hover());
                let p = self.editor_playhead.clamp(0.0,1.0);
                ui.painter().rect_filled(rect, 7.0, ui.visuals().extreme_bg_color);
                ui.painter().rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(rect.width()*p, rect.height())), 7.0, ui::green());
                if p > 0.001 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)); }
                ui.horizontal_wrapped(|ui| {
                    if ui::button(ui, icons::PLAY, "Render preview").clicked() { self.editor_playhead_target = 1.0; self.notify("Preview render started (mock/live UI animation).".to_string(), false); }
                    if ui::button(ui, icons::PLUS, "Queue export").clicked() {
                        self.export_queue.push(crate::app::ExportJob { name: format!("Export {}", self.export_queue.len()+1), state: crate::app::ExportState::Queued, progress: 0.0 });
                    }
                    ui.checkbox(&mut self.editor_auto_export, "Auto-advance queue");
                    if ui::button(ui, icons::CHECK_CIRCLE, "Open editor flow").clicked() { self.select(Page::Flow(FlowId::Editor)); }
                });
                if !self.export_queue.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Export queue").small().strong());
                    let mut advance = None;
                    let has_rendering = self.export_queue.iter().any(|j| j.state == crate::app::ExportState::Rendering);
                    let has_queued = self.export_queue.iter().any(|j| j.state == crate::app::ExportState::Queued);
                    if crate::app::should_auto_start_export(has_rendering, has_queued, self.editor_auto_export) {
                        advance = self.export_queue.iter().position(|j| j.state == crate::app::ExportState::Queued);
                    }
                    for (i, job) in self.export_queue.iter_mut().enumerate() {
                        if job.state == crate::app::ExportState::Rendering { job.progress = (job.progress + ui.input(|inp| inp.stable_dt)*0.25).min(1.0); if job.progress >= 1.0 { job.state = crate::app::next_export_state(job.state); } ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)); }
                        ui.horizontal(|ui| {
                            ui.label(&job.name);
                            let (label,color) = match job.state { crate::app::ExportState::Queued => ("queued", ui::amber()), crate::app::ExportState::Rendering => ("rendering", ui::accent()), crate::app::ExportState::Done => ("done", ui::green()) };
                            ui.colored_label(color, label);
                            ui.add(egui::ProgressBar::new(job.progress).desired_width(120.0));
                            if job.state == crate::app::ExportState::Queued && ui.small_button("Start").clicked() { advance = Some(i); }
                        });
                    }
                    if let Some(i) = advance
                        && let Some(j)=self.export_queue.get_mut(i)
                        && j.state==crate::app::ExportState::Queued { j.state = crate::app::ExportState::Rendering; j.progress = 0.02; }
                }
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
