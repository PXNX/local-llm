use eframe::egui;
use egui::RichText;

use super::App;
use crate::flows::FlowId;
use crate::icons;
use crate::theme::{accent, amber, green, muted, text};
use crate::ui;

impl App {
    fn active_workspace(&self) -> Option<crate::config::Workspace> {
        let active = self.cfg.active_workspace.trim();
        if !active.is_empty()
            && let Some(w) = self.cfg.workspaces.iter().find(|w| w.name == active) { return Some(w.clone()); }
        if let Some(repo) = &self.repo {
            let path = repo.paths.root.display().to_string();
            return Some(crate::config::Workspace { name: repo.paths.root.file_name().and_then(|x| x.to_str()).unwrap_or("workspace").to_string(), path, assets_dir: repo.paths.root.join("workflows").display().to_string(), exports_dir: repo.paths.root.join("editor").join("out").display().to_string(), notes: String::new() });
        }
        None
    }

    pub(super) fn editor_suite_screen(&mut self, ui: &mut egui::Ui) {
        let total: f32 = self.editor_timeline.iter().map(|c| c.seconds.max(0.5)).sum::<f32>().max(1.0);
        let dt = ui.input(|i| i.stable_dt);
        if self.editor_playing {
            let rate = self.editor_playback_rate.clamp(0.25, 4.0);
            self.editor_playhead_target = (self.editor_playhead_target + dt * 0.03 * rate).min(1.0);
            if self.editor_loop_enabled && self.editor_playhead_target >= self.editor_loop_out {
                self.editor_playhead_target = self.editor_loop_in;
                self.editor_playhead = self.editor_loop_in;
                self.editor_playhead_vel = 0.0;
                self.editor_snap_flash = 1.0;
            } else if self.editor_playhead_target >= 1.0 { self.editor_playing = false; }
        }
        let (p, v) = crate::app::spring_step(self.editor_playhead, self.editor_playhead_vel, self.editor_playhead_target, dt);
        self.editor_playhead = p; self.editor_playhead_vel = v;

        // Top studio bar
        ui.horizontal(|ui| {
            ui.label(RichText::new("LOCAL LLM VIDEO STUDIO").size(20.0).strong().color(text()));
            ui.label(RichText::new("  full editor + AI tools").small().color(muted()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui::button(ui, icons::COG, "Preferences").clicked() { self.select(crate::config::Page::Preferences); }
                if ui::button(ui, icons::FOLDER_OPEN, "Open workspace").clicked() && let Some(w)=self.active_workspace() { crate::sys::open(std::path::Path::new(&w.path)); }
                let mode = self.cfg.forms.editor.mode.clone();
                ui.colored_label(accent(), format!("Mode: {}", match mode.as_str() { "auto"=>"Fully automatic", "assisted"=>"Assisted AI + manual", _=>"Edit approval" }));
            });
        });
        ui.add_space(6.0);

        // Main studio area
        let avail = ui.available_height();
        let top_h = (avail * 0.58).max(280.0);
        let bottom_h = (avail - top_h - 10.0).max(180.0);

        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), top_h), egui::Layout::left_to_right(egui::Align::Min), |ui| {
            let w = ui.available_width();
            let left_w = (w * 0.22).clamp(220.0, 320.0);
            let right_w = (w * 0.26).clamp(260.0, 360.0);
            let center_w = (w - left_w - right_w - 16.0).max(320.0);

            // Media bin
            ui.allocate_ui_with_layout(egui::vec2(left_w, top_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::FOLDER_OPEN, "Media bin", Some("project assets"));
                    let ws = self.active_workspace();
                    if let Some(w)=&ws {
                        ui.label(RichText::new(&w.name).strong());
                        ui.label(RichText::new(&w.path).small().color(muted()));
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Import media...").clicked() && let Some(files)=rfd::FileDialog::new().set_title("Import media").pick_files() {
                                let dst = std::path::PathBuf::from(&w.assets_dir); let _=std::fs::create_dir_all(&dst);
                                for f in files { if let Some(name)=f.file_name(){ let _=std::fs::copy(&f, dst.join(name)); } }
                                self.notify("Imported media into workspace assets.".to_string(), false);
                            }
                            if ui.small_button("Open assets").clicked() { let _=std::fs::create_dir_all(&w.assets_dir); crate::sys::open(std::path::Path::new(&w.assets_dir)); }
                        });
                    } else {
                        ui.label(RichText::new("No workspace selected").color(amber()));
                        if ui::button(ui, icons::FOLDER_OPEN, "Choose workspace").clicked() { self.select(crate::config::Page::Home); }
                    }
                    ui.add_space(6.0);
                    ui.separator();
                    ui.label(RichText::new("Quick AI tools").small().strong());
                    for (label, flow) in [("Captions/Subtitles", FlowId::Captions), ("Audio cleanup/mix", FlowId::AudioMix), ("Thumbnail/Poster", FlowId::Thumbnail), ("Chapters/Highlights", FlowId::Chapters), ("Social export pack", FlowId::SocialExport)] {
                        if ui.selectable_label(false, label).clicked() { self.select(crate::config::Page::Flow(flow)); }
                    }
                });
            });
            ui.add_space(8.0);

            // Preview / program monitor
            ui.allocate_ui_with_layout(egui::vec2(center_w, top_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::MOVIE_OPEN_PLAY, "Program monitor", Some("preview"));
                    let preview_h = (top_h - 140.0).max(180.0);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), preview_h), egui::Sense::hover());
                    let p = ui.painter_at(rect);
                    p.rect_filled(rect, 10.0, egui::Color32::from_rgb(10,12,16));
                    p.rect_stroke(rect, 10.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(55,65,80)), egui::StrokeKind::Inside);
                    // fake frame content
                    let t = ui.input(|i| i.time) as f32;
                    let cx = rect.center().x + (t*0.8).sin()*40.0;
                    let cy = rect.center().y + (t*1.2).cos()*20.0;
                    p.circle_filled(egui::pos2(cx,cy), 38.0, accent().gamma_multiply(0.25));
                    p.circle_stroke(egui::pos2(cx,cy), 38.0, egui::Stroke::new(2.0, accent()));
                    p.text(rect.left_top()+egui::vec2(12.0,10.0), egui::Align2::LEFT_TOP, "PREVIEW", egui::FontId::proportional(12.0), muted());
                    let tc = format_timecode(self.editor_playhead * total);
                    p.text(rect.left_bottom()+egui::vec2(12.0,-10.0), egui::Align2::LEFT_BOTTOM, tc, egui::FontId::monospace(16.0), egui::Color32::WHITE);
                    p.text(rect.right_bottom()+egui::vec2(-12.0,-10.0), egui::Align2::RIGHT_BOTTOM, format!("{:.0}%", self.editor_playhead*100.0), egui::FontId::monospace(14.0), amber());
                    if crate::sys::mock_mode() { p.text(rect.right_top()+egui::vec2(-12.0,10.0), egui::Align2::RIGHT_TOP, "MOCK MODE", egui::FontId::proportional(12.0), amber()); }
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    ui.add_space(8.0);
                    // transport
                    ui.horizontal(|ui| {
                        if ui::button(ui, icons::PLAYLIST_PLAY, "Start").clicked() { self.editor_playhead_target=0.0; self.editor_playhead=0.0; self.editor_playhead_vel=0.0; self.editor_playing=false; }
                        let play_label = if self.editor_playing {"Pause"} else {"Play"};
                        if ui::button(ui, icons::PLAY, play_label).clicked() { self.editor_playing = !self.editor_playing; if self.editor_playing && self.editor_playhead_target>=0.999 { self.editor_playhead_target= if self.editor_loop_enabled { self.editor_loop_in } else { 0.0 }; self.editor_playhead=self.editor_playhead_target; } }
                        if ui::button(ui, icons::PLAYLIST_PLAY, "End").clicked() { self.editor_playhead_target=1.0; self.editor_playing=false; }
                        ui.separator();
                        if ui.small_button("I").on_hover_text("Set loop in").clicked() { self.editor_loop_in = self.editor_playhead; let (a,b)=crate::app::normalize_loop_range(self.editor_loop_in, self.editor_loop_out); self.editor_loop_in=a; self.editor_loop_out=b; self.editor_loop_enabled=true; }
                        if ui.small_button("O").on_hover_text("Set loop out").clicked() { self.editor_loop_out = self.editor_playhead; let (a,b)=crate::app::normalize_loop_range(self.editor_loop_in, self.editor_loop_out); self.editor_loop_in=a; self.editor_loop_out=b; self.editor_loop_enabled=true; }
                        ui.checkbox(&mut self.editor_loop_enabled, "Loop");
                        ui.separator();
                        if ui.small_button("M").on_hover_text("Add marker").clicked() { self.editor_markers.push(self.editor_playhead.clamp(0.0,1.0)); self.editor_markers.sort_by(|a,b| a.partial_cmp(b).unwrap()); self.editor_marker_bounce = 1.0; }
                        if ui.small_button("◀M").on_hover_text("Previous marker").clicked() && let Some(m)=crate::app::nearest_marker(&self.editor_markers, self.editor_playhead, -1) { self.editor_playhead_target=m; self.editor_playhead_vel=0.0; self.editor_marker_bounce=1.0; }
                        if ui.small_button("M▶").on_hover_text("Next marker").clicked() && let Some(m)=crate::app::nearest_marker(&self.editor_markers, self.editor_playhead, 1) { self.editor_playhead_target=m; self.editor_playhead_vel=0.0; self.editor_marker_bounce=1.0; }
                        ui.separator();
                        ui.label(RichText::new("Rate").small());
                        if ui.small_button("0.5x").clicked() { self.editor_playback_rate = 0.5; }
                        if ui.small_button("1x").clicked() { self.editor_playback_rate = 1.0; }
                        if ui.small_button("2x").clicked() { self.editor_playback_rate = 2.0; }
                        ui.separator();
                        ui.label(RichText::new(format_timecode(self.editor_playhead*total)).monospace().color(if self.editor_playing { green() } else { text() }));
                        ui.label(RichText::new(format!("/ {}", format_timecode(total))).monospace().color(muted()));
                        if self.editor_loop_enabled { ui.label(RichText::new(format!("[{} - {}]", format_timecode(self.editor_loop_in*total), format_timecode(self.editor_loop_out*total))).small().color(accent())); }
                        if self.editor_playing { ui.colored_label(green(), "● LIVE"); }
                    });
                });
            });
            ui.add_space(8.0);

            // Inspector
            ui.allocate_ui_with_layout(egui::vec2(right_w, top_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::TUNE, "Inspector", Some("clip / export"));
                    let mode = self.cfg.forms.editor.mode.clone();
                    egui::ComboBox::from_label("Editing mode")
                        .selected_text(match mode.as_str() { "auto"=>"Fully automatic","assisted"=>"Assisted AI + manual", _=>"Edit approval mode" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.cfg.forms.editor.mode, "approval".into(), "Edit approval mode");
                            ui.selectable_value(&mut self.cfg.forms.editor.mode, "auto".into(), "Fully automatic");
                            ui.selectable_value(&mut self.cfg.forms.editor.mode, "assisted".into(), "Assisted AI + manual");
                        });
                    ui.checkbox(&mut self.editor_snap, "Magnetic snap");
                    ui.checkbox(&mut self.editor_auto_export, "Auto-advance export queue");
                    ui.add(egui::Slider::new(&mut self.editor_zoom, 0.5..=3.0).text("Timeline zoom"));
                    ui.separator();
                    if let Some(i)=self.editor_selected_clip && let Some(c)=self.editor_timeline.get_mut(i) {
                        ui.label(RichText::new(format!("Selected: {}", c.name)).strong());
                        ui.horizontal(|ui| { ui.label("Name"); ui.text_edit_singleline(&mut c.name); });
                        ui.add(egui::Slider::new(&mut c.seconds, 0.5..=120.0).text("Duration (s)"));
                        ui.horizontal(|ui| {
                            ui.label("Speed");
                            if ui.small_button("0.5x").clicked() { c.speed = 0.5; }
                            if ui.small_button("1x").clicked() { c.speed = 1.0; }
                            if ui.small_button("2x").clicked() { c.speed = 2.0; }
                            ui.add(egui::DragValue::new(&mut c.speed).speed(0.01).range(0.25..=4.0).suffix("x"));
                        });
                        c.speed = crate::app::clamp_clip_speed(c.speed);
                        ui.horizontal(|ui| { ui.checkbox(&mut c.muted, "Mute"); ui.checkbox(&mut c.solo, "Solo"); });
                    } else {
                        ui.label(RichText::new("No clip selected").small().color(muted()));
                    }
                    ui.separator();
                    if ui::button(ui, icons::PLAY, "Render / open editor flow").clicked() { self.select(crate::config::Page::Flow(FlowId::Editor)); }
                    if ui::button(ui, icons::PLUS, "Queue export").clicked() {
                        self.export_queue.push(crate::app::ExportJob { name: format!("Export {}", self.export_queue.len()+1), state: crate::app::ExportState::Queued, progress: 0.0 });
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new("Live meters").small().strong());
                    let t = ui.input(|i| i.time) as f32;
                    let (mrect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), egui::Sense::hover());
                    let mp = ui.painter_at(mrect);
                    mp.rect_filled(mrect, 6.0, egui::Color32::from_rgb(12,14,18));
                    let bars = 18;
                    let bw = (mrect.width() - 8.0) / bars as f32;
                    for i in 0..bars {
                        let phase = t*6.0 + i as f32 * 0.55;
                        let level = (phase.sin()*0.5 + 0.5) * (0.45 + ((t*1.7 + i as f32*0.2).cos()*0.5+0.5)*0.55);
                        let h = (mrect.height()-8.0) * level;
                        let r = egui::Rect::from_min_max(egui::pos2(mrect.left()+4.0+i as f32*bw, mrect.bottom()-4.0-h), egui::pos2(mrect.left()+4.0+(i+1) as f32*bw-2.0, mrect.bottom()-4.0));
                        let c = if level > 0.85 { amber() } else { green() };
                        mp.rect_filled(r, 2.0, c.gamma_multiply(0.9));
                    }
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                });
                ui.add_space(8.0);
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::ROBOT, "AI plan", Some("assistant"));
                    if ui::button(ui, icons::ROBOT, "Generate suggestions").clicked() {
                        self.editor_plan = vec!["Trim silence".into(),"Balance audio".into(),"Captions + chapters".into(),"Color cleanup".into(),"Export master + social".into()];
                    }
                    for step in &self.editor_plan { ui.label(RichText::new(format!("• {step}")).small()); }
                    if self.editor_plan.is_empty() { ui.label(RichText::new("No plan yet").small().color(muted())); }
                });
            });
        });

        ui.add_space(8.0);

        // Timeline / bottom
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), bottom_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui::card_title(ui, icons::PLAYLIST_PLAY, "Timeline", Some("sequence"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Clear").clicked() { self.editor_timeline.clear(); self.editor_selected_clip=None; self.editor_playing=false; self.editor_playhead=0.0; self.editor_playhead_target=0.0; }
                        if ui.small_button("Duplicate").clicked()
                            && let Some(i)=self.editor_selected_clip && let Some(c)=self.editor_timeline.get(i).cloned() {
                                self.editor_timeline.insert((i+1).min(self.editor_timeline.len()), c);
                                self.editor_selected_clip = Some(i+1);
                                self.editor_select_pulse = 1.0;
                            }
                        if ui.small_button("Ripple Del").clicked() && let Some(i)=self.editor_selected_clip
                            && i < self.editor_timeline.len() { self.editor_timeline.remove(i); self.editor_select_pulse = 1.0; self.editor_selected_clip = if self.editor_timeline.is_empty(){None}else{Some(i.min(self.editor_timeline.len()-1))}; self.editor_playhead_target = self.editor_playhead_target.min(1.0); }
                        if ui.small_button("Split").clicked()
                            && let Some(i)=self.editor_selected_clip && let Some(c)=self.editor_timeline.get(i).cloned() {
                                // compute ratio from playhead within clip
                                let mut start = 0.0f32;
                                for (idx, cc) in self.editor_timeline.iter().enumerate() { if idx==i { break; } start += cc.seconds.max(0.5); }
                                let local = (self.editor_playhead * total - start) / c.seconds.max(0.5);
                                if let Some((a,b)) = crate::app::split_clip_seconds(c.seconds, local) {
                                    self.editor_timeline[i].seconds = a;
                                    self.editor_timeline.insert(i+1, crate::app::EditorClip { name: format!("{}b", c.name), seconds: b, speed: c.speed, muted: c.muted, solo: c.solo });
                                    self.editor_selected_clip = Some(i+1);
                                    self.editor_select_pulse = 1.0;
                                }
                            }
                        if ui.small_button("+ Clip").clicked() { self.editor_timeline.push(crate::app::EditorClip { name: format!("Clip {}", self.editor_timeline.len()+1), seconds: 5.0, speed: 1.0, muted: false, solo: false }); }
                        if ui.small_button("Fit").clicked() { self.editor_zoom = 1.0; }
                        if ui.small_button("Sel").on_hover_text("Zoom to selected clip").clicked() {
                            if let Some(i)=self.editor_selected_clip && let Some(c)=self.editor_timeline.get(i) {
                                let frac = (c.seconds.max(0.5)/total).clamp(0.05, 1.0);
                                self.editor_zoom = (0.6/frac).clamp(0.5, 3.0);
                            }
                        }
                        if ui.small_button("+Zoom").clicked() { self.editor_zoom = (self.editor_zoom + 0.25).min(3.0); }
                        if ui.small_button("-Zoom").clicked() { self.editor_zoom = (self.editor_zoom - 0.25).max(0.5); }
                        ui.label(RichText::new(format!("{} clips • {} • {:.0}%", self.editor_timeline.len(), format_timecode(total), self.editor_zoom*100.0)).small().color(muted()));
                    });
                });
                let timeline_w = (ui.available_width() * self.editor_zoom).max(ui.available_width());
                egui::ScrollArea::horizontal().id_salt("timeline_scroll").show(ui, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(timeline_w, 84.0), egui::Sense::click_and_drag());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 8.0, ui.visuals().extreme_bg_color);
                    // ruler
                    let seconds_total = total.max(1.0);
                    let step = if self.editor_zoom > 1.5 { 1.0 } else { 5.0 };
                    let mut s = 0.0f32;
                    while s <= seconds_total + 0.01 {
                        let x = rect.left() + rect.width() * (s/seconds_total);
                        painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.top()+10.0)], egui::Stroke::new(1.0, egui::Color32::from_gray(90)));
                        painter.text(egui::pos2(x+2.0, rect.top()+1.0), egui::Align2::LEFT_TOP, format_timecode(s), egui::FontId::monospace(9.0), muted());
                        s += step;
                    }
                    // tracks background
                    let track_rect = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.top()+16.0), rect.right_bottom());
                    painter.rect_filled(track_rect, 0.0, egui::Color32::from_rgb(18,22,30));
                    // loop range
                    if self.editor_loop_enabled {
                        let x1 = rect.left() + rect.width()*self.editor_loop_in.clamp(0.0,1.0);
                        let x2 = rect.left() + rect.width()*self.editor_loop_out.clamp(0.0,1.0);
                        let rr = egui::Rect::from_min_max(egui::pos2(x1, rect.top()+16.0), egui::pos2(x2, rect.bottom()));
                        painter.rect_filled(rr, 0.0, accent().gamma_multiply(0.10));
                        painter.line_segment([egui::pos2(x1, rect.top()+16.0), egui::pos2(x1, rect.bottom())], egui::Stroke::new(2.0, accent()));
                        painter.line_segment([egui::pos2(x2, rect.top()+16.0), egui::pos2(x2, rect.bottom())], egui::Stroke::new(2.0, accent()));
                    }

                    // scrubbing with inertia
                    if (resp.clicked() || resp.dragged()) && self.editor_trim_drag.is_none()
                        && let Some(pos) = resp.interact_pointer_pos() {
                            let mut np = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                            let mut marks = vec![0.0,1.0]; let mut acc=0.0;
                            for c in &self.editor_timeline { acc += c.seconds.max(0.5)/total; marks.push(acc.clamp(0.0,1.0)); }
                            marks.extend(self.editor_markers.iter().copied());
                            let before = np;
                            if self.editor_snap { np = crate::app::snap_playhead(np, &marks, 0.015); }
                            if (np - before).abs() > 0.0001 { self.editor_snap_flash = 1.0; }
                            self.editor_scrub_inertia = resp.drag_delta().x / rect.width().max(1.0) * 18.0;
                            self.editor_playhead_target = np; self.editor_playhead_vel *= 0.35; self.editor_playing = false;
                        }
                    if resp.drag_stopped() && self.editor_trim_drag.is_none() && self.editor_scrub_inertia.abs() > 0.01 {
                        self.editor_playhead_target = (self.editor_playhead_target + self.editor_scrub_inertia * 0.08).clamp(0.0, 1.0);
                    }
                    if !resp.dragged() && self.editor_trim_drag.is_none() && self.editor_scrub_inertia.abs() > 0.001 {
                        self.editor_playhead_target = (self.editor_playhead_target + self.editor_scrub_inertia * dt).clamp(0.0, 1.0);
                        self.editor_scrub_inertia = crate::app::damp_inertia(self.editor_scrub_inertia, dt);
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    }

                    let mut x0 = rect.left();
                    let mut clicked_clip = None;
                    let mut trim_delta: Option<(usize,f32)> = None;
                    if self.editor_select_pulse > 0.0 { self.editor_select_pulse = (self.editor_select_pulse - dt*2.8).max(0.0); }
                    if self.editor_trim_bounce > 0.0 { self.editor_trim_bounce = (self.editor_trim_bounce - dt*4.0).max(0.0); }
                    for (i, clip) in self.editor_timeline.iter().enumerate() {
                        let w = rect.width() * (clip.seconds.max(0.5) / total);
                        let r = egui::Rect::from_min_size(egui::pos2(x0 + 2.0, rect.top()+24.0), egui::vec2((w - 4.0).max(24.0), rect.height()-34.0));
                        let selected = self.editor_selected_clip == Some(i);
                        let pulse = if selected { self.editor_select_pulse } else { 0.0 };
                        let bounce = if selected { self.editor_trim_bounce } else { 0.0 };
                        let any_solo = self.editor_timeline.iter().any(|c| c.solo);
                        let dim = clip.muted || (any_solo && !clip.solo);
                        let base = if i % 2 == 0 { accent() } else { green() };
                        let c = if dim { egui::Color32::from_gray(120) } else { base };
                        let rr = if pulse > 0.0 || bounce > 0.0 { r.expand(pulse*2.0 + bounce*1.5) } else { r };
                        painter.rect_filled(rr, 8.0, c.gamma_multiply(if selected {0.42 + pulse*0.12}else{0.24}));
                        painter.rect_stroke(rr, 8.0, egui::Stroke::new(if selected {2.0 + pulse*1.5}else{1.0}, c.gamma_multiply(if selected{1.0}else{0.8})), egui::StrokeKind::Inside);
                        painter.text(r.left_top()+egui::vec2(8.0,6.0), egui::Align2::LEFT_TOP, clip.name.clone(), egui::FontId::proportional(12.0), if dim { muted() } else { text() });
                        let mut tags = format!("{:.1}s  {:.2}x", clip.seconds, clip.speed);
                        if clip.muted { tags.push_str("  MUTED"); }
                        if clip.solo { tags.push_str("  SOLO"); }
                        painter.text(r.left_top()+egui::vec2(8.0,24.0), egui::Align2::LEFT_TOP, tags, egui::FontId::monospace(10.0), muted());
                        painter.text(r.left_top()+egui::vec2(8.0,24.0), egui::Align2::LEFT_TOP, format!("{:.1}s  {:.2}x", clip.seconds, clip.speed), egui::FontId::monospace(10.0), muted());
                        // trim handle
                        let handle = egui::Rect::from_min_max(egui::pos2(r.right()-8.0, r.top()+3.0), egui::pos2(r.right()+2.0, r.bottom()-3.0));
                        let hovered = resp.hover_pos().is_some_and(|p| handle.expand(2.0).contains(p));
                        painter.rect_filled(handle, 3.0, if hovered || self.editor_trim_drag==Some(i) { amber() } else { egui::Color32::from_white_alpha(180) });
                        if hovered { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal); }
                        if resp.drag_started() && resp.interact_pointer_pos().is_some_and(|p| handle.expand(3.0).contains(p)) {
                            self.editor_trim_drag = Some(i); self.editor_selected_clip = Some(i);
                        }
                        if self.editor_trim_drag == Some(i) && resp.dragged() {
                            let delta_px = resp.drag_delta().x;
                            trim_delta = Some((i, delta_px / rect.width().max(1.0) * total));
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                        }
                        if resp.drag_stopped() && self.editor_trim_drag == Some(i) { self.editor_trim_drag = None; self.editor_trim_bounce = 1.0; }
                        if resp.clicked() && resp.interact_pointer_pos().is_some_and(|p| r.contains(p)) && !handle.expand(3.0).contains(resp.interact_pointer_pos().unwrap_or(egui::pos2(-999.0,-999.0))) { clicked_clip = Some(i); }
                        // snap marker
                        let mx = r.right().min(rect.right());
                        painter.line_segment([egui::pos2(mx, rect.bottom()-8.0), egui::pos2(mx, rect.bottom()-2.0)], egui::Stroke::new(1.0, green().gamma_multiply(0.7)));
                        x0 += w;
                    }
                    if let Some((i,d)) = trim_delta && let Some(c)=self.editor_timeline.get_mut(i) { c.seconds = crate::app::trim_seconds(c.seconds, d); }
                    if let Some(i) = clicked_clip { self.editor_selected_clip = Some(i); self.editor_select_pulse = 1.0; }

                    // markers
                    if self.editor_marker_bounce > 0.0 { self.editor_marker_bounce = (self.editor_marker_bounce - dt*3.0).max(0.0); }
                    for m in &self.editor_markers {
                        let mx = rect.left() + rect.width() * (*m).clamp(0.0,1.0);
                        let bounce = self.editor_marker_bounce * 3.0;
                        painter.line_segment([egui::pos2(mx, rect.top()+16.0), egui::pos2(mx, rect.bottom())], egui::Stroke::new(1.0, egui::Color32::from_rgb(120,200,255).gamma_multiply(0.5)));
                        let top = egui::pos2(mx, rect.top()+14.0 - bounce);
                        painter.add(egui::Shape::convex_polygon(vec![top, egui::pos2(mx-5.0, top.y+6.0), egui::pos2(mx, top.y+12.0), egui::pos2(mx+5.0, top.y+6.0)], egui::Color32::from_rgb(120,200,255), egui::Stroke::NONE));
                    }
                    // playhead
                    let x = rect.left() + rect.width() * self.editor_playhead;
                    let wobble = (self.editor_playhead_vel.abs()*1.5).min(3.0);
                    if self.editor_snap_flash > 0.0 {
                        painter.circle_stroke(egui::pos2(x, rect.top()+8.0), 12.0 + (1.0-self.editor_snap_flash)*10.0, egui::Stroke::new(2.0, green().gamma_multiply(self.editor_snap_flash*0.7)));
                        self.editor_snap_flash = (self.editor_snap_flash - dt*3.5).max(0.0);
                    }
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], egui::Stroke::new(2.0, amber()));
                    painter.circle_filled(egui::pos2(x, rect.top()+8.0), 5.0 + wobble, amber());
                    painter.circle_stroke(egui::pos2(x, rect.top()+8.0), 8.0 + wobble, egui::Stroke::new(1.0, amber().gamma_multiply(0.35)));
                    if (self.editor_playhead-self.editor_playhead_target).abs() > 0.0005 || self.editor_playing || resp.dragged() || self.editor_trim_drag.is_some() {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    }
                });

                ui.add_space(6.0);
                // minimap
                let (mm, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), egui::Sense::click());
                let mp = ui.painter_at(mm);
                mp.rect_filled(mm, 4.0, egui::Color32::from_rgb(14,16,20));
                let mut x0 = mm.left();
                for (i, clip) in self.editor_timeline.iter().enumerate() {
                    let w = mm.width() * (clip.seconds.max(0.5)/total);
                    let r = egui::Rect::from_min_size(egui::pos2(x0+1.0, mm.top()+2.0), egui::vec2((w-2.0).max(2.0), mm.height()-4.0));
                    let c = if i%2==0 { accent() } else { green() };
                    mp.rect_filled(r, 2.0, c.gamma_multiply(if self.editor_selected_clip==Some(i){0.9}else{0.45}));
                    x0 += w;
                }
                if self.editor_loop_enabled {
                    let x1 = mm.left()+mm.width()*self.editor_loop_in;
                    let x2 = mm.left()+mm.width()*self.editor_loop_out;
                    mp.rect_stroke(egui::Rect::from_min_max(egui::pos2(x1,mm.top()), egui::pos2(x2,mm.bottom())), 2.0, egui::Stroke::new(1.0, accent()), egui::StrokeKind::Inside);
                }
                let px = mm.left()+mm.width()*self.editor_playhead;
                mp.line_segment([egui::pos2(px,mm.top()), egui::pos2(px,mm.bottom())], egui::Stroke::new(1.5, amber()));
                ui.add_space(6.0);
                // clip list / reorder (compact)
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Clips:").small().strong());
                    let mut remove=None; let mut up=None; let mut down=None;
                    for (i, clip) in self.editor_timeline.iter_mut().enumerate() {
                        let selected = self.editor_selected_clip==Some(i);
                        ui.group(|ui| {
                            if ui.selectable_label(selected, format!("{} {}", i+1, clip.name)).clicked() { self.editor_selected_clip=Some(i); }
                            if ui.small_button("-").clicked() { clip.seconds = crate::app::clamp_clip_seconds(clip.seconds-0.5); }
                            ui.label(RichText::new(format!("{:.1}s", clip.seconds)).small());
                            if ui.small_button("+").clicked() { clip.seconds = crate::app::clamp_clip_seconds(clip.seconds+0.5); }
                            if ui.small_button("◀").clicked() && i>0 { up=Some(i); }
                            if ui.small_button("▶").clicked() { down=Some(i); }
                            if ui.small_button("x").clicked() { remove=Some(i); }
                        });
                    }
                    if let Some(i)=up { self.editor_timeline.swap(i,i-1); self.editor_selected_clip=Some(i-1); }
                    if let Some(i)=down && i+1 < self.editor_timeline.len() { self.editor_timeline.swap(i,i+1); self.editor_selected_clip=Some(i+1); }
                    if let Some(i)=remove { self.editor_timeline.remove(i); if self.editor_selected_clip==Some(i){ self.editor_selected_clip=None; } }
                });

                // export queue status
                if !self.export_queue.is_empty() {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Export queue").small().strong());
                        let has_rendering = self.export_queue.iter().any(|j| j.state == crate::app::ExportState::Rendering);
                        let has_queued = self.export_queue.iter().any(|j| j.state == crate::app::ExportState::Queued);
                        let mut advance = if crate::app::should_auto_start_export(has_rendering, has_queued, self.editor_auto_export) { self.export_queue.iter().position(|j| j.state==crate::app::ExportState::Queued) } else { None };
                        for (i, job) in self.export_queue.iter_mut().enumerate() {
                            if job.state == crate::app::ExportState::Rendering { job.progress = (job.progress + ui.input(|inp| inp.stable_dt)*0.25).min(1.0); if job.progress >= 1.0 { job.state = crate::app::next_export_state(job.state); } ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)); }
                            let (label,color) = match job.state { crate::app::ExportState::Queued => ("queued", amber()), crate::app::ExportState::Rendering => ("rendering", accent()), crate::app::ExportState::Done => ("done", green()) };
                            ui.group(|ui| { ui.label(&job.name); ui.colored_label(color,label); ui.add(egui::ProgressBar::new(job.progress).desired_width(90.0)); if job.state==crate::app::ExportState::Queued && ui.small_button("Start").clicked() { advance=Some(i); } });
                        }
                        if let Some(i)=advance && let Some(j)=self.export_queue.get_mut(i) && j.state==crate::app::ExportState::Queued { j.state=crate::app::ExportState::Rendering; j.progress=0.02; }
                    });
                }
            });
        });
    }
}

fn format_timecode(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    let m = s / 60;
    let sec = s % 60;
    let ms = ((seconds.max(0.0) - s as f32) * 10.0) as u32;
    format!("{m:02}:{sec:02}.{ms}")
}
