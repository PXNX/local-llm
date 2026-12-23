use eframe::egui::{self, RichText};

use super::App;
use crate::docs::{self, Doc};
use crate::icons;
use crate::markdown::{self, Block};
use crate::theme::muted;
use crate::ui;

impl App {
    pub(super) fn docs_page(&mut self, ui: &mut egui::Ui) {
        ui::page_header(
            ui,
            icons::BOOK_OPEN_PAGE_VARIANT,
            "Docs / Guides",
            "Architecture notes and a guide for every tool, embedded in the app so they travel with the exe.",
        );
        ui.horizontal(|ui| {
            ui.label("Search:");
            ui.add(egui::TextEdit::singleline(&mut self.docs_search).desired_width(300.0).hint_text("tool, topic, file path..."));
            if !self.docs_search.is_empty() && ui.small_button("Clear").clicked() {
                self.docs_search.clear();
            }
            ui.label(RichText::new(format!("{} guides", docs::DOCS.len())).small().color(muted()));
        });
        if self.docs_selected.is_none() {
            self.docs_selected = docs::find("architecture.md").or_else(|| docs::DOCS.first()).map(|d| d.path.to_string());
        }
        ui.add_space(6.0);
        let q = self.docs_search.trim().to_lowercase();
        ui.columns(2, |cols| {
            egui::ScrollArea::vertical().id_salt("docs_list").auto_shrink([false, false]).show(&mut cols[0], |ui| {
                let mut shown = 0;
                for (category, list) in docs::grouped() {
                    let hits: Vec<&Doc> = list
                        .into_iter()
                        .filter(|d| {
                            q.is_empty()
                                || d.title.to_lowercase().contains(&q)
                                || d.path.to_lowercase().contains(&q)
                                || d.body.to_lowercase().contains(&q)
                        })
                        .collect();
                    if hits.is_empty() {
                        continue;
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(category.to_uppercase()).small().color(muted()));
                    for d in hits {
                        shown += 1;
                        let selected = self.docs_selected.as_deref() == Some(d.path);
                        if ui.selectable_label(selected, RichText::new(d.title).size(13.5)).clicked() {
                            self.docs_selected = Some(d.path.to_string());
                        }
                    }
                }
                if shown == 0 {
                    ui.label(RichText::new(format!("Nothing matches \"{q}\".")).color(muted()));
                }
            });
            egui::ScrollArea::vertical().id_salt("docs_body").auto_shrink([false, false]).show(&mut cols[1], |ui| {
                if let Some(doc) = self.docs_selected.as_deref().and_then(docs::find) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(doc.title).size(18.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(doc.path).small().color(muted()));
                        });
                    });
                    ui.separator();
                    render_markdown(ui, doc.body);
                } else {
                    ui.label(RichText::new("Pick a guide on the left.").color(muted()));
                }
            });
        });
    }
}

/// Renders parsed markdown: headings, styled paragraphs, bullets, quotes, tables and code boxes.
fn render_markdown(ui: &mut egui::Ui, body: &str) {
    let blocks = markdown::parse(body);
    let mut i = 0;
    while i < blocks.len() {
        match &blocks[i] {
            Block::Code(_) => {
                let mut code = String::new();
                while let Some(Block::Code(line)) = blocks.get(i) {
                    code.push_str(line);
                    code.push('\n');
                    i += 1;
                }
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .corner_radius(4)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.label(RichText::new(code.trim_end()).monospace().size(12.0));
                    });
                continue;
            }
            Block::Heading { level, text } => {
                ui.add_space(if *level == 1 { 2.0 } else { 6.0 });
                let size = match level {
                    1 => 20.0,
                    2 => 16.5,
                    _ => 14.5,
                };
                ui.label(RichText::new(text).size(size).strong());
            }
            Block::Paragraph(text) => inline_line(ui, text),
            Block::Bullet(text) => {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new("•").color(muted()));
                    inline_line(ui, text);
                });
            }
            Block::Quote(text) => {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new("│").color(muted()));
                    ui.label(RichText::new(markdown::plain(text)).italics().color(muted()));
                });
            }
            Block::Table(line) => {
                ui.label(RichText::new(line).monospace().size(11.5).color(muted()));
            }
            Block::Blank => ui.add_space(4.0),
        }
        i += 1;
    }
}

/// A line with its `code` and **bold** runs styled.
fn inline_line(ui: &mut egui::Ui, line: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for span in markdown::inline(line) {
            let mut text = RichText::new(span.text).size(13.0);
            if span.code {
                text = text.monospace().background_color(ui.visuals().extreme_bg_color).size(12.0);
            }
            if span.bold {
                text = text.strong();
            }
            ui.label(text);
        }
    });
}

#[cfg(test)]
mod tests {
    use crate::markdown::{Block, parse, plain};

    #[test]
    fn tool_docs_start_with_a_title() {
        for (category, list) in crate::docs::grouped() {
            for doc in list {
                let blocks = parse(doc.body);
                assert!(
                    matches!(blocks.first(), Some(Block::Heading { level: 1, .. })),
                    "{} ({category}) should start with a # title, got {:?}",
                    doc.path,
                    blocks.first()
                );
            }
        }
    }

    #[test]
    fn doc_titles_match_the_first_heading() {
        for doc in crate::docs::DOCS {
            let first = parse(doc.body).into_iter().find_map(|b| match b {
                Block::Heading { level: 1, text } => Some(text),
                _ => None,
            });
            if let Some(first) = first {
                assert_eq!(plain(&first), doc.title, "{}", doc.path);
            }
        }
    }
}
