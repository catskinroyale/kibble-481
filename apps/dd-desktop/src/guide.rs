//! The Guide (Help › Kibble-481 Guide, ⇧⌘?; elsewhere in the File menu, D43): the
//! user's sections of the README, read in the app, the command line's examples with them. A contents list on the left, one
//! section at a time on the right. The README is the one text: what it says, the guide
//! says.

use eframe::egui;
use egui::text::LayoutJob;

use crate::theme::{APP_NAME, Tokens};

const README: &str = include_str!("../../../README.md");

/// The README's sections that are about using the app (the rest are for building it).
const SECTIONS: [&str; 11] = [
    "The composer",
    "The instrument",
    "Playing and recording",
    "Editing",
    "Mixing",
    "Getting it out",
    "Command line",
    "The settings drawer",
    "The menus",
    "Preferences",
    "About",
];

/// A run of text in the guide.
#[derive(Debug, PartialEq)]
enum Block {
    Heading(String),
    Para(String),
    Item(String),
    /// A code block's lines, as written.
    Code(String),
}

/// (title, blocks) for the opening and each of `SECTIONS`, in the README's order.
fn sections() -> &'static [(String, Vec<Block>)] {
    static S: std::sync::OnceLock<Vec<(String, Vec<Block>)>> = std::sync::OnceLock::new();
    S.get_or_init(|| parse(README))
}

fn parse(md: &str) -> Vec<(String, Vec<Block>)> {
    let mut out = Vec::new();
    let mut parts = md.split("\n## ");
    // the opening, after the title line
    if let Some(first) = parts.next() {
        let body = first.split_once('\n').map(|(_, b)| b).unwrap_or("");
        // (less the note about the old name, and the commands for building it)
        let welcome = blocks(body)
            .into_iter()
            .filter(|b| !matches!(b, Block::Para(p) if p.starts_with("(Formerly")) && !matches!(b, Block::Code(_)))
            .collect();
        out.push(("Welcome".to_string(), welcome));
    }
    for part in parts {
        let (title, body) = part.split_once('\n').unwrap_or((part, ""));
        if SECTIONS.contains(&title.trim()) {
            out.push((title.trim().to_string(), blocks(body)));
        }
    }
    out
}

/// Paragraphs, list items, subheadings and code blocks.
fn blocks(body: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut cur: Option<Block> = None;
    let mut fenced = false;
    let mut code = String::new();
    let flush = |cur: &mut Option<Block>, out: &mut Vec<Block>| {
        if let Some(b) = cur.take() {
            out.push(b);
        }
    };
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            flush(&mut cur, &mut out);
            if fenced {
                out.push(Block::Code(std::mem::take(&mut code).trim_end().to_string()));
            }
            fenced = !fenced;
            continue;
        }
        if fenced {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(&mut cur, &mut out);
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            flush(&mut cur, &mut out);
            out.push(Block::Heading(h.to_string()));
        } else if let Some(item) = list_item(line) {
            flush(&mut cur, &mut out);
            cur = Some(Block::Item(item.to_string()));
        } else {
            match &mut cur {
                Some(Block::Para(t) | Block::Item(t)) => {
                    t.push(' ');
                    t.push_str(trimmed);
                }
                _ => cur = Some(Block::Para(trimmed.to_string())),
            }
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// The text of a "- item" or "1. item" line.
fn list_item(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("- ") {
        return Some(rest);
    }
    let digits = line.chars().take_while(|c| c.is_ascii_digit()).count();
    (digits > 0).then(|| line[digits..].strip_prefix(". ")).flatten()
}

/// The text with **bold** and `code` set apart.
fn inline(text: &str, t: &Tokens, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let plain = egui::TextFormat { font_id: t.book(size), color: t.text_label, ..Default::default() };
    let bold = egui::TextFormat { font_id: t.semibold(size), color: t.text, ..Default::default() };
    let code = egui::TextFormat { font_id: t.mono(size - 0.5), color: t.accent, ..Default::default() };
    let mut rest = text;
    while !rest.is_empty() {
        let next = [rest.find("**"), rest.find('`')].into_iter().flatten().min();
        let Some(at) = next else {
            job.append(rest, 0.0, plain.clone());
            break;
        };
        job.append(&rest[..at], 0.0, plain.clone());
        let (mark, format) = if rest[at..].starts_with("**") { ("**", &bold) } else { ("`", &code) };
        let after = &rest[at + mark.len()..];
        match after.find(mark) {
            Some(end) => {
                job.append(&after[..end], 0.0, format.clone());
                rest = &after[end + mark.len()..];
            }
            None => {
                job.append(&rest[at..], 0.0, plain.clone());
                break;
            }
        }
    }
    job
}

#[derive(Default)]
pub struct Guide {
    pub open: bool,
    /// The section shown.
    at: usize,
}

impl Guide {
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let sections = sections();
        self.at = self.at.min(sections.len().saturating_sub(1));
        let mut open = self.open;
        egui::Window::new(format!("{APP_NAME} Guide"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([860.0, 620.0])
            .default_pos(ctx.content_rect().center() - egui::vec2(430.0, 310.0))
            .show(ctx, |ui| {
                let t = Tokens::get(ui.ctx());
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(170.0);
                        for (i, (title, _)) in sections.iter().enumerate() {
                            if ui.selectable_label(i == self.at, title).clicked() {
                                self.at = i;
                            }
                        }
                    });
                    ui.separator();
                    let (title, blocks) = &sections[self.at];
                    ui.vertical(|ui| {
                        egui::ScrollArea::vertical().id_salt(("guide", self.at)).auto_shrink([false, false]).show(ui, |ui| {
                            ui.set_max_width(640.0);
                            ui.label(egui::RichText::new(title).font(t.label(18.0)).color(t.accent));
                            ui.add_space(8.0);
                            for b in blocks {
                                match b {
                                    Block::Heading(h) => {
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new(h).font(t.semibold(15.0)).color(t.text));
                                    }
                                    Block::Para(p) => {
                                        ui.label(inline(p, &t, 13.0));
                                    }
                                    Block::Code(c) => {
                                        // as written, in a box, scrolling sideways when a line is long
                                        egui::Frame::new().fill(t.field).corner_radius(4.0).inner_margin(egui::Margin::same(8)).show(
                                            ui,
                                            |ui| {
                                                ui.set_width(ui.available_width());
                                                egui::ScrollArea::horizontal().id_salt(c.as_str()).show(ui, |ui| {
                                                    ui.add(
                                                        egui::Label::new(egui::RichText::new(c).font(t.mono(11.5)).color(t.text))
                                                            .extend()
                                                            .selectable(true),
                                                    );
                                                });
                                            },
                                        );
                                    }
                                    Block::Item(p) => {
                                        ui.horizontal_top(|ui| {
                                            ui.label(egui::RichText::new("•").font(t.book(13.0)).color(t.accent));
                                            ui.vertical(|ui| ui.label(inline(p, &t, 13.0)));
                                        });
                                    }
                                }
                                ui.add_space(6.0);
                            }
                        });
                    });
                });
            });
        self.open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_is_in_the_readme() {
        let s = sections();
        assert_eq!(s.len(), SECTIONS.len() + 1, "a section the guide wants was renamed in the README");
        assert!(s.iter().all(|(_, b)| !b.is_empty()));
    }

    #[test]
    fn markdown_reads_as_blocks() {
        let b = blocks("A para\nthat wraps.\n\n- one\n  more\n2. two\n\n### Sub\n```sh\ncode\n```\nEnd.");
        assert_eq!(
            b,
            vec![
                Block::Para("A para that wraps.".into()),
                Block::Item("one more".into()),
                Block::Item("two".into()),
                Block::Heading("Sub".into()),
                Block::Code("code".into()),
                Block::Para("End.".into()),
            ]
        );
    }

    #[test]
    fn bold_and_code_are_set_apart() {
        let t = Tokens::get(&egui::Context::default());
        let job = inline("a **b** `c` d **e", &t, 13.0);
        let parts: Vec<&str> = job.sections.iter().map(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0]).collect();
        assert_eq!(parts, ["a ", "b", " ", "c", " d **e"]);
    }
}
