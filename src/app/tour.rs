use eframe::egui::{self, RichText};

use super::App;
use crate::icons;
use crate::theme::{accent, muted};
use crate::ui;

/// One page of the guided tour.
pub struct Step {
    pub title: &'static str,
    pub body: &'static str,
    pub tip: &'static str,
}

pub const STEPS: &[Step] = &[
    Step {
        title: "Welcome",
        body: "local-llm is one window for the whole studio: workflows, models, servers and a video editor.",
        tip: "You can leave the tour at any time with Skip.",
    },
    Step {
        title: "Home",
        body: "Home shows what needs attention and the workflows people use most.",
        tip: "System status only complains when something is actually missing.",
    },
    Step {
        title: "Studio",
        body: "Studio lists every workflow by category. Search, or tick Show advanced tools.",
        tip: "Each flow page links to its own guide.",
    },
    Step {
        title: "Video editor",
        body: "The editor imports media, cuts it on a timeline and renders real mp4 files.",
        tip: "Drag the crossfade handle between two clips to blend them.",
    },
    Step {
        title: "Models",
        body: "Models keeps every model file in one folder: downloads, storage, duplicates and server processes.",
        tip: "Nothing is stored twice - duplicate files are hard-linked.",
    },
    Step {
        title: "Docs and preferences",
        body: "Docs / Guides holds the architecture and a page per tool; Preferences holds the settings.",
        tip: "Each workspace keeps its own settings file inside its folder.",
    },
];

impl Step {
    /// The step after `step`, stopping at the last one.
    pub fn next(step: usize) -> usize {
        (step + 1).min(STEPS.len().saturating_sub(1))
    }

    pub fn back(step: usize) -> usize {
        step.saturating_sub(1)
    }

    /// 0..1 through the tour, for the progress bar.
    pub fn progress(step: usize) -> f32 {
        if STEPS.is_empty() {
            return 1.0;
        }
        ((step + 1) as f32 / STEPS.len() as f32).clamp(0.0, 1.0)
    }
}

impl App {
    pub(super) fn tour_page(&mut self, ui: &mut egui::Ui) {
        ui::page_header(ui, icons::HELP_CIRCLE_OUTLINE, "Guided tour", "A quick look around - skip at any point.");
        let step = self.tour_step.min(STEPS.len().saturating_sub(1));
        let s = &STEPS[step];
        let mut finish = false;
        let mut restart = false;
        ui::card(ui, |ui| {
            ui.label(RichText::new(format!("Step {} of {}", step + 1, STEPS.len())).small().color(muted()));
            ui.add_space(4.0);
            ui.label(RichText::new(s.title).size(20.0).strong());
            ui.add_space(4.0);
            ui.label(RichText::new(s.body).size(14.0));
            ui.add_space(6.0);
            ui.label(RichText::new(format!("Tip: {}", s.tip)).small().color(accent()));
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if step > 0 && ui.small_button("Back").clicked() {
                    self.tour_step = Step::back(step);
                }
                if step + 1 < STEPS.len() {
                    if ui::button(ui, icons::ARROW_DOWN, "Next").clicked() {
                        self.tour_step = Step::next(step);
                    }
                } else if ui::button(ui, icons::CHECK_CIRCLE, "Finish").clicked() {
                    finish = true;
                }
                if ui.small_button("Skip").clicked() {
                    finish = true;
                }
                if step > 0 && ui.small_button("Restart").clicked() {
                    restart = true;
                }
            });
            ui.add_space(6.0);
            ui::progress(ui, Some(Step::progress(step)), ui.available_width().min(420.0), "", accent());
        });
        if restart {
            self.tour_step = 0;
        }
        if finish {
            self.finish_tour();
        }
    }

    fn finish_tour(&mut self) {
        self.cfg.tour_done = true;
        self.tour_step = 0;
        self.save_config();
        self.select(crate::config::Page::Home);
    }
}
