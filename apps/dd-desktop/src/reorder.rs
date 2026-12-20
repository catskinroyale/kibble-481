//! Reordering the gallery's photos by hand (D34, D69): a pane of thumbnails in two rows,
//! the timeline above (dragged into the order the exports use, each with roughly when it
//! appears and for how long, as the score stands) and the folder's photos left out below,
//! dragged between the two. The pane's edges drag out to make the pictures bigger.
//! Thumbnails are read on a few background threads, small (`THUMB` pixels at most), so a
//! big folder opens at once and fills in.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use dd_gallery::resolve::PhotoOrder;
use dd_gallery::slideshow::{Crop, Format, Slideshow};
use dd_seq::project::Project;
use eframe::egui::{self, Color32, CursorIcon, Sense, Stroke, pos2, vec2};

use crate::theme::Tokens;

/// The longest side of a thumbnail, in pixels (enough for a pane dragged out large).
const THUMB: u32 = 512;
/// A tile's width at the pane's opening size, in points, and its picture's height.
const TILE_W: f32 = 168.0;
const PICTURE_H: f32 = 116.0;
/// The tile below its picture: the name and the timing.
const CAPTION_H: f32 = 40.0;
const GAP: f32 = 10.0;
/// The pane's size at which the tiles are as above, in points; they scale with it.
const REFERENCE: egui::Vec2 = vec2(1100.0, 720.0);
/// The smallest pane, in points.
const MIN_SIZE: egui::Vec2 = vec2(560.0, 420.0);

/// What the pane asks of the app when it closes.
pub enum Outcome {
    /// Keep this order, and leave these out.
    Save {
        order: Vec<PathBuf>,
        left_out: Vec<PathBuf>,
        /// The video's shape as the pane was left, and the photos' crops for a short.
        format: Format,
        crops: std::collections::BTreeMap<String, Crop>,
    },
    Cancel,
}

/// The pane's two rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// The photos in the timeline, in order.
    Timeline,
    /// The folder's photos not in it.
    LeftOut,
}

/// A tile being dragged: its row and place.
#[derive(Clone, Copy, Debug)]
struct Pick {
    row: Row,
    i: usize,
}

/// The photos of both rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    pub timeline: Vec<PathBuf>,
    pub left_out: Vec<PathBuf>,
}

impl Rows {
    fn row(&self, r: Row) -> &Vec<PathBuf> {
        match r {
            Row::Timeline => &self.timeline,
            Row::LeftOut => &self.left_out,
        }
    }

    fn row_mut(&mut self, r: Row) -> &mut Vec<PathBuf> {
        match r {
            Row::Timeline => &mut self.timeline,
            Row::LeftOut => &mut self.left_out,
        }
    }

    /// Move the photo at `from` to land before the one at `to` (a row's end at its
    /// length), in its own row or the other; where it lands.
    fn move_to(&mut self, from: (Row, usize), to: (Row, usize)) -> Option<(Row, usize)> {
        if from.1 >= self.row(from.0).len() {
            return None;
        }
        if from.0 == to.0 {
            return Some((to.0, move_photo(self.row_mut(from.0), from.1, to.1)));
        }
        let p = self.row_mut(from.0).remove(from.1);
        let dst = self.row_mut(to.0);
        let at = to.1.min(dst.len());
        dst.insert(at, p);
        Some((to.0, at))
    }

    /// Which row a photo is in, and where.
    fn find(&self, p: &Path) -> Option<(Row, usize)> {
        [Row::Timeline, Row::LeftOut].into_iter().find_map(|r| self.row(r).iter().position(|q| q == p).map(|i| (r, i)))
    }

    /// The folder as listed now: photos no longer there go, new ones join the end of the
    /// timeline (as the exports would show them); the new ones.
    fn refresh(&mut self, listed: &[PathBuf]) -> Vec<PathBuf> {
        self.timeline.retain(|p| listed.contains(p));
        self.left_out.retain(|p| listed.contains(p));
        let new: Vec<PathBuf> = listed.iter().filter(|p| self.find(p).is_none()).cloned().collect();
        self.timeline.extend(new.iter().cloned());
        new
    }
}

/// Something asked of a tile from its menu.
enum Ask {
    Front(Row, usize),
    End(Row, usize),
    Swap(Row, usize),
}

/// What the rows report back from a frame.
#[derive(Default)]
struct Events {
    clicked: Option<PathBuf>,
    dropped: Option<((Row, usize), (Row, usize))>,
    ask: Option<Ask>,
    /// A photo's crop moved or resized (its file name), or set back to the middle.
    crop: Option<(String, Option<Crop>)>,
}

/// Where the images fall in the score as it stands, for so many photos: each one's start
/// and end, and how many the score holds.
struct Timing {
    photos: usize,
    spans: Vec<(f64, f64)>,
    shown: usize,
}

pub struct Reorder {
    rows: Rows,
    /// The folder, and its listing by name or date (for Folder order, and to look again).
    folder: PathBuf,
    base: PhotoOrder,
    folder_order: Vec<PathBuf>,
    /// The piece and the gallery's settings, for the timings.
    project: Project,
    gallery: Slideshow,
    timing: Option<Timing>,
    thumbs: HashMap<PathBuf, Option<egui::TextureHandle>>,
    tx: Sender<(PathBuf, Option<egui::ColorImage>)>,
    rx: Receiver<(PathBuf, Option<egui::ColorImage>)>,
    /// The tile last clicked, for the buttons and the keys.
    selected: Option<PathBuf>,
    /// The pane's size, once it has opened.
    size: Option<egui::Vec2>,
    /// The share of the rows' height the timeline has.
    split: f32,
    /// A line on what looking in the folder again found.
    note: Option<String>,
    /// Short mode: a 9:16 crop over each picture, moved and resized by dragging (D72).
    short: bool,
    /// The photos' crops, by file name.
    crops: std::collections::BTreeMap<String, Crop>,
}

impl Reorder {
    /// Open on `rows` (the timeline as the exports have it now, and the photos left out),
    /// the folder `folder` listed by `base` (name or date) as `folder_order`.
    pub fn new(
        ctx: &egui::Context,
        rows: Rows,
        folder: PathBuf,
        base: PhotoOrder,
        folder_order: Vec<PathBuf>,
        project: Project,
        gallery: Slideshow,
    ) -> Reorder {
        let (tx, rx) = channel();
        let (short, crops) = (gallery.format == Format::Short, gallery.crops.clone());
        let r = Reorder {
            rows,
            folder,
            base,
            folder_order,
            project,
            gallery,
            timing: None,
            thumbs: HashMap::new(),
            tx,
            rx,
            selected: None,
            size: None,
            split: 0.66,
            note: None,
            short,
            crops,
        };
        let all: Vec<PathBuf> = r.rows.timeline.iter().chain(&r.rows.left_out).cloned().collect();
        r.fetch(ctx, all);
        r
    }

    /// Read these photos' thumbnails on a few background threads.
    fn fetch(&self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let workers = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 4)).min(paths.len());
        let queue = Arc::new(Mutex::new(paths.into_iter().collect::<VecDeque<_>>()));
        for _ in 0..workers {
            let (queue, tx, ctx) = (queue.clone(), self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                while let Some(path) = queue.lock().ok().and_then(|mut q| q.pop_front()) {
                    let img = thumbnail(&path);
                    if tx.send((path, img)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    /// The timings for the timeline as it stands (worked out again when its count changes).
    fn timing(&mut self) -> &Timing {
        let n = self.rows.timeline.len();
        if self.timing.as_ref().is_none_or(|t| t.photos != n) {
            let plan = dd_gallery::doc::plan(&self.project, &self.gallery, Some(n));
            self.timing = Some(Timing { photos: n, spans: plan.spans().collect(), shown: plan.images as usize });
        }
        self.timing.as_ref().expect("just set")
    }

    /// Look in the folder again: new photos join the timeline's end, those gone go.
    fn look_again(&mut self, ctx: &egui::Context) {
        match dd_gallery::resolve::photos(&self.folder, self.base) {
            Ok(listed) => {
                let new = self.rows.refresh(&listed);
                self.note = Some(match new.len() {
                    0 => "Nothing new in the folder".into(),
                    1 => "1 new photo, at the timeline's end".into(),
                    n => format!("{n} new photos, at the timeline's end"),
                });
                self.folder_order = listed;
                if self.selected.as_ref().is_some_and(|p| self.rows.find(p).is_none()) {
                    self.selected = None;
                }
                self.fetch(ctx, new);
            }
            Err(e) => self.note = Some(e),
        }
    }

    /// Draw the pane; `Some` once it's saved or cancelled.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Outcome> {
        while let Ok((path, img)) = self.rx.try_recv() {
            let tex = img.map(|i| ctx.load_texture(format!("thumb {}", path.display()), i, egui::TextureOptions::LINEAR));
            self.thumbs.insert(path, tex);
        }
        let t = Tokens::get(ctx);
        let screen = ctx.content_rect();
        let most = vec2((screen.width() - 24.0).max(MIN_SIZE.x), (screen.height() - 24.0).max(MIN_SIZE.y));
        // (opening at the size it was last left at, else with room to drag it out)
        let remembered = egui::Id::unique("reorder-photos-size");
        let size = self
            .size
            .or_else(|| ctx.data(|d| d.get_temp::<egui::Vec2>(remembered)))
            .unwrap_or(vec2((screen.width() * 0.7).min(1200.0), (screen.height() * 0.75).min(800.0)))
            .clamp(MIN_SIZE, most);
        self.size = Some(size);
        ctx.data_mut(|d| d.insert_temp(remembered, size));
        // dragged out, the pictures grow with the pane
        let scale = ((size.x / REFERENCE.x + size.y / REFERENCE.y) / 2.0).clamp(0.6, 3.0);
        let tile = vec2(TILE_W * scale, PICTURE_H * scale + CAPTION_H);
        let timing = self.timing();
        let (spans, shown, n) = (timing.spans.clone(), timing.shown, timing.photos);
        let mut outcome = None;
        let mut ev = Events::default();
        let mut resized = egui::Vec2::ZERO;
        egui::Modal::new(egui::Id::unique("reorder-photos")).show(ctx, |ui| {
            ui.set_width(size.x);
            ui.set_height(size.y);
            ui.horizontal(|ui| {
                ui.heading("Reorder images");
                let left = self.rows.left_out.len();
                ui.label(egui::RichText::new(format!("{n} in the timeline  ·  {left} left out")).color(t.text_dim));
                ui.add_space(12.0);
                for (f, help) in [
                    (Format::Original, "The photos whole, as the Original video shows them"),
                    (
                        Format::Short,
                        "A YouTube short, upright (9:16): a crop over each picture shows what the short keeps. \
                         Drag a crop to move it, its corners to resize it; double-click it for the middle again",
                    ),
                ] {
                    if ui.selectable_label(self.short == (f == Format::Short), f.label()).on_hover_text(help).clicked() {
                        self.short = f == Format::Short;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("Drag the pane's edges to make the pictures bigger").font(t.font(10.5)).color(t.text_dim));
                });
            });
            if n > shown {
                ui.label(
                    egui::RichText::new(format!(
                        "The score holds {shown} images, so the last {} won't be shown: leave some out, or lengthen the score",
                        n - shown
                    ))
                    .font(t.font(11.0))
                    .color(t.caution),
                );
            } else if self.short {
                ui.label(
                    egui::RichText::new(
                        "Short: drag a crop to move it, a corner to resize it, double-click it for the middle; drag a picture by its name to reorder",
                    )
                    .font(t.font(11.0))
                    .color(t.accent),
                );
            } else {
                ui.label(
                    egui::RichText::new("Under each picture: about when it appears, and for how long, in the score as it stands")
                        .font(t.font(11.0))
                        .color(t.text_dim),
                );
            }
            ui.add_space(4.0);
            // the rows share what's left, above the buttons
            const FOOTER: f32 = 44.0;
            const SPLITTER: f32 = 12.0;
            const LABEL: f32 = 20.0;
            let rows_h = (ui.available_height() - FOOTER - SPLITTER - LABEL).max(160.0);
            let top_h = (rows_h * self.split).round();
            self.row_ui(ui, &t, Row::Timeline, top_h, tile, scale, &spans, shown, &mut ev);
            // the bar between the rows drags to share their height
            let (bar, resp) = ui.allocate_exact_size(vec2(ui.available_width(), SPLITTER), Sense::drag());
            let resp = resp.on_hover_cursor(CursorIcon::ResizeVertical).on_hover_text("Drag to give either row more room");
            let hot = resp.hovered() || resp.dragged();
            ui.painter().line_segment(
                [pos2(bar.center().x - 30.0, bar.center().y), pos2(bar.center().x + 30.0, bar.center().y)],
                Stroke::new(if hot { 4.0 } else { 3.0 }, if hot { t.accent } else { t.thumb }),
            );
            if resp.dragged() {
                self.split = ((top_h + resp.drag_delta().y) / rows_h).clamp(0.25, 0.85);
            }
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Left out").strong());
                ui.label(
                    egui::RichText::new(
                        "Photos in the folder that aren't in the timeline: drag them up to put them in, or down here to take them out",
                    )
                    .font(t.font(10.5))
                    .color(t.text_dim),
                );
            });
            let bottom_h = (rows_h - top_h).max(80.0);
            self.row_ui(ui, &t, Row::LeftOut, bottom_h, tile, scale, &spans, shown, &mut ev);
            ui.add_space(6.0);
            ui.horizontal(|ui| self.footer(ui, &mut outcome));
            resized = drag_edges(ui, &t);
        });
        if resized != egui::Vec2::ZERO {
            // (the pane stays centred, so each edge moves half what the size does)
            self.size = Some((size + resized * 2.0).clamp(MIN_SIZE, most));
        }
        if let Some(p) = ev.clicked {
            self.selected = Some(p);
        }
        match ev.crop {
            Some((name, Some(c))) => {
                self.crops.insert(name, c);
            }
            Some((name, None)) => {
                self.crops.remove(&name);
            }
            None => {}
        }
        let moved = match ev.ask {
            Some(Ask::Front(r, i)) => self.rows.move_to((r, i), (r, 0)),
            Some(Ask::End(r, i)) => self.rows.move_to((r, i), (r, usize::MAX)),
            Some(Ask::Swap(r, i)) => self.rows.move_to((r, i), (other(r), usize::MAX)),
            None => ev.dropped.and_then(|(from, to)| self.rows.move_to(from, to)),
        };
        if let Some((r, i)) = moved {
            self.selected = self.rows.row(r).get(i).cloned();
        }
        self.keys(ctx);
        outcome
    }

    /// The arrow keys move the selected picture along the timeline; Delete takes it out,
    /// Return puts one left out back in.
    fn keys(&mut self, ctx: &egui::Context) {
        let Some(at) = self.selected.as_ref().and_then(|p| self.rows.find(p)) else { return };
        let (l, r, del, ret) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                i.key_pressed(egui::Key::Enter),
            )
        });
        let len = self.rows.row(at.0).len();
        if l && at.1 > 0 {
            self.rows.move_to(at, (at.0, at.1 - 1));
        } else if r && at.1 + 1 < len {
            self.rows.move_to(at, (at.0, at.1 + 2));
        } else if (del && at.0 == Row::Timeline) || (ret && at.0 == Row::LeftOut) {
            self.rows.move_to(at, (other(at.0), usize::MAX));
        }
    }

    /// The buttons under the rows.
    fn footer(&mut self, ui: &mut egui::Ui, outcome: &mut Option<Outcome>) {
        let at = self.selected.as_ref().and_then(|p| self.rows.find(p));
        let in_line = at.filter(|a| a.0 == Row::Timeline);
        if ui
            .add_enabled(in_line.is_some_and(|a| a.1 > 0), egui::Button::new("Move to front"))
            .on_hover_text("The picture clicked last, first")
            .clicked()
            && let Some(a) = in_line
        {
            self.rows.move_to(a, (Row::Timeline, 0));
        }
        if ui.add_enabled(in_line.is_some(), egui::Button::new("Move to end")).clicked()
            && let Some(a) = in_line
        {
            self.rows.move_to(a, (Row::Timeline, usize::MAX));
        }
        let (label, tip) = match at {
            Some((Row::LeftOut, _)) => ("Put back", "Back into the timeline, at its end (or press Return)"),
            _ => ("Leave out", "Take the picture clicked last out of the timeline (or press Delete)"),
        };
        if ui.add_enabled(at.is_some(), egui::Button::new(label)).on_hover_text(tip).clicked()
            && let Some(a) = at
        {
            self.rows.move_to(a, (other(a.0), usize::MAX));
        }
        if ui.button("Folder order").on_hover_text("The timeline back in the folder's order, by name or date").clicked() {
            let rows = &mut self.rows;
            rows.timeline = self.folder_order.iter().filter(|p| rows.timeline.contains(p)).cloned().collect();
        }
        if ui
            .button("Look in the folder again")
            .on_hover_text(format!("Photos put in {} since: they join the timeline's end", self.folder.display()))
            .clicked()
        {
            let ctx = ui.ctx().clone();
            self.look_again(&ctx);
        }
        if let Some(n) = &self.note {
            ui.label(egui::RichText::new(n).font(Tokens::get(ui.ctx()).font(10.5)).color(Tokens::get(ui.ctx()).text_dim));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!self.rows.timeline.is_empty(), egui::Button::new(egui::RichText::new("Save and close").strong()))
                .on_disabled_hover_text("Put at least one photo in the timeline")
                .clicked()
            {
                // (the crops of photos still in the folder)
                let names: std::collections::HashSet<String> = self
                    .rows
                    .timeline
                    .iter()
                    .chain(&self.rows.left_out)
                    .filter_map(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .collect();
                let crops = self.crops.iter().filter(|(k, _)| names.contains(*k)).map(|(k, c)| (k.clone(), *c)).collect();
                let format = if self.short { Format::Short } else { Format::Original };
                *outcome = Some(Outcome::Save { order: self.rows.timeline.clone(), left_out: self.rows.left_out.clone(), format, crops });
            }
            if ui.button("Cancel").clicked() {
                *outcome = Some(Outcome::Cancel);
            }
        });
    }

    /// One row: its tiles, wrapped into as many lines as fit, in a scrolling area of
    /// height `h` that takes a photo dropped on its empty space at its end.
    #[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
    fn row_ui(
        &self,
        ui: &mut egui::Ui,
        t: &Tokens,
        row: Row,
        h: f32,
        tile: egui::Vec2,
        scale: f32,
        spans: &[(f64, f64)],
        shown: usize,
        ev: &mut Events,
    ) {
        // (taken before the tiles, so they lie over it and get a drop first)
        let (rect, zone) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        ui.painter().rect_filled(rect, 6.0, t.canvas);
        let paths = self.rows.row(row);
        let len = paths.len();
        let mut over_tile = false;
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(8.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::ScrollArea::vertical().id_salt(("reorder-row", row as u8)).auto_shrink([false, false]).show(&mut inner, |ui| {
            if paths.is_empty() {
                let empty = match row {
                    Row::Timeline => "No photos in the timeline: drag some up from below",
                    Row::LeftOut => "None left out: drag a photo here to take it out of the timeline",
                };
                ui.label(egui::RichText::new(empty).color(t.text_dim));
            }
            // rows of as many tiles as fit (laid out by hand: each tile is its own drag
            // source, which a wrapping layout doesn't wrap)
            let cols = (((ui.available_width() + GAP) / (tile.x + GAP)).floor() as usize).max(1);
            ui.spacing_mut().item_spacing = vec2(GAP, GAP);
            for line in 0..len.div_ceil(cols) {
                ui.horizontal(|ui| {
                    for i in line * cols..((line + 1) * cols).min(len) {
                        let path = &paths[i];
                        let caption = match row {
                            Row::Timeline if i < shown => spans.get(i).map(|&(a, b)| {
                                (
                                    format!("{}  ·  {} s", clock(a), (b - a).round() as u32),
                                    t.text_label,
                                    format!(
                                        "Appears about {} into the score, on screen for about {} seconds",
                                        clock(a),
                                        (b - a).round() as u32
                                    ),
                                )
                            }),
                            Row::Timeline => Some((
                                "Not shown".to_string(),
                                t.caution,
                                format!("The score holds {shown} images: this one comes after them"),
                            )),
                            Row::LeftOut => None,
                        };
                        let look = Look {
                            badge: (row == Row::Timeline).then_some(i),
                            selected: self.selected.as_ref() == Some(path),
                            dim: row == Row::LeftOut || i >= shown,
                        };
                        let thumb = self.thumbs.get(path);
                        let r = ui
                            .dnd_drag_source(egui::Id::unique(("reorder-tile", path)), Pick { row, i }, |ui| {
                                tile_ui(ui, t, tile, scale, path, thumb, &look, caption.as_ref())
                            })
                            .inner;
                        if r.clicked() {
                            ev.clicked = Some(path.clone());
                        }
                        // the short's crop, over the picture (on top, so it takes its drags)
                        if self.short
                            && let Some(Some(tex)) = thumb
                        {
                            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                            if let Some(c) = crop_ui(ui, t, r.rect, scale, tex, self.crops.get(&name).copied(), path) {
                                ev.crop = Some((name, c));
                            }
                        }
                        r.context_menu(|ui| {
                            if row == Row::Timeline {
                                if ui.button("Move to the front").clicked() {
                                    ev.ask = Some(Ask::Front(row, i));
                                    ui.close();
                                }
                                if ui.button("Move to the end").clicked() {
                                    ev.ask = Some(Ask::End(row, i));
                                    ui.close();
                                }
                            }
                            let swap = if row == Row::Timeline { "Leave out" } else { "Put back in the timeline" };
                            if ui.button(swap).clicked() {
                                ev.ask = Some(Ask::Swap(row, i));
                                ui.close();
                            }
                        });
                        // where a dragged picture would land: before this one, or after it
                        let after = ui.input(|inp| inp.pointer.interact_pos()).is_some_and(|p| p.x > r.rect.center().x);
                        if let Some(from) = r.dnd_hover_payload::<Pick>() {
                            over_tile = true;
                            if from.row != row || from.i != i {
                                let x = if after { r.rect.right() + GAP / 2.0 } else { r.rect.left() - GAP / 2.0 };
                                ui.painter().line_segment([pos2(x, r.rect.top()), pos2(x, r.rect.bottom())], Stroke::new(3.0, t.accent));
                            }
                        }
                        if let Some(from) = r.dnd_release_payload::<Pick>() {
                            ev.dropped = Some(((from.row, from.i), (row, if after { i + 1 } else { i })));
                        }
                    }
                });
            }
        });
        // dropped on the row's empty space: at its end
        if zone.dnd_hover_payload::<Pick>().is_some() && !over_tile {
            ui.painter().rect_stroke(rect, 6.0, Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
        }
        if let Some(from) = zone.dnd_release_payload::<Pick>() {
            ev.dropped = Some(((from.row, from.i), (row, len)));
        }
    }
}

/// The other row.
fn other(r: Row) -> Row {
    match r {
        Row::Timeline => Row::LeftOut,
        Row::LeftOut => Row::Timeline,
    }
}

/// Minutes and seconds.
fn clock(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Bars along the pane's right and bottom edges and a grip at its corner, dragged to
/// size it; how far they were dragged.
fn drag_edges(ui: &mut egui::Ui, t: &Tokens) -> egui::Vec2 {
    let r = ui.min_rect();
    let reach = 7.0;
    let edges = [
        (
            egui::Rect::from_min_max(pos2(r.right() - 1.0, r.top()), pos2(r.right() + reach, r.bottom() - 12.0)),
            vec2(1.0, 0.0),
            CursorIcon::ResizeHorizontal,
        ),
        (
            egui::Rect::from_min_max(pos2(r.left(), r.bottom() - 1.0), pos2(r.right() - 12.0, r.bottom() + reach)),
            vec2(0.0, 1.0),
            CursorIcon::ResizeVertical,
        ),
        (
            egui::Rect::from_min_max(pos2(r.right() - 12.0, r.bottom() - 12.0), pos2(r.right() + reach, r.bottom() + reach)),
            vec2(1.0, 1.0),
            CursorIcon::ResizeNwSe,
        ),
    ];
    let mut moved = egui::Vec2::ZERO;
    for (k, (rect, axes, cursor)) in edges.into_iter().enumerate() {
        let resp = ui.interact(rect, egui::Id::unique(("reorder-edge", k)), Sense::drag()).on_hover_cursor(cursor);
        let hot = resp.hovered() || resp.dragged();
        let c = if hot { t.accent } else { t.thumb };
        let p = ui.painter();
        match k {
            0 => {
                p.line_segment(
                    [pos2(r.right() + 3.0, r.center().y - 24.0), pos2(r.right() + 3.0, r.center().y + 24.0)],
                    Stroke::new(3.0, c),
                );
            }
            1 => {
                p.line_segment(
                    [pos2(r.center().x - 24.0, r.bottom() + 3.0), pos2(r.center().x + 24.0, r.bottom() + 3.0)],
                    Stroke::new(3.0, c),
                );
            }
            _ => {
                let o = pos2(r.right() + 3.0, r.bottom() + 3.0);
                for d in [6.0, 11.0, 16.0] {
                    p.line_segment([o - vec2(d, 0.0), o - vec2(0.0, d)], Stroke::new(1.5, c));
                }
            }
        }
        if resp.dragged() {
            moved += resp.drag_delta() * axes;
        }
    }
    moved
}

/// How a tile is drawn.
struct Look {
    /// Its place in the timeline.
    badge: Option<usize>,
    selected: bool,
    /// Left out, or past what the score holds.
    dim: bool,
}

/// Move the photo at `from` to land before the one at `to` (the end at `len`); where it
/// lands.
fn move_photo(order: &mut Vec<PathBuf>, from: usize, to: usize) -> usize {
    if from >= order.len() {
        return from;
    }
    let p = order.remove(from);
    let to = if to > from { to - 1 } else { to }.min(order.len());
    order.insert(to, p);
    to
}

/// One picture: its thumbnail, fitted, its place, its name and when it plays.
#[allow(clippy::too_many_arguments)]
fn tile_ui(
    ui: &mut egui::Ui,
    t: &Tokens,
    size: egui::Vec2,
    scale: f32,
    path: &Path,
    thumb: Option<&Option<egui::TextureHandle>>,
    look: &Look,
    caption: Option<&(String, Color32, String)>,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    p.rect_filled(
        rect,
        6.0,
        if look.selected {
            t.pressed
        } else if hovered {
            t.hover
        } else {
            t.inset
        },
    );
    if look.selected {
        p.rect_stroke(rect, 6.0, Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
    }
    let pic = egui::Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(size.x - 12.0, PICTURE_H * scale));
    p.rect_filled(pic, 3.0, Color32::BLACK);
    let tint = if look.dim { Color32::from_gray(150) } else { Color32::WHITE };
    match thumb {
        Some(Some(tex)) => {
            let s = tex.size_vec2();
            let k = (pic.width() / s.x).min(pic.height() / s.y);
            let r = egui::Rect::from_center_size(pic.center(), s * k);
            p.image(tex.id(), r, egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
        }
        Some(None) => {
            p.text(pic.center(), egui::Align2::CENTER_CENTER, "Can't show this one", egui::FontId::proportional(11.0), t.text_dim);
        }
        None => {
            p.text(pic.center(), egui::Align2::CENTER_CENTER, "…", egui::FontId::proportional(16.0), t.text_dim);
        }
    }
    // its place, over the picture's corner
    if let Some(i) = look.badge {
        let badge = egui::Rect::from_min_size(pic.min + vec2(4.0, 4.0), vec2(if i >= 99 { 34.0 } else { 26.0 }, 18.0));
        p.rect_filled(badge, 4.0, if i == 0 { t.accent } else { Color32::from_black_alpha(170) });
        p.text(
            badge.center(),
            egui::Align2::CENTER_CENTER,
            format!("{}", i + 1),
            egui::FontId::proportional(11.5),
            if i == 0 { t.on_accent } else { Color32::WHITE },
        );
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let fit = ((size.x - 12.0) / 6.2) as usize;
    let name =
        if name.chars().count() > fit { format!("{}…", name.chars().take(fit.saturating_sub(1)).collect::<String>()) } else { name };
    p.text(pos2(rect.center().x, pic.bottom() + 12.0), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(11.0), t.text_label);
    let mut tip = path.display().to_string();
    if let Some((text, colour, more)) = caption {
        p.text(pos2(rect.center().x, pic.bottom() + 28.0), egui::Align2::CENTER_CENTER, text, egui::FontId::monospace(10.5), *colour);
        tip = format!("{tip}\n{more}");
    }
    resp.on_hover_text(tip)
}

/// Where a tile at `tile` shows its thumbnail `tex`: fitted in its picture area.
fn picture_rect(tile: egui::Rect, scale: f32, tex: &egui::TextureHandle) -> egui::Rect {
    let pic = egui::Rect::from_min_size(tile.min + vec2(6.0, 6.0), vec2(tile.width() - 12.0, PICTURE_H * scale));
    let s = tex.size_vec2();
    let k = (pic.width() / s.x).min(pic.height() / s.y);
    egui::Rect::from_center_size(pic.center(), s * k)
}

/// A short's 9:16 crop over a tile's picture: the rest dimmed, the crop outlined with a
/// handle at each corner. Dragging inside moves it, a corner resizes it (the opposite
/// corner holding), a double-click sets it back to the middle. A change, if any: `Some(None)`
/// for the middle again.
fn crop_ui(
    ui: &mut egui::Ui,
    t: &Tokens,
    tile: egui::Rect,
    scale: f32,
    tex: &egui::TextureHandle,
    crop: Option<Crop>,
    path: &Path,
) -> Option<Option<Crop>> {
    let img = picture_rect(tile, scale, tex);
    let aspect = tex.size_vec2().x / tex.size_vec2().y.max(1.0);
    let c = crop.map_or(Crop::centred(aspect), |c| c.fitted(aspect));
    let to_screen = |c: Crop| {
        egui::Rect::from_min_size(
            pos2(img.left() + c.x * img.width(), img.top() + c.y * img.height()),
            vec2(c.w * img.width(), c.h * img.height()),
        )
    };
    let r = to_screen(c);
    let mut out = None;
    // corners first, so they win over the body where they overlap
    let hs = (8.0 * scale.sqrt()).clamp(8.0, 14.0);
    let corners = [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()];
    let mut next = c;
    let mut active = false;
    for (k, &corner) in corners.iter().enumerate() {
        let zone = egui::Rect::from_center_size(corner, vec2(hs, hs) * 1.6);
        let resp = ui.interact(zone, egui::Id::unique(("crop-corner", path, k)), Sense::drag()).on_hover_cursor(if k == 0 || k == 3 {
            CursorIcon::ResizeNwSe
        } else {
            CursorIcon::ResizeNeSw
        });
        if resp.dragged()
            && let Some(p) = ui.input(|i| i.pointer.interact_pos())
        {
            active = true;
            // the opposite corner holds; the crop as big as the pointer reaches either way
            let anchor = corners[3 - k];
            let (dx, dy) = ((p.x - anchor.x).abs() / img.width(), (p.y - anchor.y).abs() / img.height());
            let (mw, mh) = (Crop::centred(aspect).w, Crop::centred(aspect).h);
            let size = (dx / mw).max(dy / mh).clamp(0.2, 1.0);
            let (w, h) = (mw * size, mh * size);
            let (ax, ay) = ((anchor.x - img.left()) / img.width(), (anchor.y - img.top()) / img.height());
            let x = if p.x < anchor.x { ax - w } else { ax };
            let y = if p.y < anchor.y { ay - h } else { ay };
            next = Crop { x, y, w, h }.fitted(aspect);
        }
    }
    let body = ui
        .interact(r.shrink(hs * 0.6), egui::Id::unique(("crop-body", path)), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::Grab)
        .on_hover_text("What the short shows: drag to move it, a corner to resize, double-click for the middle");
    if body.dragged() {
        active = true;
        let d = body.drag_delta();
        next = Crop { x: c.x + d.x / img.width(), y: c.y + d.y / img.height(), ..c }.fitted(aspect);
    }
    if body.double_clicked() {
        out = Some(None);
        next = Crop::centred(aspect);
    } else if next != c {
        out = Some(Some(next));
    }
    // drawn: the rest dimmed, the crop outlined, its corners
    let r = to_screen(next);
    let p = ui.painter();
    let shade = Color32::from_black_alpha(150);
    for band in [
        egui::Rect::from_min_max(img.min, pos2(img.right(), r.top())),
        egui::Rect::from_min_max(pos2(img.left(), r.bottom()), img.max),
        egui::Rect::from_min_max(pos2(img.left(), r.top()), pos2(r.left(), r.bottom())),
        egui::Rect::from_min_max(pos2(r.right(), r.top()), pos2(img.right(), r.bottom())),
    ] {
        if band.width() > 0.0 && band.height() > 0.0 {
            p.rect_filled(band, 0.0, shade);
        }
    }
    let hot = active || body.hovered();
    p.rect_stroke(r, 0.0, Stroke::new(if hot { 2.0 } else { 1.5 }, t.accent), egui::StrokeKind::Inside);
    for corner in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] {
        p.rect_filled(egui::Rect::from_center_size(corner, vec2(hs, hs) * 0.75), 2.0, t.accent);
    }
    p.text(r.center_top() + vec2(0.0, 9.0), egui::Align2::CENTER_CENTER, "9:16", egui::FontId::proportional(9.5), Color32::WHITE);
    out
}

/// A photo's thumbnail, turned as its camera says; ffmpeg reads what the picture library
/// can't (HEIC, raw), if it's there.
fn thumbnail(path: &Path) -> Option<egui::ColorImage> {
    let read = || -> Option<image::DynamicImage> {
        use image::ImageDecoder;
        let mut dec = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
        let turn = dec.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
        let mut img = image::DynamicImage::from_decoder(dec).ok()?.thumbnail(THUMB, THUMB);
        img.apply_orientation(turn);
        Some(img)
    };
    let img = read().or_else(|| {
        let png = dd_gallery::video::thumbnail_png(path, THUMB)?;
        image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()
    })?;
    let rgba = img.to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Vec<PathBuf> {
        s.chars().map(|c| PathBuf::from(c.to_string())).collect()
    }

    #[test]
    fn photos_move_to_where_they_are_dropped() {
        let mut o = v("abcde");
        // d dropped before b
        assert_eq!(move_photo(&mut o, 3, 1), 1);
        assert_eq!(o, v("adbce"));
        // a dropped after c (before e)
        assert_eq!(move_photo(&mut o, 0, 4), 3);
        assert_eq!(o, v("dbcae"));
        // to the end, and to the front
        move_photo(&mut o, 0, 5);
        assert_eq!(o, v("bcaed"));
        move_photo(&mut o, 4, 0);
        assert_eq!(o, v("dbcae"));
        // dropped on itself: no change
        move_photo(&mut o, 2, 2);
        move_photo(&mut o, 2, 3);
        assert_eq!(o, v("dbcae"));
    }

    /// Dragged between the rows, a photo leaves the timeline or goes back into it where
    /// it's dropped; the folder looked at again adds new photos to the timeline's end.
    #[test]
    fn photos_move_between_the_rows() {
        let mut r = Rows { timeline: v("abcd"), left_out: v("x") };
        // b taken out, after x
        assert_eq!(r.move_to((Row::Timeline, 1), (Row::LeftOut, 1)), Some((Row::LeftOut, 1)));
        assert_eq!(r, Rows { timeline: v("acd"), left_out: v("xb") });
        // x put back before c
        assert_eq!(r.move_to((Row::LeftOut, 0), (Row::Timeline, 1)), Some((Row::Timeline, 1)));
        assert_eq!(r, Rows { timeline: v("axcd"), left_out: v("b") });
        // to a row's end
        r.move_to((Row::Timeline, 0), (Row::LeftOut, usize::MAX));
        assert_eq!(r, Rows { timeline: v("xcd"), left_out: v("ba") });
        // nothing there: nothing moves
        assert_eq!(r.move_to((Row::LeftOut, 5), (Row::Timeline, 0)), None);
        // c gone from the folder, e new
        let new = r.refresh(&v("abdxe"));
        assert_eq!(new, v("e"));
        assert_eq!(r, Rows { timeline: v("xde"), left_out: v("ba") });
    }
}
