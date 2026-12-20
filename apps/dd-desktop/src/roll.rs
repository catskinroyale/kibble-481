//! The centre of the window: the ruler (bars, sections, loop, playhead), an overview of
//! every track, the piano roll of the selected track, and a lane below it for
//! velocities, a controller or the track's volume bar by bar.
//!
//! In the roll: click to add a note (drag to set its length), drag a note to move it
//! (hold ⌥ to copy it), drag its right end to resize it, double-click or right-click
//! to delete it, shift-drag to select several. Delete removes the selection, ↑ ↓
//! transpose it (with ⇧ by octaves), ← → nudge it, Q quantises it, ⌘D duplicates it,
//! ⌘C ⌘V copy and paste at the playhead. Scroll to move, ⌘-scroll, pinch or the − + buttons
//! beside the tracks' + Add to zoom, ⌥-scroll to zoom the keys. The playhead has a strip
//! of its own above the sections, to click or drag it by. On the ruler, drag a
//! section's name to move it before or after the others, or its end to resize it.

use std::collections::BTreeSet;

use dd_seq::project::{Block, Ctrl, CtrlKind, LEVEL_UNITY, Note, PPQ, Part, Project, level_at, level_gain, set_level};
use dd_seq::record::quantize_notes;
use dd_seq::timeline::Msg;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::app::App;
use crate::theme::Tokens;

const GUTTER: f32 = 58.0;
const RULER_H: f32 = 40.0;
/// The playhead's own strip, above the sections, to grab it by.
const HEAD_H: f32 = 16.0;
/// Each section's buttons (new notes, copies, delete), in a row of their own above its
/// name, so dragging the name to move the section never takes their clicks.
const TOOLS_H: f32 = 19.0;
const LANE_H: f32 = 86.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Velocity,
    /// The track's volume, bar by bar.
    Volume,
    Ctrl(CtrlKind),
}

impl Lane {
    pub const ALL: [Lane; 7] = [
        Lane::Velocity,
        Lane::Volume,
        Lane::Ctrl(CtrlKind::Cc(1)),
        Lane::Ctrl(CtrlKind::Pressure),
        Lane::Ctrl(CtrlKind::Bend),
        Lane::Ctrl(CtrlKind::Cc(74)),
        Lane::Ctrl(CtrlKind::Cc(11)),
    ];

    pub fn label(self) -> String {
        match self {
            Lane::Velocity => "Velocity".into(),
            Lane::Volume => "Volume (bar by bar)".into(),
            Lane::Ctrl(k) => k.label(),
        }
    }
}

enum Drag {
    Move {
        orig: Vec<(usize, Note)>,
        anchor: Note,
    },
    Resize {
        orig: Vec<(usize, Note)>,
        anchor: Note,
    },
    Band {
        from: Pos2,
    },
    Scrub,
    LoopSet {
        from_bar: u32,
    },
    /// Section `index` being dragged to another place in the order; the arrangement
    /// as it was.
    SectionMove {
        index: usize,
        orig: Vec<Block>,
    },
    /// The end of section `index` being dragged; the arrangement and the tracks' bar
    /// levels as they were.
    SectionEnd {
        index: usize,
        orig: Vec<Block>,
        levels: Vec<Vec<dd_seq::project::Level>>,
    },
    Lane,
}

pub struct RollState {
    /// The tick at the roll's left edge, and pixels per tick.
    pub x0: f64,
    pub ppt: f32,
    /// The key at the roll's top edge, and the height of a key's row.
    pub key_top: f32,
    pub key_h: f32,
    pub selected: BTreeSet<usize>,
    drag: Option<Drag>,
    pub lane: Lane,
    last_len: u32,
    last_vel: u8,
    audition: Option<u8>,
    seen_track: usize,
    pending_fit: bool,
    /// Bar under the pointer when the ruler's menu opened.
    menu_bar: u32,
    /// The bar and value last set while drawing volumes, to fill the bars between.
    lane_last: Option<(u32, f32)>,
    /// The bed of ambience whose volume row is picked (a track index), from its row
    /// or the Ambience list.
    pub bed: Option<usize>,
    /// A tick to bring into view on the next frame (a section skipped to).
    pub reveal: Option<f64>,
    /// A zoom the buttons asked for: 0 out, 1 in, 2 the whole piece.
    pub zoom: Option<u8>,
}

impl Default for RollState {
    fn default() -> Self {
        RollState {
            x0: 0.0,
            ppt: 0.05,
            key_top: 84.0,
            key_h: 12.0,
            selected: BTreeSet::new(),
            drag: None,
            lane: Lane::Velocity,
            last_len: PPQ,
            last_vel: 96,
            audition: None,
            seen_track: usize::MAX,
            pending_fit: true,
            menu_bar: 0,
            lane_last: None,
            bed: None,
            reveal: None,
            zoom: None,
        }
    }
}

impl RollState {
    /// Show the whole piece, and the keys it uses, on the next frame.
    pub fn fit_to(&mut self, _p: &Project) {
        self.pending_fit = true;
    }
}

/// What a section's buttons (or its menu, on the ruler or in the Score tab) asked for.
#[derive(Clone, Debug)]
pub(crate) enum SectionAct {
    /// New notes for section `i`.
    Regenerate(usize),
    /// New notes for section `i` on one track only.
    RegenerateTrack(usize, usize),
    /// Copy section `i`, after it if true, else before.
    Copy(usize, bool),
    Delete(usize),
    /// Make section `i` another part, written again as it.
    SetPart(usize, Part),
    /// Call section `i` this (empty: its part and number again).
    Rename(usize, String),
}

impl SectionAct {
    pub(crate) fn section(&self) -> usize {
        match *self {
            SectionAct::Regenerate(i)
            | SectionAct::RegenerateTrack(i, _)
            | SectionAct::Copy(i, _)
            | SectionAct::Delete(i)
            | SectionAct::SetPart(i, _)
            | SectionAct::Rename(i, _) => i,
        }
    }
}

impl App {
    /// The menu of section `i` (right-click on the Sections strip, or its name in the
    /// Score tab): its name, part, new notes (all of it or one track), copies, delete.
    pub(crate) fn section_menu(&self, ui: &mut egui::Ui, i: usize) -> Option<SectionAct> {
        let p = &self.doc.project;
        let blocks = p.arrangement();
        let b = blocks.get(i)?;
        let labels = dd_seq::project::block_labels(&blocks);
        let can_regen = p.recipe.is_some() && p.plan().is_some();
        let mut act = None;
        ui.label(egui::RichText::new(&labels[i]).strong());
        // the name, edited in place; Enter (or leaving it) renames
        let id = ui.scope_id().with(("section-name", i));
        let mut text: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| b.own_name().unwrap_or_default().to_string());
        ui.horizontal(|ui| {
            ui.label("Name");
            let hint = b.part.map_or_else(String::new, |_| labels[i].clone());
            let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text(hint).desired_width(130.0));
            if r.changed() {
                ui.data_mut(|d| d.insert_temp(id, text.clone()));
            }
            if r.lost_focus() && text.trim() != b.own_name().unwrap_or_default() {
                act = Some(SectionAct::Rename(i, text.trim().to_string()));
                ui.data_mut(|d| d.remove::<String>(id));
            }
        })
        .response
        .on_hover_text("Leave it empty for the part's name and number (Intro 1, Intro 2)");
        if b.part.is_some() {
            ui.menu_button("Part", |ui| {
                for part in Part::ALL {
                    if ui.selectable_label(b.part == Some(part), part.label()).on_hover_text(part.help()).clicked() {
                        act = Some(SectionAct::SetPart(i, part));
                        ui.close();
                    }
                }
            });
        }
        ui.separator();
        if ui
            .add_enabled(can_regen, egui::Button::new("New notes for this section"))
            .on_disabled_hover_text("Only a composed piece, every section a part, can have new notes written")
            .clicked()
        {
            act = Some(SectionAct::Regenerate(i));
            ui.close();
        }
        ui.add_enabled_ui(can_regen, |ui| {
            ui.menu_button("New notes for one track", |ui| {
                for (k, tr) in p.tracks.iter().enumerate().filter(|(_, t)| !t.ambience) {
                    let name = if k == self.sel { format!("{}  (selected)", tr.name) } else { tr.name.clone() };
                    if ui.button(name).clicked() {
                        act = Some(SectionAct::RegenerateTrack(i, k));
                        ui.close();
                    }
                }
            });
        });
        if ui.button("Duplicate (copy after)").clicked() {
            act = Some(SectionAct::Copy(i, true));
            ui.close();
        }
        if ui.button("Copy before").clicked() {
            act = Some(SectionAct::Copy(i, false));
            ui.close();
        }
        if ui.add_enabled(blocks.len() > 1, egui::Button::new("Delete section")).clicked() {
            act = Some(SectionAct::Delete(i));
            ui.close();
        }
        act
    }

    /// The ruler's right-click menu at the bar last right-clicked: the section there's
    /// menu, then the loop.
    fn ruler_menu(&mut self, ui: &mut egui::Ui, blocks: &[Block]) -> Option<SectionAct> {
        let bar = self.roll.menu_bar;
        let mut act = None;
        let section = {
            let mut at = 0;
            blocks.iter().position(|b| {
                at += b.bars;
                bar < at
            })
        }
        .filter(|&i| blocks[i].part.is_some() || !blocks[i].name.is_empty());
        if let Some(i) = section {
            act = self.section_menu(ui, i);
            ui.separator();
        }
        ui.label(format!("Bar {}", bar + 1));
        if ui.button("Loop the next 4 bars").clicked() {
            self.doc.project.loop_bars = Some((bar, bar + 4));
            ui.close();
        }
        if self.doc.project.loop_bars.is_some() && ui.button("Clear the loop").clicked() {
            self.doc.project.loop_bars = None;
            ui.close();
        }
        act
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SectionIcon {
    Regenerate,
    CopyBefore,
    CopyAfter,
    Delete,
}

/// A section button's line icon in `r`.
fn paint_section_icon(p: &egui::Painter, r: Rect, icon: SectionIcon, c: Color32) {
    let st = Stroke::new(1.4, c);
    let cen = r.center();
    let rad = r.width() / 2.0;
    match icon {
        SectionIcon::Regenerate => {
            // a circle chasing round to an arrowhead
            let at = |a: f32| cen + vec2(a.cos(), a.sin()) * rad * 0.8;
            let pts: Vec<Pos2> = (0..=18).map(|i| at(-0.3 + i as f32 * 0.29)).collect();
            p.add(egui::Shape::line(pts, st));
            let tip = at(-0.3);
            p.line_segment([tip, tip + vec2(-3.5, -1.2)], st);
            p.line_segment([tip, tip + vec2(0.4, -3.6)], st);
        }
        SectionIcon::CopyBefore | SectionIcon::CopyAfter => {
            // a plus, with a chevron on the side the copy goes
            let left = icon == SectionIcon::CopyBefore;
            let px = if left { cen.x + rad * 0.35 } else { cen.x - rad * 0.35 };
            let arm = rad * 0.55;
            p.line_segment([pos2(px - arm, cen.y), pos2(px + arm, cen.y)], st);
            p.line_segment([pos2(px, cen.y - arm), pos2(px, cen.y + arm)], st);
            let (tip, back) = if left { (r.left(), r.left() + rad * 0.55) } else { (r.right(), r.right() - rad * 0.55) };
            p.line_segment([pos2(back, cen.y - rad * 0.6), pos2(tip, cen.y)], st);
            p.line_segment([pos2(tip, cen.y), pos2(back, cen.y + rad * 0.6)], st);
        }
        SectionIcon::Delete => {
            let d = rad * 0.65;
            p.line_segment([cen + vec2(-d, -d), cen + vec2(d, d)], st);
            p.line_segment([cen + vec2(-d, d), cen + vec2(d, -d)], st);
        }
    }
}

/// Where section `index` of `blocks` goes when let go at `x`: the new order (old
/// indices) and the x of the gap it goes into. `x_of(bar)` places a bar. An unnamed
/// lead-in stays first.
fn move_slot(blocks: &[Block], index: usize, x: f32, x_of: impl Fn(u32) -> f32) -> (Vec<usize>, f32) {
    let mut starts = Vec::with_capacity(blocks.len());
    let mut at = 0;
    for b in blocks {
        starts.push(at);
        at += b.bars;
    }
    let others: Vec<usize> = (0..blocks.len()).filter(|&k| k != index).collect();
    let lead_in = usize::from(blocks.first().is_some_and(|b| b.part.is_none() && b.name.is_empty()) && index != 0);
    let slot =
        others.iter().filter(|&&k| x_of(starts[k]) + (x_of(starts[k] + blocks[k].bars) - x_of(starts[k])) / 2.0 < x).count().max(lead_in);
    let gap = match others.get(slot) {
        Some(&k) => x_of(starts[k]),
        None => others.last().map_or(x, |&k| x_of(starts[k] + blocks[k].bars)),
    };
    let mut order = others;
    order.insert(slot, index);
    (order, gap)
}

fn is_black(key: u8) -> bool {
    matches!(key % 12, 1 | 3 | 6 | 8 | 10)
}

pub fn key_name(key: u8) -> String {
    const N: [&str; 12] = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"];
    format!("{}{}", N[key as usize % 12], key as i32 / 12 - 1)
}

fn rgb(c: [u8; 3]) -> Color32 {
    crate::theme::track_colour(c)
}

/// Geometry of the roll for one frame.
#[derive(Clone, Copy)]
struct View {
    x0: f64,
    ppt: f32,
    left: f32,
    key_top: f32,
    key_h: f32,
    top: f32,
}

impl View {
    fn x(&self, tick: f64) -> f32 {
        self.left + ((tick - self.x0) as f32) * self.ppt
    }
    fn tick(&self, x: f32) -> f64 {
        self.x0 + ((x - self.left) / self.ppt) as f64
    }
    fn y(&self, key: u8) -> f32 {
        self.top + (self.key_top - key as f32) * self.key_h
    }
    fn key(&self, y: f32) -> i32 {
        (self.key_top - (y - self.top) / self.key_h).ceil() as i32
    }
    fn note_rect(&self, n: &Note) -> Rect {
        let y = self.y(n.key);
        Rect::from_min_max(
            pos2(self.x(n.start as f64), y + 1.0),
            pos2(self.x(n.end() as f64).max(self.x(n.start as f64) + 3.0), y + self.key_h - 1.0),
        )
    }
}

fn snap(tick: f64, grid: u32) -> u32 {
    let g = grid.max(1) as f64;
    ((tick / g).round() * g).max(0.0) as u32
}

fn snap_down(tick: f64, grid: u32) -> u32 {
    let g = grid.max(1) as f64;
    ((tick / g).floor() * g).max(0.0) as u32
}

impl App {
    pub(crate) fn roll_ui(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        if self.doc.project.tracks.is_empty() {
            ui.painter().text(full.center(), Align2::CENTER_CENTER, "No tracks: start a new piece from File", t.font(15.0), t.text_dim);
            return;
        }
        let switched = self.roll.seen_track != self.sel;
        if switched {
            self.roll.selected.clear();
            self.roll.seen_track = self.sel;
        }
        // (the beds of ambience aren't parts: they have their own panel)
        let n_tracks = self.doc.project.tracks.iter().filter(|t| !t.ambience).count().max(1);
        let row_h = (150.0 / n_tracks as f32).clamp(5.0, 16.0);
        // the selected track's row taller, to show its notes in more detail
        let arr_h = row_h * (n_tracks - 1) as f32 + sel_row_h(row_h) + 4.0;
        let head = Rect::from_min_max(full.min, pos2(full.right(), full.top() + HEAD_H));
        let tools = Rect::from_min_max(pos2(full.left(), head.bottom()), pos2(full.right(), head.bottom() + TOOLS_H));
        let ruler = Rect::from_min_max(pos2(full.left(), tools.bottom()), pos2(full.right(), tools.bottom() + RULER_H));
        let arr = Rect::from_min_max(pos2(full.left(), ruler.bottom()), pos2(full.right(), ruler.bottom() + arr_h));
        let lane = Rect::from_min_max(pos2(full.left(), full.bottom() - LANE_H), full.max);
        // the beds of ambience, a volume row each, between the notes and the lane, so the
        // notes move up to make room (the music's tracks above, the ambience apart below)
        let beds = dd_seq::ambience::beds(&self.doc.project);
        if self.roll.bed.is_some_and(|b| !beds.contains(&b)) {
            self.roll.bed = None;
        }
        let bed_h = bed_row_h(beds.len());
        let amb_h = if beds.is_empty() { 0.0 } else { bed_h * beds.len() as f32 + bed_h + AMB_HEAD_H };
        let amb = Rect::from_min_max(pos2(full.left(), lane.top() - amb_h), pos2(full.right(), lane.top()));
        let roll = Rect::from_min_max(pos2(full.left(), arr.bottom() + 1.0), pos2(full.right(), amb.top() - 1.0));
        let grid_left = full.left() + GUTTER;

        let p = &self.doc.project;
        let end = p.end_tick() as f64;
        // show the newly selected track's notes
        if switched
            && !self.roll.pending_fit
            && let Some(tr) = p.tracks.get(self.sel)
            && !tr.notes.is_empty()
        {
            let (lo, hi) = tr.notes.iter().fold((127u8, 0u8), |(a, b), n| (a.min(n.key), b.max(n.key)));
            let rows = roll.height() / self.roll.key_h;
            let mid = (lo as f32 + hi as f32) / 2.0;
            self.roll.key_top = (mid + rows / 2.0).max(hi as f32 + 2.0).min(lo as f32 + rows - 1.0).clamp(12.0, 127.0);
        }
        if self.roll.pending_fit && roll.width() > 100.0 {
            self.roll.pending_fit = false;
            self.roll.x0 = 0.0;
            self.roll.ppt = ((roll.width() - GUTTER - 20.0) / end as f32).max(0.002);
            let keys: Vec<u8> = p.tracks.get(self.sel).map(|t| t.notes.iter().map(|n| n.key).collect()).unwrap_or_default();
            let (lo, hi) = (keys.iter().min().copied().unwrap_or(48), keys.iter().max().copied().unwrap_or(72));
            let span = (hi - lo) as f32 + 8.0;
            self.roll.key_h = (roll.height() / span).clamp(6.0, 18.0);
            self.roll.key_top = hi as f32 + 4.0 + ((roll.height() / self.roll.key_h - span) / 2.0).max(0.0);
        }

        // scroll and zoom
        let hover = ui.input(|i| i.pointer.hover_pos());
        // only when the roll is what's under the pointer, not a window over it
        if let Some(hp) = hover
            && full.contains(hp)
            && hp.x > grid_left
            && ui.ctx().layer_id_at(hp).is_none_or(|l| l == ui.layer_id())
        {
            let (scroll, zoom, mods) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers));
            let pivot = self.roll.x0 + ((hp.x - grid_left) / self.roll.ppt) as f64;
            let mut z = zoom;
            if mods.command && scroll.y != 0.0 {
                z *= (scroll.y * 0.006).exp();
            }
            if (z - 1.0).abs() > 1e-4 {
                self.roll.ppt = (self.roll.ppt * z).clamp(0.002, 2.0);
                self.roll.x0 = pivot - ((hp.x - grid_left) / self.roll.ppt) as f64;
            } else if mods.alt && roll.contains(hp) {
                self.roll.key_h = (self.roll.key_h * (scroll.y * 0.006).exp()).clamp(5.0, 32.0);
            } else {
                self.roll.x0 -= (scroll.x / self.roll.ppt) as f64;
                if roll.contains(hp) {
                    self.roll.key_top = (self.roll.key_top + scroll.y / self.roll.key_h).clamp(12.0, 127.0);
                } else if !mods.shift {
                    self.roll.x0 -= (scroll.y / self.roll.ppt) as f64;
                }
            }
        }
        let max_x0 = (end - ((roll.width() - GUTTER) / self.roll.ppt) as f64 * 0.5).max(0.0);
        self.roll.x0 = self.roll.x0.clamp(-(PPQ as f64), max_x0 + PPQ as f64 * 4.0);
        // follow the playhead
        let pos = self.position();
        let playing = self.playing();
        let play_tick = pos.max(0.0) / p.secs_per_tick();
        let width_ticks = ((roll.width() - GUTTER) / self.roll.ppt) as f64;
        if let Some(tk) = self.roll.reveal.take()
            && (tk < self.roll.x0 || tk > self.roll.x0 + width_ticks * 0.85)
        {
            self.roll.x0 = (tk - width_ticks * 0.1).max(-(PPQ as f64));
        }
        if playing && self.roll.drag.is_none() && (play_tick > self.roll.x0 + width_ticks * 0.95 || play_tick < self.roll.x0) {
            self.roll.x0 = play_tick - width_ticks * 0.05;
        }

        let v = View {
            x0: self.roll.x0,
            ppt: self.roll.ppt,
            left: grid_left,
            key_top: self.roll.key_top,
            key_h: self.roll.key_h,
            top: roll.top(),
        };
        self.head_ui(ui, head, v, &t);
        self.ruler_ui(ui, ruler, tools, v, &t);
        self.arrangement_ui(ui, arr, row_h, v, &t);
        self.notes_ui(ui, roll, v, &t);
        if !beds.is_empty() {
            self.ambience_lanes_ui(ui, amb, &beds, bed_h, v, &t);
        }
        self.lane_ui(ui, lane, v, &t);
        self.do_zoom(grid_left, full.right());

        // the playhead across everything
        let x = v.x(play_tick);
        if x >= grid_left && x <= full.right() {
            let col = t.secondary;
            ui.painter().vline(x, head.top() + 4.0..=full.bottom(), Stroke::new(1.5, col));
            // the handle, in its own strip above the sections
            ui.painter().add(egui::Shape::convex_polygon(
                vec![pos2(x - 7.0, head.top() + 2.0), pos2(x + 7.0, head.top() + 2.0), pos2(x, head.bottom() - 2.0)],
                col,
                Stroke::NONE,
            ));
        }
        if playing {
            ui.ctx().request_repaint();
        }
    }

    /// Zoom out, zoom in and show the whole piece: three small buttons, beside the
    /// tracks' + Add, asking the roll to zoom about the middle of what it shows.
    pub(crate) fn zoom_buttons(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        let help =
            ["Zoom the piano roll out (or ⌘-scroll, or pinch)", "Zoom the piano roll in (or ⌘-scroll, or pinch)", "Show the whole piece"];
        // (laid out right to left: whole piece, in, out)
        for k in [2usize, 1, 0] {
            let (r, resp) = ui.allocate_exact_size(vec2(22.0, 20.0), Sense::click());
            let resp = resp.on_hover_text(help[k]);
            let painter = ui.painter();
            if resp.hovered() {
                painter.rect_filled(r, 3.0, t.hover);
            }
            let stroke = Stroke::new(1.6, if resp.hovered() { t.accent } else { t.text });
            let m = r.center();
            if k < 2 {
                painter.line_segment([m - vec2(5.0, 0.0), m + vec2(5.0, 0.0)], stroke);
                if k == 1 {
                    painter.line_segment([m - vec2(0.0, 5.0), m + vec2(0.0, 5.0)], stroke);
                }
            } else {
                // two brackets facing out: everything, edge to edge
                for d in [-1.0f32, 1.0] {
                    let x = m.x + d * 6.0;
                    painter.add(egui::Shape::line(
                        vec![pos2(x - d * 3.0, m.y - 5.0), pos2(x, m.y - 5.0), pos2(x, m.y + 5.0), pos2(x - d * 3.0, m.y + 5.0)],
                        stroke,
                    ));
                }
            }
            if resp.clicked() {
                self.roll.zoom = Some(k as u8);
            }
        }
    }

    /// Carry out a zoom asked for by the buttons, the roll's notes from `grid_left` to `right`.
    fn do_zoom(&mut self, grid_left: f32, right: f32) {
        let Some(k) = self.roll.zoom.take() else { return };
        let centre = (grid_left + right) / 2.0;
        let mut zoom = |factor: f32| {
            let pivot = self.roll.x0 + ((centre - grid_left) / self.roll.ppt) as f64;
            self.roll.ppt = (self.roll.ppt * factor).clamp(0.002, 2.0);
            self.roll.x0 = pivot - ((centre - grid_left) / self.roll.ppt) as f64;
        };
        match k {
            0 => zoom(1.0 / 1.5),
            1 => zoom(1.5),
            _ => {
                // the whole piece, keeping the keys as they are
                let end = self.doc.project.end_tick().max(1) as f64;
                self.roll.x0 = 0.0;
                self.roll.ppt = ((right - grid_left - 20.0) / end as f32).max(0.002);
            }
        }
    }

    fn grid_lines(&self, painter: &egui::Painter, rect: Rect, v: View, t: &Tokens, fine: bool) {
        let p = &self.doc.project;
        let (bar, beat) = (p.bar_ticks() as f64, p.beat_ticks() as f64);
        let snap_t = self.settings.snap.ticks(p) as f64;
        let first = v.tick(rect.left()).max(0.0);
        let last = v.tick(rect.right());
        let step = if fine && snap_t * v.ppt as f64 > 7.0 {
            snap_t
        } else if beat * v.ppt as f64 > 6.0 {
            beat
        } else {
            bar
        };
        let mut tick = (first / step).floor() * step;
        while tick <= last {
            let x = v.x(tick);
            let on_bar = (tick / bar).fract().abs() < 1e-9;
            let on_beat = (tick / beat).fract().abs() < 1e-9;
            let (w, a) = if on_bar {
                (1.0, 0.55)
            } else if on_beat {
                (1.0, 0.25)
            } else {
                (1.0, 0.1)
            };
            if !on_bar && bar * (v.ppt as f64) < 14.0 {
                tick += step;
                continue;
            }
            painter.vline(x, rect.y_range(), Stroke::new(w, t.track.gamma_multiply(a)));
            tick += step;
        }
        // the end of the piece
        let ex = v.x(p.end_tick() as f64);
        if ex > rect.left() && ex < rect.right() {
            painter.rect_filled(Rect::from_min_max(pos2(ex, rect.top()), rect.max), 0.0, Color32::from_black_alpha(70));
        }
    }

    // ------------------------------------------------------------ ruler

    /// The playhead's strip: click to put it there, drag it (or anywhere along the
    /// strip) to scrub; nothing here touches the sections below.
    fn head_ui(&mut self, ui: &mut egui::Ui, rect: Rect, v: View, t: &Tokens) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, t.chrome);
        painter.text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, "Playhead", t.font(10.0), t.text_dim);
        painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, t.divider));
        let grid = Rect::from_min_max(pos2(v.left, rect.top()), rect.max);
        let resp = ui
            .interact(grid, ui.scope_id().with("playhead"), Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
            .on_hover_text("The playhead: click to move it, drag to scrub");
        let p = &self.doc.project;
        if let Some(pp) = resp.interact_pointer_pos()
            && (resp.dragged() || resp.clicked())
        {
            let tick = v.tick(pp.x).max(0.0).min(p.end_tick() as f64);
            let tick = if resp.clicked() { snap(tick, p.beat_ticks()) } else { tick as u32 };
            let secs = p.tick_secs(tick);
            self.seek(secs);
        }
    }

    fn ruler_ui(&mut self, ui: &mut egui::Ui, rect: Rect, tools: Rect, v: View, t: &Tokens) {
        let resp =
            ui.interact(Rect::from_min_max(pos2(v.left, rect.top()), rect.max), ui.scope_id().with("ruler"), Sense::click_and_drag());
        let p = &self.doc.project;
        let bar_t = p.bar_ticks();
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, t.chrome);
        let grid = Rect::from_min_max(pos2(v.left, rect.top()), rect.max);
        // loop
        if let Some((a, b)) = p.loop_bars {
            let r = Rect::from_min_max(pos2(v.x((a * bar_t) as f64), rect.top() + 22.0), pos2(v.x((b * bar_t) as f64), rect.bottom()));
            painter.rect_filled(r, 2.0, t.accent.gamma_multiply(0.35));
        }
        // bars
        let every = ((60.0 / (bar_t as f32 * v.ppt)).ceil() as u32).max(1);
        let first = (v.tick(grid.left()).max(0.0) / bar_t as f64) as u32;
        let last = (v.tick(grid.right()) / bar_t as f64) as u32 + 1;
        for b in first..=last {
            let x = v.x((b * bar_t) as f64);
            let major = b % every == 0;
            painter.vline(
                x,
                (rect.bottom() - if major { 12.0 } else { 6.0 })..=rect.bottom(),
                Stroke::new(1.0, t.text_dim.gamma_multiply(0.6)),
            );
            if major {
                painter.text(pos2(x + 3.0, rect.bottom() - 11.0), Align2::LEFT_CENTER, format!("{}", b + 1), t.font(10.5), t.text_label);
            }
        }
        // sections: a block each, from its start to the next
        let blocks = p.arrangement();
        let labels = dd_seq::project::block_labels(&blocks);
        let dragging = match &self.roll.drag {
            Some(Drag::SectionEnd { index, .. }) => Some(*index),
            _ => None,
        };
        let mut ends = Vec::new();
        let mut boxes = Vec::new();
        let mut at = 0u32;
        for (i, b) in blocks.iter().enumerate() {
            let (x0, x1) = (v.x((at * bar_t) as f64), v.x(((at + b.bars) * bar_t) as f64));
            let r = Rect::from_min_max(pos2(x0, rect.top() + 2.0), pos2(x1, rect.top() + 19.0));
            if b.part.is_some() || !b.name.is_empty() {
                let a = if dragging == Some(i) {
                    0.45
                } else if i % 2 == 0 {
                    0.22
                } else {
                    0.14
                };
                painter.rect_filled(r, 3.0, t.accent.gamma_multiply(a));
                painter.vline(x0, rect.top()..=rect.top() + 20.0, Stroke::new(2.0, t.accent));
                let label = format!("{} · {}", labels[i], b.bars);
                boxes.push((i, r));
                painter.with_clip_rect(r.intersect(rect)).text(
                    pos2(x0 + 5.0, rect.top() + 10.5),
                    Align2::LEFT_CENTER,
                    label,
                    t.semibold(11.0),
                    t.text,
                );
            }
            at += b.bars;
            ends.push((i, x1));
        }
        painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, t.divider));
        painter.text(pos2(rect.left() + 8.0, rect.top() + 10.0), Align2::LEFT_CENTER, "Sections", t.font(10.0), t.text_dim);
        painter.text(pos2(rect.left() + 8.0, rect.bottom() - 11.0), Align2::LEFT_CENTER, "Bars", t.font(10.0), t.text_dim);

        let bar_at = |x: f32| (v.tick(x).max(0.0) / bar_t as f64) as u32;
        // a section's name dragged before or after the others moves it, notes and all
        let moving = match &self.roll.drag {
            Some(Drag::SectionMove { index, .. }) => Some(*index),
            _ => None,
        };
        let mut move_to = None;
        // (what a click on a section's name asks for, done once the ruler is drawn: the
        // playhead, the loop cleared, and its right-click menu)
        let (mut box_seek, mut box_unloop, mut box_resps) = (None, false, Vec::new());
        if blocks.len() > 1 {
            for &(i, r) in &boxes {
                // a left drag moves the section; a click moves the playhead as anywhere on
                // the ruler; a right-click opens the section's menu
                let h = ui
                    .interact(r.intersect(grid), ui.scope_id().with(("section-move", i)), Sense::click_and_drag())
                    .on_hover_cursor(if moving.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                if h.drag_started_by(egui::PointerButton::Primary) {
                    self.roll.drag = Some(Drag::SectionMove { index: i, orig: blocks.clone() });
                }
                if h.clicked()
                    && let Some(pp) = h.interact_pointer_pos()
                {
                    box_seek = Some(p.tick_secs(snap(v.tick(pp.x), p.beat_ticks())));
                }
                box_unloop |= h.double_clicked();
                if h.secondary_clicked()
                    && let Some(pp) = h.interact_pointer_pos()
                {
                    self.roll.menu_bar = bar_at(pp.x);
                }
                box_resps.push(h.clone().on_hover_text("Drag to move this section before or after another; right-click for its menu"));
                if h.drag_stopped()
                    && let Some(Drag::SectionMove { index, orig }) = self.roll.drag.take()
                    && let Some(pp) = h.interact_pointer_pos()
                {
                    let (order, _) = move_slot(&orig, index, pp.x, |b| v.x((b * bar_t) as f64));
                    if order.iter().enumerate().any(|(k, o)| *o != k) {
                        move_to = Some((order, orig, index));
                    }
                }
            }
            // while dragging: the section under the pointer and where it would go
            if let (Some(i), Some(pp)) = (moving, ui.input(|inp| inp.pointer.latest_pos()))
                && let Some(&(_, r)) = boxes.iter().find(|(k, _)| *k == i)
            {
                let (_, x) = move_slot(&blocks, i, pp.x, |b| v.x((b * bar_t) as f64));
                painter.vline(x, rect.top()..=rect.top() + 21.0, Stroke::new(3.0, t.secondary));
                let o = ui.input(|inp| inp.pointer.press_origin()).map_or(0.0, |o| pp.x - o.x);
                let ghost = r.translate(vec2(o, 0.0));
                painter.rect_filled(ghost, 3.0, t.accent.gamma_multiply(0.55));
                painter.with_clip_rect(ghost.intersect(rect)).text(
                    pos2(ghost.left() + 5.0, rect.top() + 10.5),
                    Align2::LEFT_CENTER,
                    &labels[i],
                    t.semibold(11.0),
                    t.text,
                );
            }
        }
        // each section's own buttons, in their row above it: new notes, copy before, copy
        // after, delete (in a narrow section, shown while the pointer is over it)
        let can_regen = p.recipe.is_some() && p.plan().is_some();
        let can_delete = blocks.len() > 1;
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let mut act = None;
        let tp = ui.painter().with_clip_rect(tools);
        tp.rect_filled(tools, 0.0, t.chrome);
        tp.text(pos2(tools.left() + 8.0, tools.center().y), Align2::LEFT_CENTER, "Edit", t.font(10.0), t.text_dim);
        tp.hline(tools.x_range(), tools.bottom() - 0.5, Stroke::new(1.0, t.divider));
        let tools_grid = Rect::from_min_max(pos2(v.left, tools.top()), tools.max);
        let bp = tp.with_clip_rect(tools_grid);
        for &(i, r) in &boxes {
            bp.vline(r.left(), tools.top() + 3.0..=tools.bottom(), Stroke::new(1.0, t.accent.gamma_multiply(0.5)));
            let r = Rect::from_min_max(pos2(r.left(), tools.top()), pos2(r.right(), tools.bottom())).intersect(tools_grid);
            let wide = r.width() >= 4.0 * 17.0 + 10.0;
            let over = pointer.is_some_and(|pp| r.contains(pp) || boxes.iter().any(|(k, b)| *k == i && b.contains(pp)));
            if moving.is_some() || dragging.is_some() || r.width() < 4.0 * 17.0 || !(wide || over) {
                continue;
            }
            let name = &labels[i];
            let buttons = [
                (SectionIcon::Regenerate, can_regen, format!("New notes for this {name}, in the piece's style and key")),
                (SectionIcon::CopyBefore, true, format!("Copy this {name}, notes and all, in front of it")),
                (SectionIcon::CopyAfter, true, format!("Copy this {name}, notes and all, after it")),
                (SectionIcon::Delete, can_delete, format!("Take this {name} out, notes and all")),
            ];
            let mut x = r.right() - 4.0 - 4.0 * 17.0;
            for (icon, enabled, help) in buttons {
                let br = Rect::from_min_size(pos2(x, r.center().y - 7.5), vec2(15.0, 15.0));
                let resp = ui.interact(
                    br,
                    ui.scope_id().with(("section-btn", i, icon as u8)),
                    if enabled { Sense::click() } else { Sense::hover() },
                );
                if resp.hovered() && enabled {
                    bp.rect_filled(br, 3.0, t.hover);
                }
                let c = if !enabled {
                    t.text_disabled
                } else if resp.hovered() {
                    t.accent
                } else {
                    t.text
                };
                paint_section_icon(&bp, br.shrink(2.5), icon, c);
                let help = if enabled {
                    help
                } else if icon == SectionIcon::Delete {
                    "The only section can't be taken out".into()
                } else {
                    "Only a composed piece, every section a part, can have new notes written".into()
                };
                if resp.on_hover_text(help).clicked() {
                    act = Some(match icon {
                        SectionIcon::Regenerate => SectionAct::Regenerate(i),
                        SectionIcon::CopyBefore => SectionAct::Copy(i, false),
                        SectionIcon::CopyAfter => SectionAct::Copy(i, true),
                        SectionIcon::Delete => SectionAct::Delete(i),
                    });
                }
                x += 17.0;
            }
        }
        // each section's end can be dragged a whole bar at a time
        for (i, x) in ends {
            if x < grid.left() - 4.0 || x > grid.right() + 4.0 {
                continue;
            }
            let h = ui
                .interact(
                    Rect::from_min_max(pos2(x - 5.0, rect.top()), pos2(x + 5.0, rect.top() + 21.0)),
                    ui.scope_id().with(("section-end", i)),
                    Sense::drag(),
                )
                .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                .on_hover_text("Drag to lengthen or shorten this section, a bar at a time");
            if h.hovered() || dragging == Some(i) {
                painter.vline(x, rect.top()..=rect.top() + 20.0, Stroke::new(3.0, t.accent));
            }
            if h.drag_started() {
                let levels = self.doc.project.tracks.iter().map(|t| t.levels.clone()).collect();
                self.roll.drag = Some(Drag::SectionEnd { index: i, orig: blocks.clone(), levels });
            }
            if let (Some(Drag::SectionEnd { index, orig, levels }), Some(pp)) = (&self.roll.drag, h.interact_pointer_pos())
                && *index == i
            {
                let start: u32 = orig[..i].iter().map(|b| b.bars).sum();
                let end_bar = (v.tick(pp.x).max(0.0) / bar_t as f64).round() as u32;
                let mut fresh = orig.clone();
                fresh[i].bars = end_bar.saturating_sub(start).clamp(1, 999);
                if fresh != self.doc.project.arrangement() {
                    // from the arrangement as it was, so the levels move with their sections
                    self.doc.project.set_arrangement(orig);
                    for (t, l) in self.doc.project.tracks.iter_mut().zip(levels) {
                        t.levels = l.clone();
                    }
                    let origin: Vec<Option<usize>> = (0..fresh.len()).map(Some).collect();
                    self.doc.project.rearrange(&fresh, &origin);
                    self.status = format!("{}: {} bars", labels[i], fresh[i].bars);
                }
            }
            if h.drag_stopped()
                && let Some(Drag::SectionEnd { orig, levels, .. }) = self.roll.drag.take()
            {
                // an edited piece: its notes move with the sections, and the section is
                // written again to its new length (an untouched one is written again
                // whole, once the mouse is let go)
                let fresh = self.doc.project.arrangement();
                if fresh != orig && !self.doc.project.untouched() {
                    self.doc.project.set_arrangement(&orig);
                    for (t, l) in self.doc.project.tracks.iter_mut().zip(levels) {
                        t.levels = l;
                    }
                    let origin: Vec<Option<usize>> = (0..fresh.len()).map(Some).collect();
                    self.apply_arrangement(fresh, origin);
                }
            }
        }
        let shift = ui.input(|i| i.modifiers.shift);
        if resp.drag_started()
            && let Some(o) = ui.input(|i| i.pointer.press_origin())
        {
            self.roll.drag = Some(if shift { Drag::LoopSet { from_bar: bar_at(o.x) } } else { Drag::Scrub });
        }
        if let Some(pp) = resp.interact_pointer_pos() {
            match self.roll.drag {
                Some(Drag::Scrub) => {
                    let secs = self.doc.project.tick_secs(v.tick(pp.x).max(0.0) as u32);
                    self.seek(secs);
                }
                Some(Drag::LoopSet { from_bar }) => {
                    let b = bar_at(pp.x);
                    let (a, z) = (from_bar.min(b), from_bar.max(b) + 1);
                    self.doc.project.loop_bars = Some((a, z));
                }
                _ => {}
            }
        }
        if resp.clicked()
            && let Some(pp) = resp.interact_pointer_pos()
        {
            let secs = self.doc.project.tick_secs(snap(v.tick(pp.x), self.doc.project.beat_ticks()));
            self.seek(secs);
        }
        if resp.double_clicked() {
            self.doc.project.loop_bars = None;
        }
        if resp.drag_stopped() {
            self.roll.drag = None;
        }
        if resp.secondary_clicked()
            && let Some(pp) = resp.interact_pointer_pos()
        {
            self.roll.menu_bar = bar_at(pp.x);
        }
        let resp = resp.on_hover_text(
            "Click to move the playhead, drag the bar numbers to scrub, ⇧-drag to set the loop, double-click to clear it. Drag a section to move it before or after another, or its end to change its length; its buttons are in the row above. Right-click a section to rename it, change its part, write new notes or duplicate it.",
        );
        // stays open while its name is typed; closed when something is chosen
        for r in box_resps.iter().chain([&resp]) {
            egui::Popup::context_menu(r).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                if let Some(a) = self.ruler_menu(ui, &blocks) {
                    act = Some(a);
                }
            });
        }
        if let Some(secs) = box_seek {
            self.seek(secs);
        }
        if box_unloop {
            self.doc.project.loop_bars = None;
        }
        if let Some(a) = act {
            egui::Popup::close_all(ui.ctx());
            self.section_action(a);
        }
        if let Some((order, orig, index)) = move_to {
            let fresh: Vec<Block> = order.iter().map(|&k| orig[k].clone()).collect();
            let to = order.iter().position(|&k| k == index).unwrap_or(0);
            let moved = dd_seq::project::block_labels(&orig)[index].clone();
            self.apply_arrangement(fresh, order.iter().map(|&k| Some(k)).collect());
            let now = dd_seq::project::block_labels(&self.doc.project.arrangement());
            self.status = match (to.checked_sub(1).and_then(|k| now.get(k)), now.get(to + 1)) {
                (_, Some(next)) => format!("Moved {moved} before {next}"),
                (Some(prev), None) => format!("Moved {moved} after {prev}"),
                _ => format!("Moved {moved}"),
            };
        }
    }

    // ------------------------------------------------------------ arrangement

    fn arrangement_ui(&mut self, ui: &mut egui::Ui, rect: Rect, row_h: f32, v: View, t: &Tokens) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, t.inset);
        let grid = Rect::from_min_max(pos2(v.left, rect.top()), rect.max);
        self.grid_lines(&painter, grid, v, t, false);
        let p = &self.doc.project;
        let take = self.live.take.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|tk| (tk.track, tk.preview(p, self.heard())));
        let shown: Vec<usize> = (0..p.tracks.len()).filter(|&i| !p.tracks[i].ambience).collect();
        // each row's place: the selected track's taller
        let mut rows: Vec<Rect> = Vec::with_capacity(shown.len());
        let mut top = rect.top() + 2.0;
        for &i in &shown {
            let h = if i == self.sel { sel_row_h(row_h) } else { row_h };
            rows.push(Rect::from_min_max(pos2(rect.left(), top), pos2(rect.right(), top + h)));
            top += h;
        }
        let dragging = egui::DragAndDrop::payload::<crate::panels::TrackDrag>(ui.ctx()).map(|d| d.0);
        for (&i, &row) in shown.iter().zip(&rows) {
            let tr = &p.tracks[i];
            let row_h = row.height();
            let detail = i == self.sel;
            if detail || dragging == Some(i) {
                painter.rect_filled(row, 0.0, t.hover.gamma_multiply(0.6));
            }
            if detail {
                // a faint line at each C, to read the notes' pitch by
                let (lo, hi) = tr.notes.iter().fold((127u8, 0u8), |(a, b), n| (a.min(n.key), b.max(n.key)));
                let span = (hi.saturating_sub(lo)).max(12) as f32;
                for k in (lo..=hi).filter(|k| k % 12 == 0) {
                    let y = row.bottom() - 2.0 - (k - lo) as f32 / span * (row_h - 4.0);
                    painter.hline(grid.x_range(), y, Stroke::new(1.0, t.track.gamma_multiply(0.35)));
                }
            }
            let col = rgb(tr.color);
            let audible = p.audible(i);
            let col = if audible { col } else { col.gamma_multiply(0.3) };
            if row_h >= 9.0 {
                painter.text(pos2(rect.left() + 6.0, row.center().y), Align2::LEFT_CENTER, &tr.name, t.font((row_h - 3.0).min(11.0)), col);
            } else {
                painter.rect_filled(
                    Rect::from_min_size(pos2(rect.left() + 6.0, row.top() + 1.0), vec2(GUTTER - 14.0, row_h - 2.0)),
                    1.0,
                    col.gamma_multiply(0.6),
                );
            }
            let (lo, hi) = tr.notes.iter().fold((127u8, 0u8), |(a, b), n| (a.min(n.key), b.max(n.key)));
            let span = (hi.saturating_sub(lo)).max(12) as f32;
            for n in &tr.notes {
                let (x0, x1) = (v.x(n.start as f64), v.x(n.end() as f64));
                if x1 < grid.left() || x0 > grid.right() {
                    continue;
                }
                if detail {
                    // each note at its pitch, as thick as a semitone allows, brighter the harder it's played
                    let y = row.bottom() - 2.0 - (n.key.saturating_sub(lo)) as f32 / span * (row_h - 4.0);
                    let th = ((row_h - 4.0) / span).clamp(1.5, 3.0);
                    let c = col.gamma_multiply(0.45 + 0.55 * n.vel as f32 / 127.0);
                    painter.rect_filled(
                        Rect::from_min_max(pos2(x0.max(grid.left()), y - th / 2.0), pos2(x1.max(x0 + 2.0), y + th / 2.0)),
                        0.5,
                        c,
                    );
                } else {
                    let y = row.bottom() - 1.5 - (n.key.saturating_sub(lo)) as f32 / span * (row_h - 3.0);
                    painter.hline(x0.max(grid.left())..=x1.max(x0 + 1.5), y, Stroke::new(1.5, col));
                }
            }
            if let Some((ti, notes)) = &take
                && *ti == i
            {
                for n in notes {
                    painter.hline(v.x(n.start as f64)..=v.x(n.end() as f64), row.center().y, Stroke::new(2.0, t.alert));
                }
            }
        }
        let resp = ui.interact(rect, ui.scope_id().with("arrangement"), Sense::click());
        if resp.clicked()
            && let Some(pp) = resp.interact_pointer_pos()
            && let Some(k) = rows.iter().position(|r| r.y_range().contains(pp.y))
        {
            self.sel = shown[k];
        }
        resp.on_hover_text("Every track at a glance: click one to edit it; drag a name up or down to move the track");
        // drag a track by its name, up or down, to move it (the track list and mixer follow)
        for (&i, &row) in shown.iter().zip(&rows) {
            let name = Rect::from_min_max(row.min, pos2(v.left, row.max.y));
            let r = ui.interact(name, ui.scope_id().with(("arrangement-drag", i)), Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
            r.dnd_set_drag_payload(crate::panels::TrackDrag(i));
        }
        if let Some(from) = dragging {
            self.drop_track(ui, from, &rows, &shown, true, t);
        }
        painter.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t.divider));
    }

    // ------------------------------------------------------------ notes

    fn hit(&self, v: View, pos: Pos2) -> Option<(usize, bool)> {
        let tr = self.doc.project.tracks.get(self.sel)?;
        tr.notes.iter().enumerate().rev().find_map(|(i, n)| {
            let r = v.note_rect(n);
            r.expand2(vec2(0.0, 0.5)).contains(pos).then(|| {
                let edge = (r.width() * 0.25).clamp(3.0, 8.0);
                (i, pos.x > r.right() - edge)
            })
        })
    }

    fn notes_ui(&mut self, ui: &mut egui::Ui, rect: Rect, v: View, t: &Tokens) {
        let keys_rect = Rect::from_min_max(rect.min, pos2(v.left, rect.bottom()));
        let grid = Rect::from_min_max(pos2(v.left, rect.top()), rect.max);
        let painter = ui.painter().with_clip_rect(rect);
        let held = self.live.held();
        // rows
        let k_lo = v.key(rect.bottom()).clamp(0, 127) as u8;
        let k_hi = (v.key(rect.top()) + 1).clamp(0, 127) as u8;
        for k in k_lo..=k_hi {
            let y = v.y(k);
            let row = Rect::from_min_max(pos2(grid.left(), y), pos2(grid.right(), y + v.key_h));
            if is_black(k) {
                painter.rect_filled(row, 0.0, Color32::from_black_alpha(40));
            }
            if k % 12 == 0 {
                painter.hline(grid.x_range(), y + v.key_h, Stroke::new(1.0, t.track.gamma_multiply(0.45)));
            }
            // the keyboard
            let kr = Rect::from_min_max(pos2(keys_rect.left(), y), pos2(keys_rect.right() - 1.0, y + v.key_h));
            let down = held[k as usize] > 0 || self.roll.audition == Some(k);
            // white keys run the full width behind; black keys are shorter, on top
            painter.rect_filled(kr, 0.0, t.key_white);
            if !is_black(k) && matches!(k % 12, 4 | 11) {
                painter.hline(kr.x_range(), kr.top(), Stroke::new(1.0, t.key_line));
            }
            if is_black(k) {
                painter.hline(kr.x_range(), kr.center().y, Stroke::new(1.0, t.key_line));
                let br = Rect::from_min_max(kr.min, pos2(kr.left() + kr.width() * 0.62, kr.bottom()));
                painter.rect_filled(br, 1.5, if down { t.secondary } else { t.key_black });
            } else if down {
                painter.rect_filled(kr.shrink2(vec2(0.0, 0.5)), 1.5, t.accent);
            }
            if k % 12 == 0 && v.key_h >= 8.0 {
                painter.text(
                    pos2(kr.right() - 3.0, kr.center().y),
                    Align2::RIGHT_CENTER,
                    key_name(k),
                    t.mono((v.key_h - 2.0).min(10.0)),
                    t.key_line,
                );
            }
        }
        self.grid_lines(&painter, grid, v, t, true);
        let p = &self.doc.project;
        if let Some((a, b)) = p.loop_bars {
            let bt = p.bar_ticks() as f64;
            let r = Rect::from_min_max(pos2(v.x(a as f64 * bt), grid.top()), pos2(v.x(b as f64 * bt), grid.bottom()));
            painter.rect_filled(r, 0.0, t.accent.gamma_multiply(0.05));
        }
        let gp = painter.with_clip_rect(grid);
        // other tracks, faintly
        if self.settings.ghosts {
            for (i, tr) in p.tracks.iter().enumerate() {
                if i == self.sel || tr.source.is_drums() || tr.ambience {
                    continue;
                }
                let c = rgb(tr.color).gamma_multiply(0.16);
                for n in &tr.notes {
                    let r = v.note_rect(n);
                    if r.right() >= grid.left() && r.left() <= grid.right() && r.bottom() >= grid.top() && r.top() <= grid.bottom() {
                        gp.rect_filled(r, 1.5, c);
                    }
                }
            }
        }
        // this track
        if let Some(tr) = p.tracks.get(self.sel) {
            let base = rgb(tr.color);
            let visible =
                |r: Rect| !(r.right() < grid.left() || r.left() > grid.right() || r.bottom() < grid.top() || r.top() > grid.bottom());
            // what its dials do: notes left out (or varied) faded, notes added (or what
            // they were varied to) outlined; as written when all three are at rest
            let shaped = dd_seq::shape::shape_track(p, tr);
            // and what its Pachinko route lets through (faded too)
            let through = dd_seq::pachinko::passed(p, self.sel, &tr.notes);
            let added_through = dd_seq::pachinko::passed(p, self.sel, &shaped.added);
            for (n, _) in shaped.added.iter().zip(&added_through).filter(|(_, pass)| **pass) {
                let r = v.note_rect(n);
                if visible(r) {
                    gp.rect_filled(r, 2.0, base.gamma_multiply(0.12));
                    gp.rect_stroke(r, 2.0, Stroke::new(1.0, base.gamma_multiply(0.7)), StrokeKind::Inside);
                }
            }
            for (i, n) in tr.notes.iter().enumerate() {
                let r = v.note_rect(n);
                if !visible(r) {
                    continue;
                }
                let shade = 0.45 + 0.55 * n.vel as f32 / 127.0;
                let heard = shaped.kept.get(i).copied().unwrap_or(true) && through.get(i).copied().unwrap_or(true);
                let shade = if heard { shade } else { shade * 0.22 };
                gp.rect_filled(r, 2.0, base.gamma_multiply(shade));
                let sel = self.roll.selected.contains(&i);
                gp.rect_stroke(
                    r,
                    2.0,
                    Stroke::new(if sel { 1.5 } else { 1.0 }, if sel { Color32::WHITE } else { base.gamma_multiply(0.5) }),
                    StrokeKind::Inside,
                );
                if r.width() > 30.0 && v.key_h >= 10.0 {
                    gp.text(
                        pos2(r.left() + 3.0, r.center().y),
                        Align2::LEFT_CENTER,
                        key_name(n.key),
                        t.font((v.key_h - 3.0).min(10.0)),
                        Color32::from_black_alpha(180),
                    );
                }
            }
        }
        // the take being recorded
        if let Some(take) = self.live.take.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
            && take.track == self.sel
        {
            for n in take.preview(p, self.heard()) {
                gp.rect_stroke(v.note_rect(&n), 2.0, Stroke::new(1.5, t.alert), StrokeKind::Inside);
            }
        }
        if let Some(Drag::Band { from }) = &self.roll.drag
            && let Some(now) = ui.input(|i| i.pointer.hover_pos())
        {
            gp.rect_stroke(Rect::from_two_pos(*from, now), 0.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
            gp.rect_filled(Rect::from_two_pos(*from, now), 0.0, t.accent.gamma_multiply(0.08));
        }

        // the keyboard plays
        let kresp = ui.interact(keys_rect, ui.scope_id().with("roll-keys"), Sense::click_and_drag());
        let pressed_key =
            if kresp.is_pointer_button_down_on() { kresp.interact_pointer_pos().map(|pp| v.key(pp.y).clamp(0, 127) as u8) } else { None };
        if pressed_key != self.roll.audition {
            if let Some(k) = self.roll.audition {
                self.play_live(Msg::Off(k));
            }
            if let Some(k) = pressed_key {
                self.play_live(Msg::On(k, self.roll.last_vel));
            }
            self.roll.audition = pressed_key;
        }

        let resp = ui.interact(grid, ui.scope_id().with("roll"), Sense::click_and_drag());
        self.roll_mouse(ui, &resp, v);
        if resp.hovered() || resp.dragged() {
            self.roll_keys(ui);
        }
        if let Some(hp) = resp.hover_pos() {
            let k = v.key(hp.y).clamp(0, 127) as u8;
            let tick = snap_down(v.tick(hp.x), self.settings.snap.ticks(&self.doc.project));
            resp.on_hover_text_at_pointer(format!("{}  ·  {}", key_name(k), self.doc.project.position(tick)));
        }
    }

    fn roll_mouse(&mut self, ui: &egui::Ui, resp: &egui::Response, v: View) {
        let Some(track) = self.doc.project.tracks.get(self.sel) else { return };
        let grid_t = self.settings.snap.ticks(&self.doc.project);
        let (mods, origin) = ui.input(|i| (i.modifiers, i.pointer.press_origin()));
        let n_notes = track.notes.len();
        // delete
        if (resp.double_clicked() || resp.secondary_clicked())
            && let Some(pp) = resp.interact_pointer_pos()
            && let Some((i, _)) = self.hit(v, pp)
            && i < n_notes
        {
            self.doc.project.tracks[self.sel].notes.remove(i);
            self.roll.selected.clear();
            self.roll.drag = None;
            return;
        }
        if resp.drag_started()
            && let Some(o) = origin
        {
            match self.hit(v, o) {
                Some((i, edge)) => {
                    if !self.roll.selected.contains(&i) {
                        if !mods.shift {
                            self.roll.selected.clear();
                        }
                        self.roll.selected.insert(i);
                    }
                    let notes = &mut self.doc.project.tracks[self.sel].notes;
                    let anchor = notes[i];
                    if edge {
                        let orig = self.roll.selected.iter().map(|&j| (j, notes[j])).collect();
                        self.roll.drag = Some(Drag::Resize { orig, anchor });
                    } else {
                        if mods.alt {
                            // copy: drag the copies, leave the originals
                            let copies: Vec<Note> = self.roll.selected.iter().map(|&j| notes[j]).collect();
                            let first = notes.len();
                            notes.extend(copies);
                            self.roll.selected = (first..notes.len()).collect();
                        }
                        let orig = self.roll.selected.iter().map(|&j| (j, notes[j])).collect();
                        self.roll.drag = Some(Drag::Move { orig, anchor });
                        self.audition_note(anchor.key);
                    }
                }
                None if mods.shift || mods.command => {
                    if !mods.shift {
                        self.roll.selected.clear();
                    }
                    self.roll.drag = Some(Drag::Band { from: o });
                }
                None => {
                    // draw a note and drag out its length
                    let k = v.key(o.y).clamp(0, 127) as u8;
                    let start = snap_down(v.tick(o.x), grid_t);
                    let n = Note { start, len: grid_t, key: k, vel: self.roll.last_vel };
                    let notes = &mut self.doc.project.tracks[self.sel].notes;
                    notes.push(n);
                    let i = notes.len() - 1;
                    self.roll.selected = [i].into();
                    self.roll.drag = Some(Drag::Resize { orig: vec![(i, n)], anchor: n });
                    self.audition_note(k);
                }
            }
        }
        if resp.dragged()
            && let (Some(pp), Some(o)) = (resp.interact_pointer_pos(), origin)
        {
            let dt = v.tick(pp.x) - v.tick(o.x);
            let notes = &mut self.doc.project.tracks[self.sel].notes;
            match &self.roll.drag {
                Some(Drag::Move { orig, anchor }) => {
                    let new_start =
                        if mods.shift { (anchor.start as f64 + dt).max(0.0) as u32 } else { snap(anchor.start as f64 + dt, grid_t) };
                    let d = new_start as i64 - anchor.start as i64;
                    let dk = v.key(pp.y) - v.key(o.y);
                    let min_start = orig.iter().map(|(_, n)| n.start as i64).min().unwrap_or(0);
                    let d = d.max(-min_start);
                    let lo = orig.iter().map(|(_, n)| n.key as i32).min().unwrap_or(0);
                    let hi = orig.iter().map(|(_, n)| n.key as i32).max().unwrap_or(127);
                    let dk = dk.clamp(-lo, 127 - hi);
                    let before = notes.get(orig[0].0).map(|n| n.key);
                    for (j, n) in orig {
                        if let Some(x) = notes.get_mut(*j) {
                            x.start = (n.start as i64 + d) as u32;
                            x.key = (n.key as i32 + dk) as u8;
                        }
                    }
                    let after = notes.get(orig[0].0).map(|n| n.key);
                    if before != after
                        && let Some(k) = after
                    {
                        self.audition_note(k);
                    }
                }
                Some(Drag::Resize { orig, anchor }) => {
                    let end = if mods.shift { (anchor.end() as f64 + dt) as u32 } else { snap(anchor.end() as f64 + dt, grid_t) };
                    let d = end as i64 - anchor.end() as i64;
                    for (j, n) in orig {
                        if let Some(x) = notes.get_mut(*j) {
                            x.len = (n.len as i64 + d).max(grid_t.min(PPQ / 8) as i64) as u32;
                        }
                    }
                    self.roll.last_len = notes.get(orig[0].0).map_or(self.roll.last_len, |n| n.len);
                }
                Some(Drag::Band { from }) => {
                    let r = Rect::from_two_pos(*from, pp);
                    let base: BTreeSet<usize> = if mods.shift { self.roll.selected.clone() } else { BTreeSet::new() };
                    let inside: BTreeSet<usize> =
                        notes.iter().enumerate().filter(|(_, n)| r.intersects(v.note_rect(n))).map(|(i, _)| i).collect();
                    self.roll.selected = base.union(&inside).copied().collect();
                }
                _ => {}
            }
        }
        if resp.drag_stopped() {
            self.end_audition();
            self.roll.drag = None;
        }
        if resp.clicked()
            && let Some(pp) = resp.interact_pointer_pos()
        {
            match self.hit(v, pp) {
                Some((i, _)) => {
                    if mods.shift {
                        if !self.roll.selected.remove(&i) {
                            self.roll.selected.insert(i);
                        }
                    } else {
                        self.roll.selected = [i].into();
                    }
                    if let Some(n) = self.doc.project.tracks[self.sel].notes.get(i) {
                        self.roll.last_vel = n.vel;
                        self.roll.last_len = n.len;
                        self.audition_note(n.key);
                    }
                }
                None if !self.roll.selected.is_empty() && !mods.shift => self.roll.selected.clear(),
                None => {
                    let k = v.key(pp.y).clamp(0, 127) as u8;
                    let start = snap_down(v.tick(pp.x), grid_t);
                    let notes = &mut self.doc.project.tracks[self.sel].notes;
                    notes.push(Note { start, len: self.roll.last_len, key: k, vel: self.roll.last_vel });
                    self.roll.selected = [notes.len() - 1].into();
                    self.audition_note(k);
                }
            }
        }
        if !resp.is_pointer_button_down_on() && self.roll.drag.is_none() {
            self.end_audition();
        }
    }

    fn audition_note(&mut self, key: u8) {
        if self.playing() {
            return;
        }
        if let Some(k) = self.roll.audition.take() {
            self.play_live(Msg::Off(k));
        }
        self.play_live(Msg::On(key, self.roll.last_vel));
        self.roll.audition = Some(key);
    }

    fn end_audition(&mut self) {
        if let Some(k) = self.roll.audition.take() {
            self.play_live(Msg::Off(k));
        }
    }

    /// Keys that edit the selection while the pointer is over the roll.
    fn roll_keys(&mut self, ui: &egui::Ui) {
        if ui.ctx().memory(|m| m.focused().is_some()) {
            return;
        }
        let grid_t = self.settings.snap.ticks(&self.doc.project);
        let play_tick = self.doc.project.secs_tick(self.position().max(0.0));
        let events = ui.input(|i| i.events.clone());
        let Some(track) = self.doc.project.tracks.get_mut(self.sel) else { return };
        let sel: Vec<usize> = self.roll.selected.iter().copied().filter(|i| *i < track.notes.len()).collect();
        for e in events {
            match e {
                egui::Event::Copy | egui::Event::Cut => {
                    self.clipboard = sel.iter().map(|&i| track.notes[i]).collect();
                    if matches!(e, egui::Event::Cut) {
                        let s: BTreeSet<usize> = sel.iter().copied().collect();
                        let mut i = 0;
                        track.notes.retain(|_| {
                            i += 1;
                            !s.contains(&(i - 1))
                        });
                        self.roll.selected.clear();
                    }
                }
                egui::Event::Paste(_) if !self.clipboard.is_empty() => {
                    let first = self.clipboard.iter().map(|n| n.start).min().unwrap_or(0);
                    let at = snap(play_tick as f64, grid_t);
                    let base = track.notes.len();
                    for n in &self.clipboard {
                        track.notes.push(Note { start: n.start - first + at, ..*n });
                    }
                    self.roll.selected = (base..track.notes.len()).collect();
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } => {
                    let all_or_sel = || if sel.is_empty() { (0..track.notes.len()).collect::<Vec<_>>() } else { sel.clone() };
                    match key {
                        egui::Key::Delete | egui::Key::Backspace if !sel.is_empty() => {
                            let s: BTreeSet<usize> = sel.iter().copied().collect();
                            let mut i = 0;
                            track.notes.retain(|_| {
                                i += 1;
                                !s.contains(&(i - 1))
                            });
                            self.roll.selected.clear();
                        }
                        egui::Key::A if modifiers.command => self.roll.selected = (0..track.notes.len()).collect(),
                        egui::Key::D if modifiers.command && !sel.is_empty() => {
                            let lo = sel.iter().map(|&i| track.notes[i].start).min().unwrap_or(0);
                            let hi = sel.iter().map(|&i| track.notes[i].end()).max().unwrap_or(0);
                            let shift = (hi - lo).div_ceil(grid_t.max(1)) * grid_t.max(1);
                            let base = track.notes.len();
                            for &i in &sel {
                                let n = track.notes[i];
                                track.notes.push(Note { start: n.start + shift, ..n });
                            }
                            self.roll.selected = (base..track.notes.len()).collect();
                        }
                        egui::Key::ArrowUp | egui::Key::ArrowDown if !sel.is_empty() && !modifiers.command => {
                            let step = if modifiers.shift { 12 } else { 1 };
                            let d: i32 = if key == egui::Key::ArrowUp { step } else { -step };
                            for &i in &sel {
                                let n = &mut track.notes[i];
                                n.key = (n.key as i32 + d).clamp(0, 127) as u8;
                            }
                        }
                        egui::Key::ArrowLeft | egui::Key::ArrowRight if !sel.is_empty() && !modifiers.command => {
                            let d = grid_t as i64 * if key == egui::Key::ArrowRight { 1 } else { -1 };
                            if sel.iter().all(|&i| track.notes[i].start as i64 + d >= 0) {
                                for &i in &sel {
                                    track.notes[i].start = (track.notes[i].start as i64 + d) as u32;
                                }
                            }
                        }
                        egui::Key::Q if !modifiers.command => {
                            let idx = all_or_sel();
                            let mut ns: Vec<Note> = idx.iter().map(|&i| track.notes[i]).collect();
                            quantize_notes(&mut ns, grid_t, 1.0, modifiers.shift);
                            for (&i, n) in idx.iter().zip(ns) {
                                track.notes[i] = n;
                            }
                        }
                        egui::Key::Escape => self.roll.selected.clear(),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ lane

    fn lane_ui(&mut self, ui: &mut egui::Ui, rect: Rect, v: View, t: &Tokens) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, t.inset);
        painter.hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.divider));
        let grid = Rect::from_min_max(pos2(v.left, rect.top() + 4.0), pos2(rect.right(), rect.bottom() - 4.0));
        self.grid_lines(&painter, Rect::from_min_max(pos2(v.left, rect.top()), rect.max), v, t, false);
        // the lane picker
        let picker = Rect::from_min_size(pos2(rect.left() + 3.0, rect.top() + 6.0), vec2(GUTTER - 6.0, 20.0));
        let lane = self.roll.lane;
        ui.scope_builder(egui::UiBuilder::new().max_rect(picker), |ui| {
            egui::ComboBox::from_id_salt("lane")
                .width(GUTTER - 8.0)
                .selected_text(egui::RichText::new(short(lane)).font(t.font(10.0)))
                .show_ui(ui, |ui| {
                    for l in Lane::ALL {
                        ui.selectable_value(&mut self.roll.lane, l, l.label());
                    }
                });
        });
        if matches!(lane, Lane::Ctrl(_) | Lane::Volume)
            && ui
                .put(
                    Rect::from_min_size(pos2(rect.left() + 3.0, rect.top() + 30.0), vec2(GUTTER - 6.0, 18.0)),
                    egui::Button::new(egui::RichText::new("Clear").font(t.font(10.0))),
                )
                .on_hover_text(if lane == Lane::Volume {
                    "Set every bar back to the fader's level"
                } else {
                    "Remove every point of this controller from the track"
                })
                .clicked()
            && let Some(tr) = self.doc.project.tracks.get_mut(self.sel)
        {
            match lane {
                Lane::Ctrl(k) => tr.ctrls.retain(|c| c.kind != k),
                _ => tr.levels.clear(),
            }
        }
        let bar_t = self.doc.project.bar_ticks();
        let bars = self.doc.project.bars();
        let Some(tr) = self.doc.project.tracks.get(self.sel) else { return };
        let col = rgb(tr.color);
        let (lo, hi) = match lane {
            Lane::Ctrl(CtrlKind::Bend) => (-8192.0f32, 8191.0f32),
            _ => (0.0, 127.0),
        };
        let y_of = |val: f32| grid.bottom() - (val - lo) / (hi - lo) * grid.height();
        let val_of = |y: f32| (lo + (grid.bottom() - y) / grid.height() * (hi - lo)).clamp(lo, hi);
        match lane {
            Lane::Velocity => {
                for (i, n) in tr.notes.iter().enumerate() {
                    let x = v.x(n.start as f64);
                    if x < grid.left() - 2.0 || x > grid.right() {
                        continue;
                    }
                    let sel = self.roll.selected.contains(&i);
                    let c = if sel { Color32::WHITE } else { col };
                    painter.vline(x, y_of(n.vel as f32)..=grid.bottom(), Stroke::new(2.0, c.gamma_multiply(0.8)));
                    painter.circle_filled(pos2(x, y_of(n.vel as f32)), 2.5, c);
                }
            }
            Lane::Ctrl(kind) => {
                if kind == CtrlKind::Bend {
                    painter.hline(grid.x_range(), y_of(0.0), Stroke::new(1.0, t.track));
                }
                let mut pts: Vec<&Ctrl> = tr.ctrls.iter().filter(|c| c.kind == kind).collect();
                pts.sort_by_key(|c| c.tick);
                let mut last = (grid.left(), y_of(kind.rest() as f32));
                for c in &pts {
                    let x = v.x(c.tick as f64);
                    let y = y_of(c.value as f32);
                    painter.hline(last.0..=x, last.1, Stroke::new(1.5, col));
                    painter.vline(x, last.1.min(y)..=last.1.max(y), Stroke::new(1.5, col));
                    painter.circle_filled(pos2(x, y), 2.0, col);
                    last = (x, y);
                }
                painter.hline(last.0..=grid.right(), last.1, Stroke::new(1.5, col));
            }
            Lane::Volume => draw_levels(&painter, grid, &tr.levels, v, bar_t, bars, col, t),
        }
        let resp = ui.interact(grid, ui.scope_id().with("lane"), Sense::click_and_drag());
        if lane == Lane::Volume {
            self.volume_lane(self.sel, &resp, grid, v, val_of, bar_t, bars);
            return;
        }
        if (resp.dragged() || resp.clicked())
            && let Some(pp) = resp.interact_pointer_pos()
        {
            self.roll.drag = Some(Drag::Lane);
            let value = val_of(pp.y);
            let tick = v.tick(pp.x).max(0.0);
            let reach = (6.0 / v.ppt) as f64;
            let sel = self.roll.selected.clone();
            let p = &mut self.doc.project;
            let step = (p.beat_ticks() / 8).max(1);
            let tr = &mut p.tracks[self.sel];
            match lane {
                Lane::Velocity => {
                    for (i, n) in tr.notes.iter_mut().enumerate() {
                        if (n.start as f64 - tick).abs() <= reach && (sel.is_empty() || sel.contains(&i)) {
                            n.vel = (value.round() as u8).clamp(1, 127);
                            self.roll.last_vel = n.vel;
                        }
                    }
                }
                Lane::Ctrl(kind) => {
                    let at = snap(tick, step);
                    tr.ctrls.retain(|c| !(c.kind == kind && c.tick == at));
                    tr.ctrls.push(Ctrl { tick: at, kind, value: value.round() as i16 });
                    tr.ctrls.sort_by_key(|c| c.tick);
                }
                // drawn by volume_lane
                Lane::Volume => {}
            }
        }
        if resp.drag_stopped() {
            self.roll.drag = None;
        }
        resp.on_hover_text(match lane {
            Lane::Velocity => "Drag over notes to set how hard they're played (only the selected ones, if any)",
            _ => "Drag to draw the controller; it's played back and saved in the MIDI file",
        });
    }

    /// Drawing the selected track's volume: click or drag to set bars (dragging across
    /// bars sets each one it passes), right-click a bar to let it follow its neighbours.
    #[allow(clippy::too_many_arguments)]
    fn volume_lane(
        &mut self,
        track: usize,
        resp: &egui::Response,
        grid: Rect,
        v: View,
        val_of: impl Fn(f32) -> f32,
        bar_t: u32,
        bars: u32,
    ) {
        let bar_at = |x: f32| ((v.tick(x).max(0.0) / bar_t as f64).floor() as u32).min(bars.saturating_sub(1));
        let Some(tr) = self.doc.project.tracks.get_mut(track) else { return };
        if (resp.dragged() || resp.clicked())
            && let Some(pp) = resp.interact_pointer_pos()
        {
            self.roll.drag = Some(Drag::Lane);
            let (bar, value) = (bar_at(pp.x), val_of(pp.y).round());
            // fill the bars between this one and the last, so a quick sweep leaves no gaps
            let from = if resp.drag_started() || resp.clicked() { None } else { self.roll.lane_last };
            match from {
                Some((b0, v0)) if b0 != bar => {
                    let (lo, hi) = (b0.min(bar), b0.max(bar));
                    for b in lo..=hi {
                        let k = (b as f32 - b0 as f32) / (bar as f32 - b0 as f32);
                        set_level(&mut tr.levels, b, (v0 + (value - v0) * k).round().clamp(0.0, 127.0) as u8);
                    }
                }
                _ => set_level(&mut tr.levels, bar, value.clamp(0.0, 127.0) as u8),
            }
            self.roll.lane_last = Some((bar, value));
        }
        if resp.secondary_clicked()
            && let Some(pp) = resp.interact_pointer_pos()
        {
            let bar = bar_at(pp.x);
            tr.levels.retain(|l| l.bar != bar);
        }
        if resp.drag_stopped() {
            self.roll.drag = None;
            self.roll.lane_last = None;
        }
        let hint = "Drag to set the track's volume bar by bar (100 is the fader's level); it ramps between the bars you set and holds after the last. Right-click a bar to let it follow its neighbours.";
        match resp.hover_pos().filter(|p| grid.contains(*p)) {
            Some(p) => {
                let bar = bar_at(p.x);
                let val = level_at(&tr.levels, bar as f64);
                let db = 20.0 * level_gain(val).max(1e-6).log10();
                let set = if tr.levels.iter().any(|l| l.bar == bar) { "set" } else { "following its neighbours" };
                resp.clone().on_hover_text(format!("Bar {}: {:.0} ({db:+.1} dB), {set}\n\n{hint}", bar + 1, val));
            }
            None => {
                resp.clone().on_hover_text(hint);
            }
        }
    }
}

impl App {
    /// The beds of ambience, a volume row each under a heading: each bed's level bar by
    /// bar through the piece, drawn like the Volume lane (D71). Clicking a row's name picks
    /// that bed; dragging in it sets its bars.
    fn ambience_lanes_ui(&mut self, ui: &mut egui::Ui, rect: Rect, beds: &[usize], row_h: f32, v: View, t: &Tokens) {
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, t.chrome);
        painter.hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.divider));
        let head = Rect::from_min_size(rect.min, vec2(rect.width(), AMB_HEAD_H));
        painter.text(pos2(head.left() + 6.0, head.center().y), Align2::LEFT_CENTER, "Ambience", t.semibold(10.5), t.text_label);
        painter.text(
            pos2(v.left + 6.0, head.center().y),
            Align2::LEFT_CENTER,
            "each bed's volume through the piece: drag to set it bar by bar, right-click a bar to free it",
            t.font(10.0),
            t.text_dim,
        );
        let bar_t = self.doc.project.bar_ticks();
        let bars = self.doc.project.bars();
        let mut y = head.bottom();
        for &i in beds {
            let picked = self.roll.bed == Some(i);
            let h = if picked { row_h * 2.0 } else { row_h };
            let row = Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), h));
            y += h;
            if row.top() >= rect.bottom() {
                break;
            }
            let Some(tr) = self.doc.project.tracks.get(i) else { continue };
            let col = rgb(tr.color);
            let name = match tr.notes.first().and_then(|n| dd_dsp::rain::RainKind::of_key(n.key)) {
                Some(k) => k.short().to_string(),
                None => tr.name.clone(),
            };
            painter.rect_filled(row, 0.0, if picked { t.inset } else { t.chrome });
            painter.hline(row.x_range(), row.top(), Stroke::new(1.0, t.divider.gamma_multiply(0.6)));
            self.grid_lines(&painter, Rect::from_min_max(pos2(v.left, row.top()), row.max), v, t, false);
            let gutter = Rect::from_min_max(row.min, pos2(v.left, row.bottom()));
            painter.rect_filled(Rect::from_min_size(gutter.min, vec2(3.0, gutter.height())), 0.0, col);
            let muted = tr.strip.mute;
            painter.with_clip_rect(gutter.shrink2(vec2(2.0, 0.0))).text(
                pos2(gutter.left() + 8.0, gutter.center().y),
                Align2::LEFT_CENTER,
                &name,
                if picked { t.semibold(10.5) } else { t.font(10.5) },
                if muted { t.text_dim } else { t.text },
            );
            let grid = Rect::from_min_max(pos2(v.left, row.top() + 3.0), pos2(row.right(), row.bottom() - 3.0));
            draw_levels(&painter, grid, &tr.levels, v, bar_t, bars, col.gamma_multiply(if muted { 0.4 } else { 1.0 }), t);
            let g = ui.interact(gutter, ui.scope_id().with(("bed-name", i)), Sense::click()).on_hover_text(format!(
                "{name}: click to pick it (its row grows); its fader and mute are in the Ambience list on the left"
            ));
            if g.clicked() {
                self.roll.bed = if picked { None } else { Some(i) };
            }
            let resp = ui.interact(grid, ui.scope_id().with(("bed-lane", i)), Sense::click_and_drag());
            if resp.drag_started() || resp.clicked() {
                self.roll.bed = Some(i);
            }
            let val_of = |y: f32| ((grid.bottom() - y) / grid.height() * 127.0).clamp(0.0, 127.0);
            self.volume_lane(i, &resp, grid, v, val_of, bar_t, bars);
        }
    }
}

/// A track's bar levels as the volume lane draws them: the fader's level, then the
/// volume ramping from bar to bar, filled below, a dot at each bar set.
#[allow(clippy::too_many_arguments)]
fn draw_levels(
    painter: &egui::Painter,
    grid: Rect,
    levels: &[dd_seq::project::Level],
    v: View,
    bar_t: u32,
    bars: u32,
    col: Color32,
    t: &Tokens,
) {
    let y_of = |val: f32| grid.bottom() - val / 127.0 * grid.height();
    painter.hline(grid.x_range(), y_of(LEVEL_UNITY as f32), Stroke::new(1.0, t.track));
    let first = (v.tick(grid.left()).max(0.0) / bar_t as f64).floor() as u32;
    let last = ((v.tick(grid.right()) / bar_t as f64).ceil() as u32).min(bars);
    for b in first..last {
        let (x0, x1) = (v.x((b * bar_t) as f64), v.x(((b + 1) * bar_t) as f64));
        let (y0, y1) = (y_of(level_at(levels, b as f64)), y_of(level_at(levels, (b + 1) as f64)));
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(x0, y0), pos2(x1, y1), pos2(x1, grid.bottom()), pos2(x0, grid.bottom())],
            col.gamma_multiply(0.18),
            Stroke::NONE,
        ));
        painter.line_segment([pos2(x0, y0), pos2(x1, y1)], Stroke::new(1.5, col));
    }
    for l in levels.iter().filter(|l| l.bar >= first && l.bar < last) {
        painter.circle_filled(pos2(v.x((l.bar * bar_t) as f64), y_of(l.value as f32)), 3.0, col);
    }
}

/// The height of a bed's row: smaller as there are more of them, so the notes keep room.
fn bed_row_h(beds: usize) -> f32 {
    (96.0 / beds.max(1) as f32).clamp(16.0, 28.0)
}

/// The Ambience rows' heading.
const AMB_HEAD_H: f32 = 16.0;

fn short(l: Lane) -> String {
    match l {
        Lane::Velocity => "Vel".into(),
        Lane::Volume => "Vol".into(),
        Lane::Ctrl(CtrlKind::Cc(1)) => "Mod".into(),
        Lane::Ctrl(CtrlKind::Pressure) => "Touch".into(),
        Lane::Ctrl(CtrlKind::Bend) => "Bend".into(),
        Lane::Ctrl(CtrlKind::Cc(74)) => "Bright".into(),
        Lane::Ctrl(CtrlKind::Cc(11)) => "Expr".into(),
        Lane::Ctrl(k) => k.label(),
    }
}

/// The height of the selected track's row in the overview: three times the others', at
/// least 36 points, so its notes show in more detail.
fn sel_row_h(row_h: f32) -> f32 {
    (row_h * 3.0).max(36.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dragged section goes into the gap nearest where it's let go; a lead-in stays first.
    #[test]
    fn moving_a_section() {
        let blocks = vec![Block::new(Part::Intro, 2), Block::new(Part::Neon, 4), Block::new(Part::Swell, 4), Block::new(Part::Fade, 2)];
        let x = |b: u32| b as f32 * 10.0;
        // the Swell let go over the Intro's first half: first
        assert_eq!(move_slot(&blocks, 2, 5.0, x), (vec![2, 0, 1, 3], 0.0));
        // the Intro past the middle of the Neon: after it
        assert_eq!(move_slot(&blocks, 0, 45.0, x).0, vec![1, 0, 2, 3]);
        // past the end: last
        assert_eq!(move_slot(&blocks, 0, 200.0, x), (vec![1, 2, 3, 0], 120.0));
        // let go where it was: as it was
        assert_eq!(move_slot(&blocks, 1, 40.0, x).0, vec![0, 1, 2, 3]);
        let mut lead = blocks.clone();
        lead.insert(0, Block { name: String::new(), part: None, bars: 1, seed: None });
        assert_eq!(move_slot(&lead, 2, 0.0, x).0[0], 0);
    }
}
