//! The panels around the roll: tracks, the inspector's tabs (effects, score, gallery),
//! the transport, the performance strip and About.

use dd_dsp::fx::{EchoTime, Interval, Space, Tuning};
use dd_dsp::rain::RainKind;
use dd_gallery::resolve::{Editor, FRAME_RATES, PhotoOrder};
use dd_gallery::slideshow::{
    Calc, EXACT_MIN, Grid, MAX_FADE, MAX_HOLD, MAX_IMAGE_BARS, MIN_HOLD, Transition, phrase_bars, phrase_choices, tempo_for, tempo_to_fit,
    timecode,
};
use dd_seq::compose::{KEY_NAMES, Mode, Style};
use dd_seq::engine::Cmd;
use dd_seq::palette::{Alt, Role, alternatives, apply, position};
use dd_seq::project::{Block, NEON, Part, Source};
use dd_seq::timeline::Msg;
use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::app::{App, Snap, Tab};
use crate::live::MidiIn;
use crate::theme::Tokens;
use crate::widgets::{self, Icon, Segment, SliderSpec};

fn rgb(c: [u8; 3]) -> Color32 {
    crate::theme::track_colour(c)
}

/// A 0..1 amount shown as a dial: straight up at its usual setting.
struct Amt<'a> {
    label: &'a str,
    v: &'a mut f32,
    neutral: f32,
    help: String,
    value: fn(f32) -> String,
    /// Greyed out (but kept in its place) when the current type has no use for it.
    enabled: bool,
}

impl<'a> Amt<'a> {
    fn new(label: &'a str, v: &'a mut f32, neutral: f32, help: &str, ends: (&str, &str)) -> Self {
        let help = if neutral <= 0.0 {
            format!("{help}. Straight up is {}; turn right for {}", ends.0, ends.1)
        } else {
            format!("{help}. Turn left for {}, right for {}", ends.0, ends.1)
        };
        Amt { label, v, neutral, help, value: |v| format!("{:.0}%", v * 100.0), enabled: true }
    }

    /// Show the value in its own units.
    fn shown(self, value: fn(f32) -> String) -> Self {
        Amt { value, ..self }
    }

    fn enabled(self, enabled: bool) -> Self {
        Amt { enabled, ..self }
    }
}

/// One rack unit on the Effects tab, built like a mixer strip: its name, then its
/// lamps and dials.
pub(crate) fn fx_strip(ui: &mut egui::Ui, t: &Tokens, title: &str, help: &str, content: impl FnOnce(&mut egui::Ui)) {
    rack_strip(ui, t, title, help, None, content);
}

/// Fogline's controls (D70): its four layers of dials and its evolution, each strip a
/// column of knobs, 0 leaving a dial at the base sound. The piece is written again as
/// they're let go (the recipe changed), keeping the tracks' own dials.
fn fogline_controls(ui: &mut egui::Ui, t: &Tokens, c: &mut dd_seq::fogline::Controls, w: f32) {
    use dd_seq::fogline::{Arc, Controls, Dial};
    rack_strip_w(
        ui,
        t,
        "Fogline controls",
        "A foundation to build on: each dial 0 to 10, 0 leaving it at the base sound. Build it up layer by layer; the piece is written again as you let go, and the tracks' own dials, Remix and sections work on top",
        None,
        w,
        |ui| {
            // two layers to a column, then the evolution: beside them where there's room for
            // a third column, under them where there isn't
            let layer = |ui: &mut egui::Ui, c: &mut Controls, (name, help, dials): (&str, &str, &[Dial])| {
                fx_strip(ui, t, name, help, |ui| {
                    let mut vals: Vec<f32> = dials.iter().map(|d| c.get(*d) as f32).collect();
                    let helps: Vec<String> =
                        dials.iter().map(|d| format!("{}. 0: the base sound (as {}); double-click for it", d.help(), d.base())).collect();
                    let mut knobs: Vec<widgets::Knob> = vals
                        .iter_mut()
                        .zip(dials.iter())
                        .zip(&helps)
                        .map(|((v, d), h)| widgets::Knob::new(d.label(), v, (0.0, 10.0), 0.0, 0, "", h))
                        .collect();
                    widgets::knob_rows(ui, &mut knobs);
                    for (d, v) in dials.iter().zip(vals) {
                        c.set(*d, v.round().clamp(0.0, 10.0) as u8);
                    }
                });
            };
            let evolution = |ui: &mut egui::Ui, c: &mut Controls| {
                fx_strip(
                    ui,
                    t,
                    "Evolution",
                    "How the piece changes: its connected sections, how much they differ, and the arc they follow. No dial moves more than two levels between neighbouring sections, and the key and mode hold throughout",
                    |ui| {
                        let mut sections = c.sections() as f32;
                        let mut contrast = c.contrast as f32;
                        let mut k = vec![
                            widgets::Knob::new(
                                "Sections",
                                &mut sections,
                                (1.0, 8.0),
                                5.0,
                                0,
                                "",
                                "Connected parts, 1 to 8: the arrangement written afresh at this length",
                            ),
                            widgets::Knob::new(
                                "Contrast",
                                &mut contrast,
                                (0.0, 10.0),
                                0.0,
                                0,
                                "",
                                "Low: nearly the same throughout. High: clear shifts in density, brightness and depth between parts. 0: the base (as 3)",
                            ),
                        ];
                        widgets::knob_rows(ui, &mut k);
                        let sections = sections.round().clamp(1.0, 8.0) as u8;
                        // (five, the base, kept as unset)
                        c.sections = if sections == 5 && c.sections == 0 { 0 } else { sections };
                        c.contrast = contrast.round().clamp(0.0, 10.0) as u8;
                        for a in Arc::ALL {
                            if widgets::lamp_row(ui, a.label(), c.arc == a, true).on_hover_text(a.help()).clicked() {
                                c.arc = a;
                            }
                        }
                    },
                );
            };
            const GAP: f32 = 6.0;
            let beside = w >= 3.0 * (crate::mixer_ui::STRIP_W + 10.0) + 2.0 * GAP;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                for pair in Dial::LAYERS.chunks(2) {
                    ui.vertical(|ui| {
                        for l in pair {
                            layer(ui, c, *l);
                        }
                    });
                }
                if beside {
                    evolution(ui, c);
                }
            });
            if !beside {
                ui.add_space(4.0);
                evolution(ui, c);
            }
            ui.add_space(2.0);
            // (on lines of its own: it grows with each dial turned)
            ui.add(egui::Label::new(egui::RichText::new(c.describe()).font(t.font(10.5)).color(t.text_dim)).wrap());
            if ui
                .add_enabled(!c.is_base(), egui::Button::new("Back to the base"))
                .on_hover_text("Every control back to 0, the base sound, in five sections")
                .clicked()
            {
                *c = Controls::default();
            }
        },
    );
}

/// An export video button: a badge naming the size as video gear does (SD, 1080, 4K),
/// what it is in small capitals under it, then what it's for and its pixels.
/// Hover help for the score's status: the explanation is in the Guide.
const GUIDE_COMPOSER: &str = "How a composed or edited piece follows your changes: The composer, in the Guide (⇧⌘?)";

fn video_tile(
    ui: &mut egui::Ui,
    t: &Tokens,
    size: dd_gallery::slideshow::VideoSize,
    format: dd_gallery::slideshow::Format,
    enabled: bool,
) -> egui::Response {
    use dd_gallery::slideshow::VideoSize;
    let (badge, kind, note) = match size {
        VideoSize::Preview => ("SD", "PREVIEW", "Quick preview"),
        VideoSize::Hd => ("1080", "FULL HD", "Full quality"),
        VideoSize::Uhd => ("4K", "ULTRA HD", "Sharpest, slowest"),
    };
    let (w, h) = size.dims_for(format);
    let (rect, resp) = ui.allocate_exact_size(vec2(104.0, 94.0), if enabled { Sense::click() } else { Sense::hover() });
    let hot = enabled && resp.hovered();
    let fill = if enabled && resp.is_pointer_button_down_on() {
        t.pressed
    } else if hot {
        t.hover
    } else {
        t.button
    };
    let p = ui.painter();
    p.rect(rect, 6.0, fill, Stroke::new(1.0, if hot { t.accent } else { t.button_border }), StrokeKind::Inside);
    let ink = if enabled { t.accent } else { t.text_disabled };
    // (upright for a short)
    let plate_size = if format == dd_gallery::slideshow::Format::Short { vec2(40.0, 48.0) } else { vec2(70.0, 42.0) };
    let plate = Rect::from_center_size(pos2(rect.center().x, rect.top() + 30.0), plate_size);
    p.rect_stroke(plate, 5.0, Stroke::new(1.6, ink), StrokeKind::Inside);
    let badge_size = if plate_size.x < 50.0 { 14.0 } else { 19.0 };
    p.text(pos2(plate.center().x, plate.top() + 16.0), Align2::CENTER_CENTER, badge, t.semibold(badge_size), ink);
    p.text(pos2(plate.center().x, plate.bottom() - 8.0), Align2::CENTER_CENTER, kind, t.semibold(8.5), ink);
    let text = if enabled { t.text } else { t.text_disabled };
    p.text(pos2(rect.center().x, rect.bottom() - 25.0), Align2::CENTER_CENTER, note, t.font(10.5), text);
    p.text(pos2(rect.center().x, rect.bottom() - 11.0), Align2::CENTER_CENTER, format!("{w}×{h}"), t.font(9.5), t.text_dim);
    resp
}

/// A strip as on the mixer: its name (with a lamp to switch it on and off, when it
/// has one), then its contents.
pub(crate) fn rack_strip(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    help: &str,
    on: Option<&mut bool>,
    content: impl FnOnce(&mut egui::Ui),
) {
    rack_strip_w(ui, t, title, help, on, crate::mixer_ui::STRIP_W, content);
}

/// The style groups (by how many each shows) laid into `n` columns in order, each column
/// about as tall as the others: the groups' indexes in each column.
pub(crate) fn style_columns(sizes: &[usize], n: usize) -> Vec<Vec<usize>> {
    // (a heading counts as a row and a half)
    let rows = |k: usize| k as f32 + 1.5;
    let total: f32 = sizes.iter().map(|&k| rows(k)).sum();
    let mut cols: Vec<Vec<usize>> = vec![Vec::new(); n];
    let (mut c, mut filled, mut done) = (0, 0.0, 0.0);
    for (g, &k) in sizes.iter().enumerate() {
        let left = n - c;
        let target = (total - done) / left as f32;
        // move on to the next column when this group fits the next one better
        if !cols[c].is_empty() && c + 1 < n && filled + rows(k) / 2.0 > target {
            done += filled;
            c += 1;
            filled = 0.0;
        }
        cols[c].push(g);
        filled += rows(k);
    }
    cols
}

/// [`rack_strip`] at another width, for a strip holding two lists side by side.
pub(crate) fn rack_strip_w(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    help: &str,
    on: Option<&mut bool>,
    width: f32,
    content: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::new().fill(t.inset).corner_radius(4.0).inner_margin(egui::Margin::symmetric(5, 4)).show(ui, |ui| {
        ui.set_width(width);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            match on {
                Some(on) => {
                    let r = widgets::lamp_row(ui, title, *on, true).on_hover_text(format!("{help}. Click to switch it on or off"));
                    if r.clicked() {
                        *on = !*on;
                    }
                }
                None => {
                    ui.label(egui::RichText::new(title).font(t.semibold(11.5)).color(t.accent)).on_hover_text(help);
                }
            }
            ui.add_space(4.0);
            content(ui);
        });
    });
}

/// Small dials two to a row, as on a mixer strip: the name under each, the value on hover.
fn mini_dials(ui: &mut egui::Ui, dials: &mut [Amt]) {
    for pair in dials.chunks_mut(2) {
        ui.columns(2, |c| {
            for (k, a) in pair.iter_mut().enumerate() {
                c[k].add_enabled_ui(a.enabled, |ui| {
                    widgets::unit_dial(ui, a.label, &a.help, a.v, a.neutral, 10.0, widgets::DialLayout::Under, a.value);
                });
            }
        });
        ui.add_space(3.0);
    }
}

/// A divider within a strip, with a little room either side.
pub(crate) fn strip_rule(ui: &mut egui::Ui, t: &Tokens) {
    ui.add_space(3.0);
    crate::mixer_ui::rule(ui, t);
    ui.add_space(3.0);
}

/// A number of bars, whole or to a half.
fn fmt_bars(b: f64) -> String {
    if (b - b.round()).abs() < 1e-6 { format!("{}", b.round() as u32) } else { format!("{b:.1}") }
}

/// Section lengths the calculator proposes to fit the photos: shared from `from` (the
/// sections as they are) in proportion, to sum to `target`, and changed by hand after.
pub(crate) struct FitPlan {
    from: Vec<u32>,
    target: u32,
    bars: Vec<u32>,
}

/// How wide a push button is where it doesn't fill a narrow strip.
const PUSH_W: f32 = 132.0;
/// Where the remix dial points straight up.
const REMIX_USUAL: f32 = 0.4;

/// What a track row's dropdown asked for.
enum RowAction {
    Alt(Role, Box<Alt>),
}

/// A track row's small dial for its density or complexity: straight up plays the notes
/// as written. Says whether it moved.
fn track_dial(ui: &mut egui::Ui, label: &str, help: &str, v: &mut f32) -> bool {
    ui.allocate_ui_with_layout(vec2(34.0, 38.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        widgets::unit_dial(ui, label, help, v, dd_seq::shape::NEUTRAL, 9.0, widgets::DialLayout::Under, |v| {
            let x = ((v - dd_seq::shape::NEUTRAL) / dd_seq::shape::NEUTRAL * 100.0).round();
            if x == 0.0 { "as is".to_string() } else { format!("{x:+.0}%") }
        })
    })
    .inner
}

/// A track row's small dial for its variety (D66): all the way left plays the notes as
/// written. Says whether it moved.
fn variety_dial(ui: &mut egui::Ui, help: &str, v: &mut f32) -> bool {
    ui.allocate_ui_with_layout(vec2(34.0, 38.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        widgets::unit_dial(ui, "Vary", help, v, 0.0, 9.0, widgets::DialLayout::Under, |v| {
            let x = (v * 100.0).round();
            if x == 0.0 { "as is".to_string() } else { format!("{x:.0}%") }
        })
    })
    .inner
}

/// A small square toggle button with a letter, as on a mixing desk.
pub fn toggle(ui: &mut egui::Ui, label: &str, on: &mut bool, color: Color32, help: &str) -> bool {
    let t = Tokens::get(ui.ctx());
    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 18.0), Sense::click());
    let fill = if *on {
        color
    } else if resp.hovered() {
        t.hover
    } else {
        t.button
    };
    ui.painter().rect_filled(r, 3.0, fill);
    ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, t.button_border), StrokeKind::Inside);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, t.semibold(10.5), if *on { t.on_accent } else { t.text_label });
    let clicked = resp.clicked();
    if clicked {
        *on = !*on;
    }
    resp.on_hover_text(help);
    clicked
}

impl App {
    // ------------------------------------------------------------ tracks

    pub(crate) fn tracks_panel(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Tracks").font(t.semibold(14.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut add = None;
                let style = self.doc.project.recipe.map(|r| r.style);
                ui.menu_button("+ Add", |ui| {
                    ui.label(egui::RichText::new("A new track, with the notes the style writes for it").color(t.text_dim));
                    // (the city's sounds are beds of ambience, added below the tracks)
                    for role in Role::ALL.into_iter().filter(|r| *r != Role::City) {
                        let alts = alternatives(role);
                        // Noir has no rain, weather or literal sounds (D18)
                        let allowed = !(role == Role::City && style == Some(dd_seq::compose::Style::Noir));
                        let help = match role {
                            Role::City => "Rain, thunder, the machinery hum and neon".to_string(),
                            Role::Drums => "The drum kit".to_string(),
                            _ => format!("Starts as {}; it can be any of {} sounds", alts[0].label, alts.len()),
                        };
                        if ui
                            .add_enabled(allowed, egui::Button::new(role.label()))
                            .on_hover_text(help)
                            .on_disabled_hover_text("Noir has no city sounds")
                            .clicked()
                        {
                            add = Some(role);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text("Add a track: its sound and the notes the piece's style writes for its part, or else a part written over the piece's chords");
                if let Some(role) = add {
                    self.add_track(role);
                }
                ui.add_space(4.0);
                self.zoom_buttons(ui);
            });
        });
        ui.add_space(4.0);
        let mut action: Option<(usize, &str)> = None;
        let mut row_action: Option<(usize, RowAction)> = None;
        let mut delete_now: Option<usize> = None;
        let mut rows: Vec<Rect> = Vec::new();
        // the track each row shows (the beds of ambience have their own rows below)
        let mut row_ids: Vec<usize> = Vec::new();
        let dragging = egui::DragAndDrop::payload::<TrackDrag>(ui.ctx()).map(|d| d.0);
        // the ambience sits below the tracks, always in view
        let n_beds = dd_seq::ambience::beds(&self.doc.project).len().max(1) as f32;
        let amb_h = (44.0 + 44.0 * n_beds).min(ui.available_height() * 0.45);
        egui::ScrollArea::vertical().id_salt("track-list").auto_shrink([false, false]).max_height(ui.available_height() - amb_h).show(ui, |ui| {
            let n = self.doc.project.tracks.iter().filter(|t| !t.ambience).count();
            for i in 0..self.doc.project.tracks.len() {
                if self.doc.project.tracks[i].ambience {
                    continue;
                }
                let selected = i == self.sel;
                let peak = self.meter(i);
                let heard = self.doc.project.audible(i);
                let err = self.inst_errors.get(i).cloned().flatten();
                // what the row's dropdown offers
                let role = Role::of(&self.doc.project.tracks[i]);
                let alts: Vec<(Alt, bool)> = role.map_or(Vec::new(), |r| {
                    alternatives(r)
                        .into_iter()
                        .map(|a| {
                            let ok = self.alt_available(&a);
                            (a, ok)
                        })
                        .collect()
                });
                let current = role.and_then(|r| position(r, &self.doc.project.tracks[i].source));
                let frame = egui::Frame::new()
                    .fill(if selected { t.hover } else { t.inset })
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .stroke(Stroke::new(1.0, if selected { rgb(self.doc.project.tracks[i].color) } else { t.divider }));
                // the row's own click sits under its controls, so M, S and the sound get theirs;
                // the name is plain text until double-clicked, so a click on it selects the row
                let renaming = self.renaming == Some(i);
                let mut name_rect = Rect::NOTHING;
                let mut rename_done = false;
                let mut touched = false;
                let resp = ui
                    .scope_builder(egui::UiBuilder::new().id_salt(("track", i)).sense(Sense::click()), |ui| {
                        frame.show(ui, |ui| {
                            let tr = &mut self.doc.project.tracks[i];
                            ui.horizontal(|ui| {
                                // the grip, to drag the track up or down the list
                                let (gr, grip) = ui.allocate_exact_size(vec2(9.0, 30.0), Sense::drag());
                                let grip = grip.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Drag to move this track");
                                grip.dnd_set_drag_payload(TrackDrag(i));
                                let gc = if grip.hovered() { t.text } else { t.text_dim };
                                for dy in [-3.0, 0.0, 3.0] {
                                    ui.painter().hline(gr.x_range().shrink(1.0), gr.center().y + dy, Stroke::new(1.0, gc));
                                }
                                let (r, sw) = ui.allocate_exact_size(vec2(10.0, 30.0), Sense::click());
                                ui.painter().rect_filled(r, 2.0, rgb(tr.color));
                                if sw.on_hover_text("Click to change the colour").clicked() {
                                    let k = NEON.iter().position(|c| *c == tr.color).map_or(0, |k| (k + 1) % NEON.len());
                                    tr.color = NEON[k];
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    let name_w = ui.available_width() - 161.0;
                                    if renaming {
                                        let r = ui.add(
                                            egui::TextEdit::singleline(&mut tr.name)
                                                .id_salt(("rename", i))
                                                .frame(egui::Frame::NONE)
                                                .font(t.semibold(12.5))
                                                .desired_width(name_w),
                                        );
                                        if !r.has_focus() && !r.gained_focus() {
                                            r.request_focus();
                                        }
                                        rename_done = r.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Escape));
                                    } else {
                                        let (r, _) = ui.allocate_exact_size(vec2(name_w, 17.0), Sense::hover());
                                        // the × to delete it, at the name's end
                                        let xr = Rect::from_center_size(pos2(r.right() - 7.0, r.center().y), vec2(14.0, 14.0));
                                        let name_r = Rect::from_min_max(r.min, pos2(xr.left() - 2.0, r.bottom()));
                                        name_rect = name_r;
                                        let galley = ui.painter().layout_no_wrap(tr.name.clone(), t.semibold(12.5), t.text);
                                        ui.painter().with_clip_rect(name_r).galley(
                                            name_r.left_center() - vec2(0.0, galley.size().y / 2.0),
                                            galley,
                                            t.text,
                                        );
                                        if n > 1 {
                                            let x = ui
                                                .interact(xr, ui.scope_id().with(("track-x", i)), Sense::click())
                                                .on_hover_text("Delete this track (⌘Z brings it back)");
                                            if x.hovered() {
                                                ui.painter().rect_filled(xr, 3.0, t.hover);
                                            }
                                            let xc = if x.hovered() { t.text } else { t.text_dim.gamma_multiply(0.6) };
                                            let d = 3.0;
                                            ui.painter().line_segment([xr.center() + vec2(-d, -d), xr.center() + vec2(d, d)], Stroke::new(1.2, xc));
                                            ui.painter().line_segment([xr.center() + vec2(-d, d), xr.center() + vec2(d, -d)], Stroke::new(1.2, xc));
                                            if x.clicked() {
                                                delete_now = Some(i);
                                            }
                                        }
                                    }
                                    let w = (ui.available_width() - 172.0).max(64.0);
                                    let col = if err.is_some() { t.caution } else { t.text_dim };
                                    let shown = |s: &str| egui::RichText::new(s).font(t.font(10.5)).color(col);
                                    let resp = if role == Some(Role::City) {
                                        // (the score's effects: the field sounds are beds of ambience below)
                                        ui.add(egui::Label::new(shown("Score effects")).truncate())
                                            .on_hover_text("Risers, booms, metal and the like, played as part of the score")
                                    } else if let Some(r) = role {
                                        let label = current.map_or(tr.source.label(), |c| alts[c].0.label.to_string());
                                        egui::ComboBox::from_id_salt(("alt", i))
                                            .width(w)
                                            .height(420.0)
                                            .selected_text(shown(&label))
                                            .show_ui(ui, |ui| {
                                                ui.label(egui::RichText::new(format!("{} sounds", r.label())).color(t.text_dim));
                                                for (j, (a, ok)) in alts.iter().enumerate() {
                                                    let kind = match &a.source {
                                                        Source::Synth(_) => "the built-in synth".to_string(),
                                                        Source::SoundFont { font, .. } => font.clone(),
                                                        Source::Kit(_) => "the city kit".to_string(),
                                                    };
                                                    let b = ui
                                                        .add_enabled(*ok, egui::Button::selectable(current == Some(j), a.label))
                                                        .on_hover_text(kind.clone())
                                                        .on_disabled_hover_text(format!(
                                                            "{kind} isn't loaded: tools/fetch_soundfonts.sh fetches it"
                                                        ));
                                                    if b.clicked() {
                                                        row_action = Some((i, RowAction::Alt(r, Box::new(a.clone()))));
                                                    }
                                                }
                                            })
                                            .response
                                    } else {
                                        ui.add(egui::Label::new(shown(&tr.source.label())).truncate())
                                    };
                                    touched |= resp.clicked();
                                    let resp = resp.on_hover_text("The sound: pick another for this part");
                                    if let Some(e) = &err {
                                        resp.on_hover_text(e);
                                    }
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    // mute over solo, and beside them the track's density and complexity
                                    ui.allocate_ui_with_layout(vec2(20.0, 38.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        toggle(ui, "M", &mut tr.strip.mute, t.mute, "Mute");
                                        toggle(ui, "S", &mut tr.strip.solo, t.solo, "Solo");
                                    });
                                    let was = tr.variety;
                                    let moved = variety_dial(
                                        ui,
                                        "Variety: how far its notes themselves change. All the way left plays them as written; turned up, more and more change, and in bigger ways: a note moved to its neighbour in the key or a third away, grace notes, turns and anticipations; chords voiced another way, rolled and suspended; a bar of a melody up the octave, upside down or backwards; held chords broken into figures (up, down, or low-high-middle-high); on drums, fills at the ends of phrases into a crash. Density and complexity then work on the notes as varied. New notes and Remix choose other variations. The written notes stay as they are",
                                        &mut tr.variety,
                                    );
                                    // (turned up from none, a set of variations of its own)
                                    if moved && dd_seq::variety::is_none(&was) && tr.variant == 0 {
                                        tr.variant = (crate::app::entropy() % 1_000_000) as u32 + 1;
                                    }
                                    touched |= moved;
                                    touched |= track_dial(
                                        ui,
                                        "Cmplx",
                                        "Complexity: how rich the harmony is. Left plays fewer notes of each chord and arpeggio (the bass and top kept longest), and near the end bares chords to open fifths; right adds octaves, then colours chords with sevenths and ninths from the key, harmonises a melody a third below and fills its leaps with passing notes (on drums, soft ghost notes). The written notes stay as they are",
                                        &mut tr.complexity,
                                    );
                                    touched |= track_dial(
                                        ui,
                                        "Dens",
                                        "Density: how busy it is. Left leaves out the weakest notes first (off the beat, short and soft), keeping the downbeats, and near the end lets the few left ring on into the space; right fills the gaps, striking held notes again and echoing hits, more and more chords broken into arpeggios (up, down, or up and down). The written notes stay as they are",
                                        &mut tr.density,
                                    );
                                    // level, on the mixer meter's scale and in its VU colours
                                    crate::mixer_ui::vu_bar(ui, peak, vec2(4.0, 26.0), heard, &t);
                                    // lit while the track is heard
                                    widgets::lamp(ui, heard, rgb(tr.color), 13.0).on_hover_text(if heard {
                                        "Heard"
                                    } else {
                                        "Silent: muted, or another track is soloed"
                                    });
                                });
                            });
                        })
                    })
                    .response;
                rows.push(resp.rect);
                row_ids.push(i);
                if dragging == Some(i) {
                    ui.painter().rect_filled(resp.rect, 4.0, t.hover.gamma_multiply(0.6));
                }
                if resp.clicked() || touched {
                    self.sel = i;
                }
                if resp.double_clicked() && resp.interact_pointer_pos().is_some_and(|p| name_rect.contains(p)) {
                    self.renaming = Some(i);
                }
                if rename_done {
                    self.renaming = None;
                }
                let resp = if renaming { resp } else { resp.on_hover_text("Click to select; double-click the name to rename") };
                resp.context_menu(|ui| {
                    if ui.button("Rename").clicked() {
                        action = Some((i, "rename"));
                        ui.close();
                    }
                    if ui.button("Duplicate").clicked() {
                        action = Some((i, "dup"));
                        ui.close();
                    }
                    if ui.button("Move up").clicked() {
                        action = Some((i, "up"));
                        ui.close();
                    }
                    if ui.button("Move down").clicked() {
                        action = Some((i, "down"));
                        ui.close();
                    }
                    if ui.button("Clear notes").clicked() {
                        action = Some((i, "clear"));
                        ui.close();
                    }
                    ui.separator();
                    if ui.add_enabled(n > 1, egui::Button::new("Delete track")).clicked() {
                        action = Some((i, "delete"));
                        ui.close();
                    }
                });
                ui.add_space(3.0);
            }
        });
        ui.add_space(4.0);
        crate::mixer_ui::rule(ui, &t);
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("ambience").auto_shrink([false, false]).show(ui, |ui| self.ambience_panel(ui, &t));
        if let Some((i, act)) = row_action {
            let stopped = !self.playing();
            match act {
                RowAction::Alt(role, alt) => {
                    apply(&mut self.doc.project.tracks[i], role, &alt);
                    self.status = format!("{} now plays {}", self.doc.project.tracks[i].name, alt.label);
                    if stopped {
                        self.audition = Some((i, crate::sound::preview(&self.doc.project, i, role)));
                    }
                }
            }
            self.sel = i;
        }
        // a track dragged by its grip: show where it will land, and move it there on release
        if let Some(from) = dragging {
            self.drop_track(ui, from, &rows, &row_ids, true, &t);
        }
        if let Some(i) = delete_now {
            action = Some((i, "delete"));
        }
        if let Some((i, what)) = action {
            self.renaming = None;
            let tracks = &mut self.doc.project.tracks;
            match what {
                "dup" => {
                    let mut c = tracks[i].clone();
                    c.name = format!("{} copy", c.name);
                    tracks.insert(i + 1, c);
                    self.sel = i + 1;
                }
                // past the next track of music, over any beds between
                "up" => {
                    if let Some(j) = (0..i).rev().find(|&j| !tracks[j].ambience) {
                        self.move_track(i, j);
                    }
                }
                "down" => {
                    if let Some(j) = (i + 1..tracks.len()).find(|&j| !tracks[j].ambience) {
                        self.move_track(i, j);
                    }
                }
                "rename" => {
                    self.sel = i;
                    self.renaming = Some(i);
                }
                "clear" => {
                    tracks[i].notes.clear();
                    tracks[i].ctrls.clear();
                }
                // (the last track left stays: there is always one to play)
                "delete" if tracks.iter().filter(|t| !t.ambience).count() > 1 => {
                    let gone = tracks.remove(i);
                    if self.sel > i {
                        self.sel -= 1;
                    }
                    self.sel = self.sel.min(tracks.len() - 1);
                    self.status = format!("Deleted the {} (⌘Z brings it back)", gone.name);
                }
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ ambience

    /// The beds of ambience (D36): field sounds under the music, each with a switch, a
    /// level and a meter, rather than tracks of notes. The style chooses them; any can
    /// be added or taken away, and a new piece in the same style keeps them as set.
    fn ambience_panel(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        use dd_seq::ambience::{self, BEDS};
        let noir = self.doc.project.recipe.is_some_and(|r| r.style == dd_seq::compose::Style::Noir);
        let mut add: Option<usize> = None;
        let mut remove: Option<usize> = None;
        let mut rain_to: Option<(usize, RainKind)> = None;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Ambience").font(t.semibold(13.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let have: Vec<&str> = ambience::beds(&self.doc.project)
                    .into_iter()
                    .filter_map(|i| ambience::bed_of_track(&self.doc.project.tracks[i]).map(|b| b.name))
                    .collect();
                ui.add_enabled_ui(!noir, |ui| {
                    ui.menu_button("+ Add", |ui| {
                        ui.label(egui::RichText::new("A field sound under the music").color(t.text_dim));
                        for (k, b) in BEDS.iter().enumerate().filter(|(_, b)| !have.contains(&b.name)) {
                            if ui.button(b.name).on_hover_text(b.help).clicked() {
                                add = Some(k);
                                ui.close();
                            }
                        }
                    })
                    .response
                    .on_hover_text("Add a bed of ambience: rain, birdsong, crickets, a breeze, tape hiss…")
                    .on_disabled_hover_text("Noir is music alone: no rain, weather or city sounds");
                });
            });
        });
        let beds = ambience::beds(&self.doc.project);
        if beds.is_empty() {
            ui.label(egui::RichText::new("None: just the music.").font(t.font(10.5)).color(t.text_dim));
        }
        let mut pick: Option<usize> = None;
        for i in beds {
            let peak = self.meter(i);
            let tr = &mut self.doc.project.tracks[i];
            let Some(bed) = ambience::bed_of_track(tr) else { continue };
            let rain = tr.notes.first().and_then(|n| RainKind::of_key(n.key));
            egui::Frame::new()
                .fill(t.inset)
                .corner_radius(4.0)
                .inner_margin(egui::Margin::symmetric(5, 2))
                .stroke(Stroke::new(1.0, t.divider))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        toggle(ui, "M", &mut tr.strip.mute, t.mute, "Mute");
                        let on = !tr.strip.mute;
                        let colour = if on { t.text } else { t.text_dim };
                        let font = t.font(11.0);
                        let name_w = 84.0;
                        match rain {
                            Some(k) => {
                                let resp = crate::mixer_ui::marquee(ui, &format!("{} ▾", k.short()), name_w, font, colour, t.inset)
                                    .on_hover_text(format!("{}: click for another rain", k.label()));
                                egui::Popup::menu(&resp).show(|ui| {
                                    for kind in RainKind::ALL {
                                        if ui.selectable_label(kind == k, kind.label()).clicked() {
                                            rain_to = Some((i, kind));
                                        }
                                    }
                                });
                            }
                            None => {
                                if crate::mixer_ui::marquee(ui, bed.name, name_w, font, colour, t.inset)
                                    .on_hover_text(format!("{}. Click to pick its volume row under the roll", bed.help))
                                    .clicked()
                                {
                                    pick = Some(i);
                                }
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if ui.small_button("×").on_hover_text("Take this sound away").clicked() {
                                remove = Some(i);
                            }
                            let w = ui.available_width().max(50.0);
                            crate::mixer_ui::hfader(ui, &mut tr.strip.gain_db, peak, on, w, t);
                        });
                    });
                });
            ui.add_space(3.0);
        }
        if let Some(i) = pick {
            self.roll.bed = Some(i);
        }
        let stopped = !self.playing();
        if let Some(k) = add {
            let i = ambience::add(&mut self.doc.project, &BEDS[k], None);
            self.status = format!("{} under the music", BEDS[k].name);
            if stopped {
                let key = self.doc.project.tracks[i].notes.first().map_or(BEDS[k].key, |n| n.key);
                self.audition = Some((i, vec![(0.05, 3.0, key, 100)]));
            }
        }
        if let Some((i, kind)) = rain_to {
            for n in self.doc.project.tracks[i].notes.iter_mut().filter(|n| RainKind::of_key(n.key).is_some()) {
                n.key = kind.key();
            }
            if stopped {
                self.audition = Some((i, vec![(0.05, 4.0, kind.key(), 100)]));
            }
        }
        if let Some(i) = remove {
            let name = self.doc.project.tracks[i].name.clone();
            ambience::remove(&mut self.doc.project, i);
            if self.sel > i {
                self.sel -= 1;
            }
            self.status = format!("No {} (⌘Z brings it back)", name.to_lowercase());
        }
    }

    // ------------------------------------------------------------ inspector

    pub(crate) fn inspector(&mut self, ui: &mut egui::Ui) {
        let tab = self.settings.tab;
        let segs = [
            Segment { label: "Sound", selected: tab == Tab::Sound, enabled: true, help: "What plays the selected track" },
            Segment {
                label: "Effects",
                selected: tab == Tab::Effects,
                enabled: true,
                help: "The shared reverb, echo, ensemble and tuning",
            },
            Segment { label: "Score", selected: tab == Tab::Score, enabled: true, help: "Tempo, metre, length and sections" },
            Segment {
                label: "Gallery",
                selected: tab == Tab::Gallery,
                enabled: true,
                help: "Photos timed to the music, for Final Cut Pro, DaVinci Resolve or a video",
            },
        ];
        ui.add_space(4.0);
        if let Some(i) = widgets::segmented(ui, &segs, 4) {
            self.settings.tab = [Tab::Sound, Tab::Effects, Tab::Score, Tab::Gallery][i];
        }
        widgets::divider(ui);
        egui::ScrollArea::vertical().id_salt(("inspector", self.settings.tab as u8)).auto_shrink([false, false]).show(ui, |ui| match self
            .settings
            .tab
        {
            Tab::Sound => self.sound_tab(ui),
            Tab::Effects => self.effects_tab(ui),
            Tab::Score => self.score_tab(ui),
            Tab::Gallery => self.gallery_tab(ui),
        });
    }

    fn effects_tab(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        let fx = &mut self.doc.project.fx;
        ui.add_space(10.0);
        {
            widgets::inset(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // ---- reverb: a lamp for each space, then its dials, then the shimmer's own
                    fx_strip(ui, &t, "Reverb", "The shared reverb; how much of each track goes in is set on the mixer", |ui| {
                        for s in Space::ALL {
                            if widgets::lamp_row(ui, s.label(), fx.space == s, true).on_hover_text(s.description()).clicked() {
                                fx.space = s;
                            }
                        }
                        strip_rule(ui, &t);
                        let mut dials = vec![
                            Amt::new("Size", &mut fx.size, 0.5, "How long the tail lasts", ("short", "long")),
                            Amt::new("Tone", &mut fx.tone, 0.5, "The tail's brightness", ("dark", "bright")),
                            Amt::new("Motion", &mut fx.motion, 0.5, "How much the tail moves", ("still", "swirling")),
                            Amt::new("Width", &mut fx.width, 0.5, "The reverb's stereo width", ("mono", "wide")),
                            Amt::new(
                                "Pre-delay",
                                &mut fx.predelay,
                                0.0,
                                "A gap before the reverb, so each note is heard clearly first",
                                ("none", "¼ s"),
                            )
                            .shown(|v| format!("+{:.0} ms", v * 250.0)),
                            Amt::new("Lo cut", &mut fx.low_cut, 0.5, "Keep low notes out of the reverb", ("40 Hz", "640 Hz"))
                                .shown(|v| format!("{:.0} Hz", 160.0 * 4f32.powf(v * 2.0 - 1.0))),
                            Amt::new(
                                "Ducking",
                                &mut fx.duck,
                                0.0,
                                "The reverb dips while the music plays and blooms in the gaps",
                                ("off", "deep"),
                            ),
                        ];
                        mini_dials(ui, &mut dials);
                        if widgets::lamp_row(ui, "Freeze", fx.freeze, true)
                            .on_hover_text("Hold the reverb as it is, ringing on, while new notes play dry over it")
                            .clicked()
                        {
                            fx.freeze = !fx.freeze;
                        }
                        // the shimmer's own, greyed out in the other spaces
                        let shimmer = fx.space == Space::Shimmer;
                        strip_rule(ui, &t);
                        ui.label(egui::RichText::new("Shimmer").font(t.font(10.0)).color(if shimmer { t.text_dim } else { t.text_disabled }));
                        for s in Interval::ALL {
                            if widgets::lamp_row(ui, s.label(), fx.shimmer_interval == s, shimmer)
                                .on_hover_text("The interval the shimmer's tail is pitched by")
                                .clicked()
                            {
                                fx.shimmer_interval = s;
                            }
                        }
                        ui.add_space(2.0);
                        let mut dials = vec![
                            Amt::new("Feedback", &mut fx.shimmer, 0.5, "How much of the pitched tail is fed back", ("subtle", "intense"))
                                .enabled(shimmer),
                            Amt::new("Detune", &mut fx.shimmer_detune, 0.0, "Split the shimmer into a sharp and a flat copy", ("pure", "wide"))
                                .enabled(shimmer),
                        ];
                        mini_dials(ui, &mut dials);
                    });
                    // ---- echo: a lamp for each time and for ping-pong, then its dials
                    let e = &mut fx.echo;
                    fx_strip(ui, &t, "Echo", "The shared tape echo; how much of each track goes in is set on the mixer", |ui| {
                        for s in EchoTime::ALL {
                            if widgets::lamp_row(ui, s.label(), e.time == s, true).on_hover_text("Echo time, in step with the tempo").clicked() {
                                e.time = s;
                            }
                        }
                        strip_rule(ui, &t);
                        if widgets::lamp_row(ui, "Ping-pong", e.ping_pong, true).on_hover_text("Repeats bounce left and right").clicked() {
                            e.ping_pong = !e.ping_pong;
                        }
                        strip_rule(ui, &t);
                        let mut dials = vec![
                            Amt::new("Repeats", &mut e.feedback, 0.45, "How many times it echoes", ("one", "endless")),
                            Amt::new("Tone", &mut e.tone, 0.4, "Each repeat darker, like tape", ("dark", "bright")),
                            Amt::new("Wow", &mut e.wow, 0.2, "Tape wobble on the repeats", ("steady", "warped")),
                            Amt::new("To reverb", &mut e.to_reverb, 0.5, "How much of the echo goes on into the reverb", ("dry", "wet")),
                        ];
                        mini_dials(ui, &mut dials);
                    });
                    // ---- ensemble and tuning
                    let mut noir = false;
                    fx_strip(ui, &t, "Ensemble", "A string-machine chorus, worn tape, analogue warmth, and the tuning", |ui| {
                        widgets::unit_dial(
                            ui,
                            "Ensemble",
                            "A string-machine chorus on the tracks that ask for it (E on the mixer). Straight up is off; turn right for lush",
                            &mut fx.ensemble,
                            0.0,
                            10.0,
                            widgets::DialLayout::Under,
                            |v| format!("{:.0}%", v * 100.0),
                        );
                        widgets::unit_dial(
                            ui,
                            "Tape",
                            "Worn tape over the whole mix: the pitch wows and flutters, loud moments saturate, the top end dulls. Straight up is off",
                            &mut fx.tape,
                            0.0,
                            10.0,
                            widgets::DialLayout::Under,
                            |v| format!("{:.0}%", v * 100.0),
                        );
                        strip_rule(ui, &t);
                        if widgets::lamp_row(ui, "Warmth", fx.warmth_on, true)
                            .on_hover_text(
                                "Analogue warmth over the whole piece: a valve stage's soft saturation (mostly even harmonics), \
                                 a lift in the low mids and a softened top, at about the same loudness. Not tape: no wow, no hiss",
                            )
                            .clicked()
                        {
                            fx.warmth_on = !fx.warmth_on;
                        }
                        ui.add_enabled_ui(fx.warmth_on, |ui| {
                            widgets::unit_dial(
                                ui,
                                "Warm",
                                "How much warmth: a touch of colour to a rich, thick valve sound",
                                &mut fx.warmth,
                                0.5,
                                10.0,
                                widgets::DialLayout::Under,
                                |v| format!("{:.0}%", v * 100.0),
                            );
                        });
                        strip_rule(ui, &t);
                        ui.label(egui::RichText::new("Tuning").font(t.font(10.0)).color(t.text_dim));
                        for tu in Tuning::ALL {
                            let short = tu.label().split(" (").next().unwrap_or(tu.label());
                            if widgets::lamp_row(ui, short, fx.tuning == tu, true).on_hover_text(tu.label()).clicked() {
                                fx.tuning = tu;
                            }
                        }
                        strip_rule(ui, &t);
                        let w = ui.available_width();
                        noir = ui
                            .add_sized(vec2(w, 20.0), egui::Button::new(egui::RichText::new("Noir sound").font(t.font(10.5))))
                            .on_hover_text("Back to the vast, dark hall, slow tape echo and ensemble the app starts with")
                            .clicked();
                    });
                    if noir {
                        *fx = dd_seq::project::noir_fx();
                    }
                });
            });
        }
        self.pachinko_ui(ui, &t);
    }

    /// The Pachinko note gates (D32): each unit's rate, chance, déjà vu, loop length and
    /// pattern, then which tracks' notes go through which side of which unit.
    fn pachinko_ui(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        use dd_seq::pachinko::{Rate, Route, UNITS};
        let p = &mut self.doc.project;
        ui.add_space(6.0);
        // the two units and their routing in one box: one module, as on a rack
        widgets::inset(ui, |ui| {
            egui::Frame::new()
                .stroke(egui::Stroke::new(1.0, t.accent.gamma_multiply(0.45)))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
            ui.label(egui::RichText::new("Pachinko").font(t.semibold(12.5)).color(t.accent)).on_hover_text(
                "Two note gates, A and B, after a eurorack random-gate module, and which tracks go through which",
            );
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (u, unit) in p.pachinko.iter_mut().enumerate() {
                    let name = ["A", "B"][u % UNITS];
                    fx_strip(
                        ui,
                        t,
                        name,
                        "A note gate, after a eurorack random-gate module: each step a ball falls left or right. Tracks routed to its left output play the notes of the steps whose ball fell left, tracks on its right the rest",
                        |ui| {
                            ui.label(egui::RichText::new("Step").font(t.font(10.0)).color(t.text_dim));
                            for r in Rate::ALL {
                                if widgets::lamp_row(ui, r.label(), unit.rate == r, true)
                                    .on_hover_text("How often a ball falls: notes struck in one step share it")
                                    .clicked()
                                {
                                    unit.rate = r;
                                }
                            }
                            strip_rule(ui, t);
                            let mut len = (unit.length.clamp(1, 16) as f32 - 1.0) / 15.0;
                            let mut dials = vec![
                                Amt::new(
                                    "Chance",
                                    &mut unit.chance,
                                    0.5,
                                    "How often a ball falls left: the left output's notes play this often, the right output's the rest",
                                    ("mostly right", "mostly left"),
                                ),
                                Amt::new(
                                    "Déjà vu",
                                    &mut unit.dejavu,
                                    0.0,
                                    "How often a ball repeats one from the loop instead of falling anew; all the way round, the pattern loops for ever",
                                    ("new every time", "locked"),
                                ),
                                Amt::new("Length", &mut len, 7.0 / 15.0, "How many balls the loop holds", ("1", "16"))
                                    .shown(|v| format!("{}", (1.0 + v * 15.0).round())),
                            ];
                            mini_dials(ui, &mut dials);
                            drop(dials);
                            unit.length = (1.0 + len * 15.0).round().clamp(1.0, 16.0) as u8;
                            strip_rule(ui, t);
                            let w = ui.available_width();
                            if ui
                                .add_sized(vec2(w, 20.0), egui::Button::new(egui::RichText::new(format!("Pattern {}", unit.seed)).font(t.font(10.5))))
                                .on_hover_text("Drop a different set of balls (a new seed); the same pattern number always drops the same balls")
                                .clicked()
                            {
                                unit.seed = unit.seed % 999 + 1;
                            }
                        },
                    );
                }
                // beside them, which tracks go through which
                egui::Frame::new().fill(t.inset).corner_radius(4.0).inner_margin(egui::Margin::symmetric(5, 4)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Routing").font(t.semibold(11.5)).color(t.accent)).on_hover_text(
                "Which tracks' notes go through which unit: L plays the steps whose ball fell left, R the rest. A track routed nowhere plays every note. The reverb and echo sends are unchanged, on the mixer",
            );
            ui.add_space(2.0);
            egui::Grid::new("pachinko-routes").num_columns(UNITS * 2 + 1).spacing(vec2(3.0, 2.0)).show(ui, |ui| {
                ui.label("");
                for u in 0..UNITS {
                    ui.label(egui::RichText::new(["A L", "B L"][u]).font(t.font(10.0)).color(t.text_dim));
                    ui.label(egui::RichText::new(["A R", "B R"][u]).font(t.font(10.0)).color(t.text_dim));
                }
                ui.end_row();
                for tr in p.tracks.iter_mut() {
                    ui.add_sized(
                        vec2((ui.available_width() - 4.0 * 24.0).clamp(30.0, 90.0), 18.0),
                        egui::Label::new(egui::RichText::new(&tr.name).font(t.font(10.5)).color(rgb(tr.color))).truncate(),
                    );
                    for u in 0..UNITS as u8 {
                        for right in [false, true] {
                            let r = Route { unit: u, right };
                            let mut on = tr.route == Some(r);
                            let help = format!(
                                "Send {}'s notes through Pachinko {} {}; click again to play every note",
                                tr.name,
                                ["A", "B"][u as usize % UNITS],
                                if right { "right (the steps whose ball fell right)" } else { "left (the steps whose ball fell left)" }
                            );
                            if toggle(ui, if right { "R" } else { "L" }, &mut on, t.accent, &help) {
                                tr.route = on.then_some(r);
                            }
                        }
                    }
                    ui.end_row();
                }
            });
                });
            });
                });
        });
    }

    fn score_tab(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        self.composer_ui(ui, &t);
        let untouched = self.doc.project.untouched();
        let composed = self.doc.project.recipe.is_some();
        let (mut dice, mut again) = (None, false);
        let keep = &mut self.settings.keep_sounds;
        let vary = &mut self.settings.vary_dials;
        let p = &mut self.doc.project;
        // writing, then the tempo and length as dials, the metre as lamps
        ui.add_space(6.0);
        widgets::inset(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                fx_strip(ui, &t, "Compose", "Write a new piece, new notes, or the piece again", |ui| {
                    if widgets::push_button(ui, "🎲 New piece", ui.available_width(), true)
                        .on_hover_text("New notes (a new seed, key and mode) and a new arrangement of sections")
                        .clicked()
                    {
                        dice = Some(true);
                    }
                    if widgets::push_button(ui, "New notes", ui.available_width(), composed)
                        .on_hover_text("New notes (a new seed, key and mode) to the sections as they are")
                        .clicked()
                    {
                        dice = Some(false);
                    }
                    if widgets::push_button(ui, "Write again", ui.available_width(), composed && !untouched)
                        .on_hover_text("Replace your edits with the piece as composed, at this tempo and length")
                        .clicked()
                    {
                        again = true;
                    }
                    strip_rule(ui, &t);
                    if widgets::lamp_row(ui, "Keep sounds", *keep, true)
                        .on_hover_text(
                            "New seeds keep my sounds and mix. Off: each seed picks its own instruments and hall. On: tracks keep the sounds and mixer settings you chose. A new style always brings its own sounds",
                        )
                        .clicked()
                    {
                        *keep = !*keep;
                    }
                    if widgets::lamp_row(ui, "Vary dials", *vary, true)
                        .on_hover_text(
                            "New notes turn each track's density, complexity and variety somewhere new, for a new texture as well as new notes: thinner or busier, bare fifths or rich chords, arpeggios, passing notes, notes varied and ornamented. Off: the dials stay where you set them",
                        )
                        .clicked()
                    {
                        *vary = !*vary;
                    }
                });
                let style_tempo = p.recipe.map_or(72.0, |r| r.style.tempo()) as f32;
                fx_strip(ui, &t, "Tempo", "The tempo and the length; a composed piece is written again to fit when you let go", |ui| {
                    let mut bpm = p.bpm as f32;
                    let mut bars = p.length_bars as f32;
                    let mut k = vec![
                        widgets::Knob::new(
                            "Tempo",
                            &mut bpm,
                            (30.0, 200.0),
                            style_tempo,
                            0,
                            " bpm",
                            "Beats per minute. Straight up is the style's own tempo",
                        ),
                        widgets::Knob::new(
                            "Length",
                            &mut bars,
                            (1.0, 400.0),
                            48.0,
                            0,
                            " bars",
                            "The shortest the piece is; it grows to hold every note. Straight up is 48 bars",
                        )
                        .log(),
                    ];
                    widgets::knob_rows(ui, &mut k);
                    if (bpm as f64 - p.bpm).abs() > 1e-6 {
                        p.bpm = (bpm as f64).round();
                    }
                    let bars = bars.round().max(1.0) as u32;
                    if bars != p.length_bars {
                        // the sections share the change
                        p.stretch_to(bars);
                    }
                    let secs = p.music_secs().round() as u64;
                    ui.label(
                        egui::RichText::new(format!(
                            "{} bars, {}:{:02}\nplus a {:.0} s tail",
                            p.bars(),
                            secs / 60,
                            secs % 60,
                            dd_seq::project::TAIL_SECS
                        ))
                        .font(t.font(10.0))
                        .color(t.text_dim),
                    );
                });
                fx_strip(ui, &t, "Metre", "Beats in a bar, and the beat's note value", |ui| {
                    for m in [(4u32, 4u32), (3, 4), (6, 8), (5, 4), (7, 8), (15, 8)] {
                        if widgets::lamp_row(ui, &format!("{}/{}", m.0, m.1), p.meter == m, true).clicked() {
                            p.meter = m;
                        }
                    }
                });
            });
        });
        if let Some(sections) = dice {
            self.new_piece(sections);
        } else if again && let Some(r) = self.doc.project.recipe {
            self.recompose(r, true, true);
        }
        ui.add_space(8.0);
        // the sections as a swim lane on the left, the parts to drag into it on the right
        {
            let length_bars = self.doc.project.length_bars;
            let mut blocks = self.doc.project.arrangement();
            let labels = dd_seq::project::block_labels(&blocks);
            let before = blocks.clone();
            // where each block came from, so the notes and bar levels move with their sections
            let mut origin: Vec<Option<usize>> = (0..blocks.len()).map(Some).collect();
            let mut remove = None;
            let mut menu_act: Option<crate::roll::SectionAct> = None;
            let mut rows: Vec<Rect> = Vec::new();
            let mut lane = Rect::NOTHING;
            let dragging = egui::DragAndDrop::payload::<SectionDrag>(ui.ctx()).map(|d| *d);
            let pointer = ui.ctx().pointer_interact_pos();
            widgets::inset(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let w = ui.available_width() - crate::mixer_ui::STRIP_W - 6.0 - 20.0;
                    rack_strip_w(
                        ui,
                        &t,
                        "Sections",
                        "The score's sections in order. Drag a part in from the right, drag a section by its grip to move it, × to take it out; set each one's length by dragging its end on the Sections strip above the roll. A composed piece is written again to follow them.",
                        None,
                        w,
                        |ui| {
                            let top = ui.cursor().top();
                            for (i, b) in blocks.iter().enumerate() {
                                let (r, body) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
                                let moving = matches!(dragging, Some(SectionDrag::Move(k)) if k == i);
                                let painter = ui.painter();
                                painter.rect_filled(r, 3.0, if moving { t.hover } else { t.chrome });
                                painter.rect_filled(Rect::from_min_size(r.min, vec2(3.0, r.height())), 1.5, t.accent);
                                // the grip
                                let gr = Rect::from_min_size(r.min + vec2(5.0, 0.0), vec2(14.0, r.height()));
                                let grip = ui
                                    .interact(gr, ui.scope_id().with(("lane-grip", i)), Sense::drag())
                                    .on_hover_cursor(egui::CursorIcon::Grab)
                                    .on_hover_text("Drag to move this section");
                                grip.dnd_set_drag_payload(SectionDrag::Move(i));
                                let gc = if grip.hovered() { t.text } else { t.text_dim };
                                for dy in [-3.0, 0.0, 3.0] {
                                    painter.hline(gr.x_range().shrink(3.0), gr.center().y + dy, Stroke::new(1.0, gc));
                                }
                                // the name: click for the section's menu (its name, part, new notes…)
                                let nr = Rect::from_min_max(pos2(gr.right() + 2.0, r.top() + 2.0), pos2(r.right() - 70.0, r.bottom() - 2.0));
                                let name_resp = ui
                                    .interact(nr, ui.scope_id().with(("lane-name", i)), Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text("Click to rename it, change its part, write new notes or duplicate it");
                                let painter = ui.painter();
                                if name_resp.hovered() {
                                    painter.rect_filled(nr, 3.0, t.hover);
                                }
                                let galley = painter.layout_no_wrap(labels[i].clone(), t.semibold(11.0), t.text);
                                let w = galley.size().x;
                                painter.galley(pos2(nr.left() + 2.0, r.center().y - galley.size().y / 2.0), galley, t.text);
                                if let Some(part) = b.part.filter(|_| b.own_name().is_some()) {
                                    painter.text(
                                        pos2(nr.left() + w + 8.0, r.center().y),
                                        Align2::LEFT_CENTER,
                                        part.label(),
                                        t.font(10.0),
                                        t.text_dim,
                                    );
                                }
                                painter.text(pos2(nr.right() - 2.0, r.center().y), Align2::RIGHT_CENTER, "▾", t.font(10.0), t.text_dim);
                                let keep_open = egui::PopupCloseBehavior::CloseOnClickOutside;
                                egui::Popup::menu(&name_resp).close_behavior(keep_open).show(|ui| {
                                    if let Some(a) = self.section_menu(ui, i) {
                                        menu_act = Some(a);
                                    }
                                });
                                // its length, and the × to take it out
                                let xr = Rect::from_center_size(pos2(r.right() - 10.0, r.center().y), vec2(16.0, 16.0));
                                painter.text(
                                    pos2(xr.left() - 4.0, r.center().y),
                                    Align2::RIGHT_CENTER,
                                    format!("{} bar{}", b.bars, if b.bars == 1 { "" } else { "s" }),
                                    t.font(10.5),
                                    t.text_label,
                                );
                                let x = ui.interact(xr, ui.scope_id().with(("lane-x", i)), Sense::click()).on_hover_text("Take this section out");
                                if x.hovered() {
                                    painter.rect_filled(xr, 3.0, t.hover);
                                }
                                let xc = if x.hovered() { t.text } else { t.text_dim };
                                let d = 3.5;
                                painter.line_segment([xr.center() + vec2(-d, -d), xr.center() + vec2(d, d)], Stroke::new(1.3, xc));
                                painter.line_segment([xr.center() + vec2(-d, d), xr.center() + vec2(d, -d)], Stroke::new(1.3, xc));
                                if x.clicked() {
                                    remove = Some(i);
                                }
                                let body = body.on_hover_text("Right-click for its menu");
                                egui::Popup::context_menu(&body).close_behavior(keep_open).show(|ui| {
                                    if let Some(a) = self.section_menu(ui, i) {
                                        menu_act = Some(a);
                                    }
                                });
                                rows.push(r);
                            }
                            if blocks.is_empty() {
                                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                                ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, t.divider), StrokeKind::Inside);
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, "Drag a part here", t.font(10.5), t.text_dim);
                            }
                            // room at the foot to drop onto
                            ui.add_space(8.0);
                            lane = Rect::from_min_max(pos2(ui.min_rect().left(), top), pos2(ui.min_rect().right(), ui.cursor().top()));
                        },
                    );
                    fx_strip(ui, &t, "Parts", "Drag a part into the sections, or click it to add it at the end", |ui| {
                        for part in Part::ALL {
                            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click_and_drag());
                            let painter = ui.painter();
                            painter.rect_filled(r, 3.0, if resp.hovered() { t.hover } else { t.chrome });
                            painter.rect_stroke(r, 3.0, Stroke::new(1.0, t.accent.gamma_multiply(0.5)), StrokeKind::Inside);
                            painter.text(pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, "+", t.semibold(11.0), t.accent);
                            painter.text(pos2(r.left() + 17.0, r.center().y), Align2::LEFT_CENTER, part.label(), t.font(11.0), t.text);
                            let resp = resp
                                .on_hover_cursor(egui::CursorIcon::Grab)
                                .on_hover_text(format!("{}. Drag it into place, or click to add it at the end.", part.help()));
                            resp.dnd_set_drag_payload(SectionDrag::New(part));
                            if resp.clicked() {
                                if blocks.is_empty() {
                                    // the first section spans the piece
                                    blocks.push(Block::new(part, length_bars.max(1)));
                                } else {
                                    blocks.push(new_block(&blocks, part));
                                }
                                origin.push(None);
                            }
                        }
                    });
                });
            });
            if let Some(i) = remove {
                blocks.remove(i);
                origin.remove(i);
            }
            // a section being dragged: show where it will land, and put it there on release
            if let (Some(what), Some(at)) = (dragging, pointer)
                && remove.is_none()
            {
                let area = lane.expand(8.0);
                let slot = rows.iter().filter(|r| r.center().y < at.y).count();
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                let label = match what {
                    SectionDrag::Move(i) => labels.get(i).cloned().unwrap_or_default(),
                    SectionDrag::New(part) => format!("+ {}", part.label()),
                };
                let ghost = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("section-ghost")));
                ghost.text(at + vec2(14.0, 0.0), Align2::LEFT_CENTER, label, t.semibold(12.0), t.accent);
                if area.contains(at) {
                    let y = match (rows.get(slot), rows.last()) {
                        (Some(r), _) => r.top() - 1.0,
                        (None, Some(r)) => r.bottom() + 1.0,
                        (None, None) => lane.top() + 6.0,
                    };
                    ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, ui.scope_id().with("lane-drop"))).hline(
                        lane.x_range(),
                        y,
                        Stroke::new(2.0, t.accent),
                    );
                    if ui.input(|i| i.pointer.any_released()) {
                        egui::DragAndDrop::clear_payload(ui.ctx());
                        match what {
                            SectionDrag::Move(i) if i < blocks.len() => {
                                let to = if slot > i { slot - 1 } else { slot };
                                let (b, o) = (blocks.remove(i), origin.remove(i));
                                blocks.insert(to, b);
                                origin.insert(to, o);
                            }
                            SectionDrag::New(part) => {
                                let b = if blocks.is_empty() { Block::new(part, length_bars.max(1)) } else { new_block(&blocks, part) };
                                blocks.insert(slot.min(blocks.len()), b);
                                origin.insert(slot.min(origin.len()), None);
                            }
                            _ => {}
                        }
                    }
                }
            }
            if let Some(a) = menu_act {
                egui::Popup::close_all(ui.ctx());
                self.section_action(a);
            } else if blocks != before {
                self.apply_arrangement(blocks, origin);
            }
        }
    }

    /// The composer's first row: the style, and the key (scale and mode side by side,
    /// with the density and seed under them).
    fn composer_ui(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let untouched = self.doc.project.untouched();
        let mut new_style = None;
        // what the Mashups pane asks for, done once the recipe is let go
        let mut load: Option<crate::app::SavedMashup> = None;
        let mut said: Option<String> = None;
        let (bpm, meter, bars, title) =
            (self.doc.project.bpm, self.doc.project.meter, self.doc.project.length_bars, self.doc.project.title.clone());
        let mashup = &mut self.mashup;
        let saved = &mut self.settings.mashups;
        let remix_amount = &mut self.settings.remix;
        let mut remix_now = false;
        ui.add_space(10.0);
        let Some(r) = &mut self.doc.project.recipe else {
            widgets::note(ui, "Written by hand or imported", GUIDE_COMPOSER);
            return;
        };
        let status = if untouched { "Composed" } else { "Edited by hand" };
        widgets::note(ui, egui::RichText::new(status).color(if untouched { t.text_dim } else { t.caution }).text(), GUIDE_COMPOSER);
        ui.add_space(4.0);
        widgets::inset(ui, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                // the styles in their groups, in as many columns as the panel has room for
                let w = ui.available_width() - 10.0;
                rack_strip_w(ui, t, "Style", "How the composer writes. Choosing one sets its tempo", None, w, |ui| {
                    // the mashup switch: on, the styles are picked (two or three) rather than chosen
                    let was = mashup.on;
                    if widgets::lamp_row(ui, "Mashup", mashup.on, true)
                        .on_hover_text("Play two or three styles as one piece: pick them in order (the first leads, with its tempo, key and sections), then Make mashup")
                        .clicked()
                    {
                        mashup.on = !mashup.on;
                    }
                    if mashup.on && !was {
                        mashup.pick = dd_seq::mashup::styles(r);
                    }
                    if dd_seq::mashup::is_mashup(r) && !mashup.on {
                        let names = dd_seq::mashup::styles(r).iter().map(|s| s.label()).collect::<Vec<_>>().join(" + ");
                        ui.label(egui::RichText::new(format!("This piece is a mashup: {names}")).font(t.font(10.5)).color(t.accent));
                    }
                    // the way out: one style again, Nocturne, written afresh
                    if (dd_seq::mashup::is_mashup(r) || mashup.on)
                        && ui
                            .button("⎋ Leave mashup")
                            .on_hover_text("Back to a single style: the piece is written again as Nocturne, at its tempo")
                            .clicked()
                    {
                        mashup.on = false;
                        mashup.pick.clear();
                        r.style = Style::Nocturne;
                        r.with = [None; 2];
                        Style::Nocturne.settle(r);
                        new_style = Some(Style::Nocturne);
                        said = Some("Out of the mashup: Nocturne again".into());
                    }
                    ui.add_space(2.0);
                    // (a style no longer offered only while the piece is in it)
                    let groups: Vec<(&str, &str, Vec<Style>)> = Style::FAMILIES
                        .iter()
                        .map(|(name, help, styles)| {
                            (*name, *help, styles.iter().copied().filter(|s| s.offered() || r.style == *s).collect::<Vec<_>>())
                        })
                        .filter(|g| !g.2.is_empty())
                        .collect();
                    let n = ((ui.available_width() / 118.0).floor() as usize).clamp(2, 4);
                    let cols = style_columns(&groups.iter().map(|g| g.2.len()).collect::<Vec<_>>(), n);
                    ui.columns(n, |c| {
                        for (col, ui) in cols.iter().zip(c.iter_mut()) {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for (gi, &g) in col.iter().enumerate() {
                                let (name, help, styles) = &groups[g];
                                if gi > 0 {
                                    ui.add_space(6.0);
                                }
                                ui.label(egui::RichText::new(*name).font(t.semibold(11.0)).color(t.text_label)).on_hover_text(*help);
                                for &s in styles {
                                    let key =
                                        s.key().map_or(String::new(), |(k, m)| format!(" in {} {}", KEY_NAMES[k as usize], m.label()));
                                    let metre = s.meter().map_or(String::new(), |(a, b)| format!(" in {a}/{b}"));
                                    let length = s.bars().map_or(String::new(), |b| format!(", {b} bars"));
                                    let help = format!("{}. Choosing it sets {} bpm{key}{metre}{length}.", s.help(), s.tempo());
                                    if mashup.on {
                                        let at = mashup.pick.iter().position(|p| *p == s);
                                        let label = match at {
                                            Some(i) => format!("{}  {}", ["①", "②", "③"][i.min(2)], s.label()),
                                            None => s.label().to_string(),
                                        };
                                        if widgets::lamp_row(ui, &label, at.is_some(), true).on_hover_text(help).clicked() {
                                            match at {
                                                Some(i) => {
                                                    mashup.pick.remove(i);
                                                }
                                                None if mashup.pick.len() < 3 => mashup.pick.push(s),
                                                None => said = Some("A mashup takes three styles at most: take one out first".into()),
                                            }
                                        }
                                    } else if widgets::lamp_row(ui, s.label(), r.style == s, true).on_hover_text(help).clicked()
                                        && (r.style != s || dd_seq::mashup::is_mashup(r))
                                    {
                                        r.style = s;
                                        r.with = [None; 2];
                                        s.settle(r);
                                        new_style = Some(s);
                                    }
                                }
                            }
                        }
                    });
                    if mashup.on {
                        ui.add_space(4.0);
                        let names = mashup.pick.iter().map(|s| s.label()).collect::<Vec<_>>().join(" + ");
                        let hint = match mashup.pick.len() {
                            0 => "Pick two or three styles, the lead first".to_string(),
                            1 => format!("{names}, and one or two more"),
                            _ => format!("{names}: {} leads", mashup.pick[0].label()),
                        };
                        ui.label(egui::RichText::new(hint).font(t.font(10.5)).color(t.text_dim));
                        let ready = mashup.pick.len() >= 2;
                        ui.horizontal(|ui| {
                        // the dice: two or three styles picked at random, written with new notes
                        if widgets::push_button(ui, "🎲 Random mashup", PUSH_W, true)
                            .on_hover_text("Pick two or three styles at random (the first leads) and write them as a mashup with new notes")
                            .clicked()
                        {
                            mashup.pick = dd_seq::mashup::random_styles(crate::app::entropy());
                            let lead = mashup.pick[0];
                            r.style = lead;
                            r.with = [mashup.pick.get(1).copied(), mashup.pick.get(2).copied()];
                            r.seed = crate::app::entropy() % 1_000_000;
                            lead.settle(r);
                            new_style = Some(lead);
                            let names = mashup.pick.iter().map(|s| s.label()).collect::<Vec<_>>().join(" + ");
                            said = Some(format!("Random mashup: {names}, {} leading (seed {})", lead.label(), r.seed));
                        }
                        if widgets::push_button(ui, "Make mashup", PUSH_W, ready)
                            .on_hover_text("Write the picked styles as one piece over the lead's sections: each section led by one style in turn, the others under it")
                            .clicked()
                        {
                            let lead = mashup.pick[0];
                            r.style = lead;
                            r.with = [mashup.pick.get(1).copied(), mashup.pick.get(2).copied()];
                            lead.settle(r);
                            new_style = Some(lead);
                            said = Some(format!("Mashup: {names}, {} leading", lead.label()));
                        }
                        });
                    }
                });
                // Fogline's controls (D70), while it's one of the piece's styles
                if dd_seq::mashup::styles(r).contains(&Style::Fogline) {
                    fogline_controls(ui, t, &mut r.controls, w);
                }
                // remix: the piece made into another from where it is, by an amount (D67)
                rack_strip_w(
                    ui,
                    t,
                    "Remix",
                    "Make this piece (a mashup or one style) into another from where it is: a touch to radical. Undo brings it back",
                    None,
                    w,
                    |ui| {
                        let what = match (*remix_amount * 100.0).round() as u32 {
                            0 => "Nothing changes at 0",
                            1..=29 => "The dials nudged, a few notes varied",
                            30..=44 => "The dials turned, more notes varied; in a mashup, other styles lead",
                            45..=59 => "And breakdowns: tracks dropping out of sections",
                            _ => "And new notes for some tracks: a new piece from this one",
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            ui.allocate_ui_with_layout(vec2(56.0, 52.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                                widgets::unit_dial(
                                    ui,
                                    "Amount",
                                    "How far the remix goes. Left, very slight: the dials nudged and a few notes varied. Past a third, in a mashup, other styles lead some sections; past 45%, breakdowns, tracks dropping out of a section; past 60%, new notes for some tracks; all the way right, a radical remix",
                                    remix_amount,
                                    REMIX_USUAL,
                                    12.0,
                                    widgets::DialLayout::UnderWithValue,
                                    |v| format!("{:.0}%", v * 100.0),
                                );
                            });
                            if widgets::push_button(ui, "🔀 Remix", 90.0, *remix_amount >= 0.005)
                                .on_hover_text("Remix the piece by this much (again for another remix; Undo brings the last one back)")
                                .clicked()
                            {
                                remix_now = true;
                            }
                            ui.add(egui::Label::new(egui::RichText::new(what).font(t.font(10.5)).color(t.text_dim)).wrap());
                        });
                    },
                );
                // the mashups kept, to make again
                rack_strip_w(ui, t, "Mashups", "Mashups you saved: click one to make it again", None, w, |ui| {
                    let this = dd_seq::mashup::is_mashup(r);
                    if widgets::push_button(ui, "Save this mashup", PUSH_W, this)
                        .on_hover_text(if this {
                            "Add this mashup (its styles, seed, key, tempo and length) to the list; save as many as you like"
                        } else {
                            "Make a mashup first"
                        })
                        .clicked()
                    {
                        said = Some(match crate::app::save_mashup(saved, &title, *r, bpm, meter, bars) {
                            Ok(name) => format!("Saved the mashup \u{201c}{name}\u{201d} ({} saved)", saved.len()),
                            Err(name) => format!("This mashup is saved already, as \u{201c}{name}\u{201d}"),
                        });
                    }
                    if saved.is_empty() {
                        ui.label(egui::RichText::new("None saved yet.").font(t.font(10.5)).color(t.text_dim));
                    }
                    let mut gone = None;
                    for (i, m) in saved.iter().enumerate() {
                        let names = dd_seq::mashup::styles(&m.recipe).iter().map(|s| s.label()).collect::<Vec<_>>().join(" + ");
                        let current = this && *r == m.recipe && (bpm, meter, bars) == (m.bpm, m.meter, m.bars);
                        ui.horizontal(|ui| {
                            if ui.small_button("×").on_hover_text("Take it out of the list").clicked() {
                                gone = Some(i);
                            }
                            let label = format!("{}  ·  {names}", m.name);
                            if widgets::lamp_row(ui, &label, current, true)
                                .on_hover_text(format!(
                                    "{names}, in {}, seed {}, {} bars at {} bpm. Click to make it again",
                                    m.recipe.key_label(),
                                    m.recipe.seed,
                                    m.bars,
                                    m.bpm
                                ))
                                .clicked()
                            {
                                load = Some(m.clone());
                            }
                        });
                    }
                    if let Some(i) = gone {
                        let m = saved.remove(i);
                        said = Some(format!("Took \u{201c}{}\u{201d} out of the mashups", m.name));
                    }
                });
                rack_strip_w(ui, t, "Key", "The key, the mode, how busy it is, and the seed", None, w, |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.columns(2, |c| {
                        let (l, rr) = c.split_at_mut(1);
                        let (ks, ms) = (&mut l[0], &mut rr[0]);
                        ks.spacing_mut().item_spacing.y = 2.0;
                        ms.spacing_mut().item_spacing.y = 2.0;
                        // the twelve keys as lamps, two across
                        widgets::strip_heading(ks, "Scale", true);
                        for (i, pair) in KEY_NAMES.chunks(2).enumerate() {
                            ks.columns(2, |c| {
                                for (j, name) in pair.iter().enumerate() {
                                    let k = (i * 2 + j) as u8;
                                    if widgets::lamp_row(&mut c[j], name, r.root % 12 == k, true).on_hover_text("The tonic").clicked() {
                                        r.root = k;
                                    }
                                }
                            });
                        }
                        widgets::strip_heading(ms, "Mode", true);
                        // (and the style's own mode where it's none of those: Canopy's Lydian)
                        let own = r.style.mode().filter(|m| !Mode::ALL.contains(m));
                        for m in Mode::ALL.into_iter().chain(own) {
                            let help = "The scale: minor, Dorian, Phrygian or harmonic minor (or the style's own)";
                            if widgets::lamp_row(ms, m.label(), r.mode == m, true).on_hover_text(help).clicked() {
                                r.mode = m;
                            }
                        }
                    });
                    strip_rule(ui, t);
                    ui.columns(2, |c| {
                        let mut k = vec![widgets::Knob::amount(
                            "Density",
                            &mut r.density,
                            0.5,
                            ("sparse", "busy"),
                            "How busy the bells, plucks and drums are",
                        )];
                        widgets::knob_rows(&mut c[0], &mut k);
                        let ui = &mut c[1];
                        widgets::strip_heading(ui, "Seed", true);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            // a fixed width and small figures, so no seed widens the strip
                            ui.style_mut().override_font_id = Some(t.mono(10.0));
                            let arrow = |s: &str| egui::Button::new(egui::RichText::new(s).font(t.font(9.0)));
                            if ui.add_sized(vec2(15.0, 18.0), arrow("◀")).on_hover_text("The previous seed").clicked() {
                                r.seed = r.seed.saturating_sub(1);
                            }
                            ui.add_sized(vec2(46.0, 18.0), egui::DragValue::new(&mut r.seed).range(0..=999_999))
                                .on_hover_text("The same seed, key, tempo and length always write the same piece");
                            if ui.add_sized(vec2(15.0, 18.0), arrow("▶")).on_hover_text("The next seed").clicked() {
                                r.seed = (r.seed + 1).min(999_999);
                            }
                        });
                    });
                });
            });
        });
        if remix_now {
            self.remix();
        }
        if let Some(m) = load {
            // a saved mashup made again: its recipe, tempo, metre and length together
            let p = &mut self.doc.project;
            p.recipe = Some(m.recipe);
            p.bpm = m.bpm;
            p.meter = m.meter;
            p.length_bars = m.bars;
            self.mashup.on = false;
            said = Some(format!("Made the mashup \u{201c}{}\u{201d} again", m.name));
        }
        if let Some(s) = new_style {
            // the style's own tempo (and metre, if it has one); the piece is written again
            // for them together
            self.doc.project.bpm = s.tempo();
            self.doc.project.meter = s.meter_from(self.doc.project.meter);
            // (and its length, where it is written for one: Deep Field's ten minutes)
            if let Some(bars) = s.bars() {
                self.doc.project.length_bars = bars;
            }
            let key = s.key().map_or(String::new(), |(k, m)| format!(" in {} {}", KEY_NAMES[k as usize], m.label()));
            self.status = format!("{}: {}, at {} bpm{key}", s.label(), s.help(), s.tempo());
        }
        if let Some(s) = said {
            self.status = s;
        }
    }

    fn gallery_tab(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        let photos = self.doc.gallery.photos().unwrap_or_default();
        let mut choose = false;
        let mut square = false;
        let grid_now = Grid::of(&self.doc.project);
        let composed = self.doc.project.recipe.is_some_and(|r| !r.square);
        // the shortest image as the plan stands, for the fades that must fit within it
        let shortest = {
            let n = if photos.is_empty() { self.doc.gallery.images } else { photos.len() as u32 };
            let h = self.doc.plan_for(n as usize).holds().0;
            if h.is_finite() { h } else { 0.0 }
        };
        let g = &mut self.doc.gallery;
        widgets::section(ui, "photos", "Photos", true, |ui| {
            widgets::inset(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Choose photo folder…").clicked() {
                        choose = true;
                    }
                    if g.folder.is_some() && ui.small_button("×").on_hover_text("No photos").clicked() {
                        g.folder = None;
                    }
                });
                if let Some(d) = &g.folder {
                    ui.label(
                        egui::RichText::new(match g.left_out.len() {
                            0 => format!("{} photos in {}", photos.len(), d.display()),
                            k => format!("{} photos in {}, {k} left out", photos.len(), d.display()),
                        })
                        .font(t.font(10.5))
                        .color(t.text_dim),
                    );
                }
                ui.horizontal(|ui| {
                    ui.label("Order");
                    ui.selectable_value(&mut g.order, PhotoOrder::Name, "By name");
                    ui.selectable_value(&mut g.order, PhotoOrder::Date, "By date");
                    ui.add_enabled_ui(!g.arranged.is_empty(), |ui| {
                        ui.selectable_value(&mut g.order, PhotoOrder::Custom, "Your order")
                            .on_hover_text("The order set in Reorder images (Plan and export)")
                            .on_disabled_hover_text("Set an order in Reorder images (Plan and export) first");
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Frame rate");
                    for f in FRAME_RATES {
                        ui.selectable_value(&mut g.fps, f, format!("{f}"));
                    }
                });
            });
        });
        widgets::section(ui, "timing", "Timing", true, |ui| {
            widgets::inset(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    fx_strip(ui, &t, "Images", "How long each image is on screen, fades included", |ui| {
                        if widgets::lamp_row(ui, "With the chords", g.chords(), true)
                            .on_hover_text("Every image a whole phrase of the score (a chord, or two, four or eight of them), starting on a chord change: the pictures move with the harmony, never across it")
                            .clicked()
                        {
                            (g.exact, g.by_bars, g.by_chords) = (false, false, true);
                        }
                        if widgets::lamp_row(ui, "Bars per image", g.by_bars, true)
                            .on_hover_text("Every image the same whole number of bars (usually 2, 4 or 8, as phrases come in twos), whatever the tempo: the tempo sets how long that is on screen")
                            .clicked()
                        {
                            (g.exact, g.by_bars, g.by_chords) = (false, true, false);
                        }
                        if widgets::lamp_row(ui, "On bar lines", !g.exact && !g.even_bars(), true)
                            .on_hover_text("The nearest whole bars to the time asked, so each change lands on a bar line (an odd number of bars can cut across the phrases)")
                            .clicked()
                        {
                            (g.exact, g.by_bars, g.by_chords) = (false, false, false);
                        }
                        if widgets::lamp_row(ui, "Exact seconds", g.exact && !g.even_bars(), true)
                            .on_hover_text("Every image exactly the same time on screen, whether or not it lands on a bar or a beat")
                            .clicked()
                        {
                            (g.exact, g.by_bars, g.by_chords) = (true, false, false);
                        }
                        strip_rule(ui, &t);
                        if widgets::lamp_row(ui, "Follow accents", g.follow_music && !g.exact && !g.even_bars(), !g.exact && !g.even_bars())
                            .on_hover_text("On bar lines only: move each change to a section, a phrase or a part coming in, so the times vary around the one asked")
                            .clicked()
                        {
                            g.follow_music = !g.follow_music;
                        }
                    });
                    fx_strip(ui, &t, "Transition", "How one image gives way to the next on the exported timeline", |ui| {
                        for tr in Transition::ALL {
                            if widgets::lamp_row(ui, tr.label(), g.transition == tr, true).on_hover_text(tr.help()).clicked() {
                                g.transition = tr;
                            }
                        }
                    });
                });
            });
            ui.add_space(6.0);
            if g.chords() {
                let cb = grid_now.chord;
                let each = phrase_bars(g, &grid_now);
                widgets::inset(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Bars per image");
                        for n in phrase_choices(cb) {
                            if ui
                                .selectable_label(each == n, format!("{n}"))
                                .on_hover_text(format!("Each image {n} bars, {:.1} s at {} bpm", n as f64 * grid_now.bar(), grid_now.bpm))
                                .clicked()
                            {
                                g.image_bars = n;
                            }
                        }
                    });
                    let chord = if cb == 1 { "every bar".to_string() } else { format!("every {cb} bars") };
                    ui.label(
                        egui::RichText::new(format!("The score changes chord {chord}: each image starts on a chord change"))
                            .font(t.font(10.5))
                            .color(t.text_dim),
                    );
                    if !cb.is_power_of_two() && composed {
                        ui.label(
                            egui::RichText::new(format!("{cb} bars a chord groups the bars in threes, against the beat's twos and fours"))
                                .font(t.font(10.5))
                                .color(t.caution),
                        );
                        if ui
                            .button("Write it in square phrases")
                            .on_hover_text("The score written again with one, two or four bars a chord, so images can change every 2, 4 or 8 bars. ⌘Z undoes it")
                            .clicked()
                        {
                            square = true;
                        }
                    }
                    let intro = g.intro_on(&grid_now);
                    if intro != g.intro_bars {
                        ui.label(
                            egui::RichText::new(format!("The intro is {intro} bars, so the first image starts on a chord change"))
                                .font(t.font(10.5))
                                .color(t.text_dim),
                        );
                    }
                });
                ui.add_space(4.0);
            } else if g.by_bars {
                widgets::inset(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Bars per image");
                        for n in [2, 4, 6, 8, 12, 16] {
                            ui.selectable_value(&mut g.image_bars, n, format!("{n}")).on_hover_text(format!("Each image {n} bars"));
                        }
                        ui.add(egui::DragValue::new(&mut g.image_bars).range(1..=MAX_IMAGE_BARS).speed(0.1).suffix(" bars"))
                            .on_hover_text("Any number of bars: an even number keeps each change on a phrase");
                    });
                    if g.image_bars % 2 == 1 {
                        ui.label(
                            egui::RichText::new("An odd number of bars changes images in the middle of two-bar phrases")
                                .font(t.font(10.5))
                                .color(t.caution),
                        );
                    }
                });
                ui.add_space(4.0);
            }
            let (lo, hi) = if g.exact || g.even_bars() { (EXACT_MIN, 30.0) } else { (MIN_HOLD, MAX_HOLD) };
            let mut hold = g.hold as f64;
            let spec = SliderSpec {
                id: "hold",
                label: if g.even_bars() { "Aim for" } else { "On screen" },
                help: if g.even_bars() {
                    "The time on screen you'd like each image to have: the calculator offers the tempo that gives it"
                } else if g.exact {
                    "Each image's time, fade included: exactly this, every one"
                } else {
                    "Each image's time, fade included: the nearest whole bars"
                },
                min: lo,
                max: hi,
                default: 8.0,
                step: 0.5,
                decimals: 1,
                suffix: " s",
                ..Default::default()
            };
            if widgets::slider(ui, &spec, &mut hold, true) {
                g.hold = hold as f32;
            }
            let mut fade = g.fade as f64;
            let spec = SliderSpec {
                id: "fade",
                label: if g.transition == Transition::FadeToBlack { "Fade" } else { "Crossfade" },
                help: "How long the fade lasts, centred on each change (at most half the shortest image)",
                min: 0.0,
                max: MAX_FADE,
                default: 2.0,
                step: 0.5,
                decimals: 1,
                suffix: " s",
                ..Default::default()
            };
            if g.transition.fades() || !(g.transition.fades_in() || g.transition.fades_out()) {
                if widgets::slider(ui, &spec, &mut fade, g.transition.fades()) {
                    g.fade = fade as f32;
                }
            } else {
                // each image's own fades, up from black and out to it: in half seconds,
                // each shorter than the time aimed for on screen
                let fade_max = (((g.hold as f64 - 0.5) / 0.5).floor() * 0.5).max(0.5);
                let half = |v: f32| ((v as f64 / 0.5).round() * 0.5).clamp(0.0, fade_max) as f32;
                (g.fade_in, g.fade_out, g.first_fade_in) = (half(g.fade_in), half(g.fade_out), half(g.first_fade_in));
                let mut fade_in = g.fade_in as f64;
                let spec = SliderSpec {
                    id: "fade_in",
                    label: "Fade in",
                    help: "How long each image takes to fade up from black, from the moment it starts, in half seconds and shorter than the time on screen (the fades fit within the shortest image)",
                    min: 0.0,
                    max: fade_max,
                    default: 1.0_f64.min(fade_max),
                    step: 0.5,
                    decimals: 1,
                    suffix: " s",
                    ..Default::default()
                };
                // the first image's own fade up from black: fading out only, the others cut
                // in; fading in and out, 0 keeps it as the others
                let first_spec = SliderSpec {
                    id: "first_fade_in",
                    label: "First image fade in",
                    help: if g.transition == Transition::FadeOut {
                        "How long the first image takes to fade up from black as it starts (0: it cuts in like the rest); the others cut in"
                    } else {
                        "How long the first image takes to fade up from black as it starts, in place of the fade in above (0: the same as the others)"
                    },
                    min: 0.0,
                    max: fade_max,
                    default: 0.0,
                    step: 0.5,
                    decimals: 1,
                    suffix: " s",
                    ..Default::default()
                };
                let mut first = g.first_fade_in as f64;
                if g.transition != Transition::FadeOut && widgets::slider(ui, &spec, &mut fade_in, g.transition.fades_in()) {
                    g.fade_in = fade_in as f32;
                }
                if matches!(g.transition, Transition::FadeOut | Transition::FadeInOut) && widgets::slider(ui, &first_spec, &mut first, true)
                {
                    g.first_fade_in = first as f32;
                }
                let mut fade_out = g.fade_out as f64;
                let spec = SliderSpec {
                    id: "fade_out",
                    label: "Fade out",
                    help: "How long each image takes to fade out to black, ending as the next starts, in half seconds and shorter than the time on screen (the fades fit within the shortest image)",
                    min: 0.0,
                    max: fade_max,
                    default: 1.0_f64.min(fade_max),
                    step: 0.5,
                    decimals: 1,
                    suffix: " s",
                    ..Default::default()
                };
                if widgets::slider(ui, &spec, &mut fade_out, g.transition.fades_out()) {
                    g.fade_out = fade_out as f32;
                }
                // fades longer than the images: say what they become
                let (fi, fo) = g.edge_fades();
                if shortest > 0.0 && fi + fo > shortest + 1e-6 {
                    let k = shortest / (fi + fo);
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    ui.add(egui::Label::new(
                        egui::RichText::new(format!(
                            "The fades ({:.1} s) are longer than an image ({:.1} s): each is shortened to fit ({}), so the pictures never rest at full brightness. Try shorter fades, or more bars per image.",
                            fi + fo,
                            shortest,
                            match (fi > 0.0, fo > 0.0) {
                                (true, true) => format!("{:.1} s in, {:.1} s out", fi * k, fo * k),
                                (true, false) => format!("{:.1} s in", fi * k),
                                _ => format!("{:.1} s out", fo * k),
                            }
                        ))
                        .font(t.font(10.5))
                        .color(t.caution),
                    ).wrap());
                    });
                }
                if g.transition.fades_out() {
                    widgets::inset(ui, |ui| {
                        ui.checkbox(&mut g.stretch_final_fade, "Stretch final fade").on_hover_text(
                            "The last image's fade out runs on to the end of the soundtrack, so the picture reaches black as the reverb tail dies away",
                        );
                    });
                }
            }
            let (mut intro, mut outro) = (g.intro_bars as f64, g.outro_bars as f64);
            let spec = SliderSpec {
                id: "intro",
                label: "Intro",
                help: "Bars of music before the first image (a title)",
                min: 0.0,
                max: 32.0,
                default: 2.0,
                step: 1.0,
                decimals: 0,
                suffix: " bars",
                ..Default::default()
            };
            if widgets::slider(ui, &spec, &mut intro, true) {
                g.intro_bars = intro as u32;
            }
            let spec = SliderSpec {
                id: "outro",
                label: "Outro",
                help: "Bars of music after the last image (credits); 0 and the last image runs to the end of the music",
                min: 0.0,
                max: 32.0,
                default: 2.0,
                step: 1.0,
                decimals: 0,
                suffix: " bars",
                ..Default::default()
            };
            if widgets::slider(ui, &spec, &mut outro, true) {
                g.outro_bars = outro as u32;
            }
        });
        // the photos to plan for: those in the folder, or a number given
        let n_photos = if photos.is_empty() { self.doc.gallery.images } else { photos.len() as u32 };
        let plan = self.doc.plan_for(n_photos as usize);
        let fade = self.doc.gallery.dissolve();
        let mut set_bars = None;
        let mut set_bpm: Option<f64> = None;
        let mut fit_to: Option<Vec<dd_seq::project::Block>> = None;
        widgets::section(ui, "plan", "Plan and export", true, |ui| {
            let p = &self.doc.project;
            let g = &mut self.doc.gallery;
            let grid = Grid::of(p);
            let c = Calc::new(g, grid, p.music_secs(), n_photos);
            // bars an image, when the images are counted in bars
            let bars_each = if g.chords() { phrase_bars(g, &grid) } else { g.image_bars };
            let score_bars = (p.music_secs() / grid.bar()).round() as u32;
            widgets::subtitle(ui, "Calculator", "Sums to plan with before changing anything");
            widgets::inset(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Photos");
                    if photos.is_empty() {
                        ui.add(egui::DragValue::new(&mut g.images).range(1..=999))
                            .on_hover_text("How many photos to plan for (or choose a folder)");
                    } else {
                        ui.label(egui::RichText::new(format!("{} in the folder", photos.len())).color(t.text_label));
                    }
                });
            });
            let each = if g.even_bars() {
                format!("{bars_each} bars, {:.1} s at {} bpm", c.each, p.bpm)
            } else if g.exact {
                format!("{:.1} s exactly", c.each)
            } else {
                let bars = c.each / grid.bar();
                format!("{:.1} s ({} bar{})", c.each, fmt_bars(bars), if (bars - 1.0).abs() < 1e-6 { "" } else { "s" })
            };
            let lines = [
                format!("Each image: {each}{}", if g.follow_music && !g.exact && !g.even_bars() { ", varying with the music" } else { "" }),
                format!(
                    "This score: {score_bars} bars ({}) holds {} images, with {:.1} s over for the outro.",
                    timecode(p.music_secs()),
                    c.holds,
                    c.left_over
                ),
                format!(
                    "{n_photos} photos need {} + {n_photos} × {:.1} s + {} = {}: {} bars at {} bpm.",
                    timecode(c.intro),
                    c.each,
                    timecode(c.outro),
                    timecode(c.needed),
                    c.needed_bars,
                    p.bpm
                ),
            ];
            for l in lines {
                widgets::note(ui, l, "");
            }
            let (msg, colour) = match c.needed_bars.cmp(&score_bars) {
                std::cmp::Ordering::Less => (
                    format!(
                        "Trim the score by {} bars ({score_bars} → {}) to fit them exactly.",
                        score_bars - c.needed_bars,
                        c.needed_bars
                    ),
                    t.caution,
                ),
                std::cmp::Ordering::Greater => (
                    format!(
                        "Lengthen the score by {} bars ({score_bars} → {}) to fit them all{}.",
                        c.needed_bars - score_bars,
                        c.needed_bars,
                        if n_photos > plan.images {
                            format!(": as it stands the last {} won't be used", n_photos - plan.images)
                        } else {
                            String::new()
                        }
                    ),
                    t.caution,
                ),
                std::cmp::Ordering::Equal => ("The score fits them exactly.".to_string(), t.accent),
            };
            widgets::note(ui, egui::RichText::new(msg).color(colour).text(), "");
            // the tempo: with images in whole bars it sets their time on screen (the
            // sections set how many the score holds); in seconds it can fit the photos
            // into the sections as they are
            if g.even_bars() {
                widgets::subtitle(
                    ui,
                    "Tempo",
                    "In whole bars the tempo sets how long each image is on screen, and the sections how many images the score holds",
                );
                let aim = g.hold as f64;
                // with the chords, only a tempo at which the chords still fit the images
                let by_chords = g.chords();
                let keeps = |n: u32, b: f64| !by_chords || phrase_choices(Grid::at(p, b).chord).contains(&n);
                if (c.each - aim).abs() < 0.05 {
                    widgets::note(ui, format!("At {} bpm each image is the {aim:.1} s aimed for.", p.bpm), "");
                } else {
                    match tempo_for(p.meter, bars_each, aim).filter(|b| keeps(bars_each, *b)) {
                        Some(b) => {
                            widgets::note(
                                ui,
                                format!(
                                    "For {aim:.1} s on screen, set the tempo to {b} bpm: still {bars_each} bars an image, and the score still needs {} bars.",
                                    c.needed_bars
                                ),
                                "",
                            );
                            widgets::inset(ui, |ui| {
                                if ui
                                    .button(format!("Set the tempo to {b} bpm"))
                                    .on_hover_text("An untouched piece is written again at the new tempo; an edited one keeps its notes")
                                    .clicked()
                                {
                                    set_bpm = Some(b);
                                }
                            });
                        }
                        None => widgets::note(
                            ui,
                            egui::RichText::new(format!(
                                "No tempo from 30 to 220 bpm makes {bars_each} bars last {aim:.1} s{}: try more or fewer bars per image.",
                                if g.chords() { " with the chords" } else { "" }
                            ))
                            .color(t.caution)
                            .text(),
                            "",
                        ),
                    }
                }
                widgets::inset(ui, |ui| {
                    egui::Grid::new("bar-choices").num_columns(4).spacing([14.0, 3.0]).striped(true).show(ui, |ui| {
                        let head = |ui: &mut egui::Ui, s: String| {
                            ui.label(egui::RichText::new(s).font(t.font(11.0)).color(t.text_label));
                        };
                        head(ui, "Bars each".into());
                        head(ui, format!("At {} bpm", p.bpm));
                        head(ui, format!("For {aim:.1} s"));
                        head(ui, format!("{n_photos} photos need"));
                        ui.end_row();
                        let rows = if g.chords() { phrase_choices(grid.chord) } else { vec![2u32, 4, 6, 8, 12, 16] };
                        let intro = g.intro_on(&grid);
                        for n in rows {
                            if ui.selectable_label(bars_each == n, format!("{n}")).on_hover_text(format!("Each image {n} bars")).clicked() {
                                g.image_bars = n;
                            }
                            ui.label(format!("{:.1} s", n as f64 * grid.bar()));
                            match tempo_for(p.meter, n, aim).filter(|b| keeps(n, *b)) {
                                Some(b) => {
                                    if ui.small_button(format!("{b} bpm")).on_hover_text(format!("{n} bars an image, at {b} bpm")).clicked()
                                    {
                                        g.image_bars = n;
                                        set_bpm = Some(b);
                                    }
                                }
                                None => {
                                    ui.label(egui::RichText::new("out of range").color(t.text_dim));
                                }
                            }
                            ui.label(format!("{} bars", intro + n_photos * n + g.outro_bars));
                            ui.end_row();
                        }
                    });
                });
            } else if c.needed_bars != score_bars
                && let Some(b) = tempo_to_fit(g, p.meter, p.bpm, score_bars, n_photos).filter(|b| (b - p.bpm).abs() > 0.05)
            {
                let at = Grid::new(b, p.meter);
                let each = Calc::new(g, at, score_bars as f64 * at.bar(), n_photos).each;
                widgets::subtitle(ui, "Tempo", "Change the tempo instead of the sections");
                widgets::note(
                    ui,
                    format!(
                        "Or keep the sections and set the tempo to {b} bpm: the score's {score_bars} bars then hold all {n_photos} photos, {each:.1} s each, in {}.",
                        timecode(score_bars as f64 * at.bar())
                    ),
                    "",
                );
                widgets::inset(ui, |ui| {
                    if ui
                        .button(format!("Set the tempo to {b} bpm"))
                        .on_hover_text("An untouched piece is written again at the new tempo; an edited one keeps its notes")
                        .clicked()
                    {
                        set_bpm = Some(b);
                    }
                });
            }
            if c.needed_bars != score_bars {
                let blocks = p.arrangement();
                if blocks.is_empty() {
                    widgets::inset(ui, |ui| {
                        if ui.button(format!("Set the score to {} bars", c.needed_bars)).clicked() {
                            set_bars = Some(c.needed_bars);
                        }
                    });
                } else {
                    let from: Vec<u32> = blocks.iter().map(|b| b.bars).collect();
                    let fit = self.fit.get_or_insert_with(|| FitPlan { from: Vec::new(), target: 0, bars: Vec::new() });
                    if fit.from != from || fit.target != c.needed_bars {
                        *fit = FitPlan { bars: dd_seq::project::share_bars(&from, c.needed_bars), from, target: c.needed_bars };
                    }
                    widgets::subtitle(
                        ui,
                        "Sections",
                        "Each section's share of the change, in proportion to its length. Change any of them here, or set them yourself in the piano roll by dragging a section's end",
                    );
                    let labels = dd_seq::project::block_labels(&blocks);
                    let bar = grid.bar();
                    widgets::inset(ui, |ui| {
                        egui::Grid::new("fit-sections").num_columns(4).spacing([14.0, 3.0]).striped(true).show(ui, |ui| {
                            let head = |ui: &mut egui::Ui, s: &str| {
                                ui.label(egui::RichText::new(s).font(t.font(11.0)).color(t.text_label));
                            };
                            head(ui, "Section");
                            head(ui, "Now");
                            head(ui, "Proposed");
                            head(ui, "Change");
                            ui.end_row();
                            for (i, label) in labels.iter().enumerate() {
                                ui.label(label);
                                ui.label(format!("{} ({})", fit.from[i], timecode(fit.from[i] as f64 * bar)));
                                ui.add(egui::DragValue::new(&mut fit.bars[i]).range(1..=400).suffix(" bars"))
                                    .on_hover_text("Drag or type to try another length");
                                let d = fit.bars[i] as i64 - fit.from[i] as i64;
                                let (s, col) = match d.cmp(&0) {
                                    std::cmp::Ordering::Greater => (format!("+{d}"), t.accent),
                                    std::cmp::Ordering::Less => (format!("{d}"), t.caution),
                                    std::cmp::Ordering::Equal => ("–".to_string(), t.text_dim),
                                };
                                ui.label(egui::RichText::new(s).color(col));
                                ui.end_row();
                            }
                            let (now, then) = (fit.from.iter().sum::<u32>(), fit.bars.iter().sum::<u32>());
                            ui.label(egui::RichText::new("Total").strong());
                            ui.label(format!("{now} ({})", timecode(now as f64 * bar)));
                            ui.label(format!("{then} ({})", timecode(then as f64 * bar)));
                            let d = then as i64 - now as i64;
                            ui.label(if d > 0 { format!("+{d}") } else { format!("{d}") });
                            ui.end_row();
                        });
                    });
                    let then: u32 = fit.bars.iter().sum();
                    if then != c.needed_bars {
                        let msg = if then < c.needed_bars {
                            format!("These add up to {then} bars: {} short of the {} the photos need.", c.needed_bars - then, c.needed_bars)
                        } else {
                            format!(
                                "These add up to {then} bars: {} more than the {} the photos need (the outro grows).",
                                then - c.needed_bars,
                                c.needed_bars
                            )
                        };
                        widgets::note(ui, egui::RichText::new(msg).color(t.caution).text(), "");
                    }
                    let how = if p.untouched() {
                        "The piece is written again with these sections"
                    } else {
                        "Each section whose length changes is written again at its new length; the others keep their notes. ⌘Z undoes it"
                    };
                    widgets::inset(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button(format!("Set the sections to these ({then} bars)")).on_hover_text(how).clicked() {
                                fit_to = Some(
                                    blocks
                                        .iter()
                                        .zip(&fit.bars)
                                        .map(|(b, n)| dd_seq::project::Block { bars: *n, ..b.clone() })
                                        .collect::<Vec<_>>(),
                                );
                            }
                            if ui.button("Share again").on_hover_text("Back to the proportional shares").clicked() {
                                fit.bars = dd_seq::project::share_bars(&fit.from, fit.target);
                            }
                        });
                    });
                }
            }
            widgets::divider(ui);
            widgets::subtitle(ui, "The plan", "Where the images fall in the score as it stands");
            // (the photos, each image's time and what the score holds are the calculator's)
            let (lo, hi) = plan.holds();
            let varying = if plan.images > 0 && (hi - lo).abs() >= 0.05 { format!(", {lo:.1}–{hi:.1} s each") } else { String::new() };
            // (the count only where the score can't hold every photo; the calculator says why)
            let count = if plan.images == n_photos { String::new() } else { format!("{} images{varying}  ·  ", plan.images) };
            let count = if count.is_empty() && !varying.is_empty() { format!("{}  ·  ", varying.trim_start_matches(", ")) } else { count };
            let lines = [
                format!(
                    "{count}{}  ·  intro {}  ·  images to {}  ·  outro {}",
                    g.transition.label(),
                    timecode(plan.intro),
                    timecode(plan.end),
                    timecode(plan.outro)
                ),
                format!("Soundtrack {} ({} bars) with its tail", timecode(plan.audio()), plan.bars()),
            ];
            for l in lines {
                widgets::note(ui, l, "");
            }
            widgets::divider(ui);
            widgets::subtitle(ui, "Reorder images", "The order the photos appear in, in both exports");
            let mut reorder = false;
            widgets::inset(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!photos.is_empty(), egui::Button::new("Reorder images…"))
                        .on_hover_text("Drag the photos' thumbnails into the order you want (your strongest first, say), see when each appears, and leave some out")
                        .on_disabled_hover_text("Choose a photo folder first")
                        .clicked()
                    {
                        reorder = true;
                    }
                    let g = &self.doc.gallery;
                    let now = match g.order {
                        PhotoOrder::Custom => "In your order".to_string(),
                        PhotoOrder::Name => "In the folder's order, by name".to_string(),
                        PhotoOrder::Date => "In the folder's order, by date".to_string(),
                    };
                    ui.label(egui::RichText::new(now).color(t.text_dim));
                });
                if let Some(first) = photos.first().and_then(|p| p.file_name()) {
                    ui.label(egui::RichText::new(format!("Opens with {}", first.to_string_lossy())).font(t.font(10.5)).color(t.text_dim));
                }
            });
            if reorder {
                self.open_reorder(ui.ctx());
            }
            widgets::divider(ui);
            widgets::subtitle(
                ui,
                "Export",
                "The soundtrack, a timeline of your photos cut to the music (FCPXML), markers and the piece as a .kibble, in one folder, for your video editor",
            );
            widgets::inset(ui, |ui| {
                ui.checkbox(&mut self.settings.stems_with_gallery, "Stems too")
                    .on_hover_text("A WAV of each track as well, to mix in the editor (Final Cut's audio lanes, Resolve's Fairlight page)");
                ui.horizontal_wrapped(|ui| {
                    for editor in Editor::ALL {
                        if ui.button(format!("{}…", editor.label())).on_hover_text(editor.help()).clicked() {
                            self.export_editor(editor);
                        }
                    }
                    if ui.button("Copy cue list").clicked() {
                        ui.ctx().copy_text(plan.cue_csv(fade));
                        self.status = "Cue list copied".into();
                    }
                });
            });
            // the video sizes together, smallest first: each a badge that says what it is
            widgets::divider(ui);
            widgets::subtitle(
                ui,
                "Export video",
                "Your photos over the full-quality soundtrack with the transition and frame rate above, as an H.264 video (needs ffmpeg)",
            );
            widgets::inset(ui, |ui| {
                use dd_gallery::slideshow::Format;
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Format").font(t.font(11.0)).color(t.text_dim));
                    let g = &mut self.doc.gallery;
                    for (f, help) in [
                        (Format::Original, "The photos whole, landscape (16:9)"),
                        (
                            Format::Short,
                            "A YouTube short: upright (9:16), each photo cut to the crop set in Reorder images (Short), or its middle",
                        ),
                    ] {
                        if widgets::lamp_row(ui, f.label(), g.format == f, true).on_hover_text(help).clicked() {
                            g.format = f;
                        }
                    }
                });
                if self.doc.gallery.format == Format::Short {
                    let set = photos.iter().filter(|p| self.doc.gallery.crop_of(p).is_some()).count();
                    ui.label(
                        egui::RichText::new(format!(
                            "{set} of {} photos cropped by hand in Reorder images; the rest show their middle",
                            photos.len()
                        ))
                        .font(t.font(10.5))
                        .color(t.text_dim),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    use dd_gallery::slideshow::VideoSize;
                    for size in [VideoSize::Preview, VideoSize::Hd, VideoSize::Uhd] {
                        let format = self.doc.gallery.format;
                        let (w, h) = size.dims_for(format);
                        let help = match size {
                            VideoSize::Preview => format!(
                                "Standard definition, {w}×{h}: a quick look at the timing and fades, rendered and encoded fast. The soundtrack is the full-quality mix, as in the others"
                            ),
                            VideoSize::Hd => format!("Full HD, {w}×{h}: the finished video"),
                            VideoSize::Uhd => format!("4K Ultra HD, {w}×{h}: the finished video at four times HD's pixels, the slowest to render"),
                        };
                        if video_tile(ui, &t, size, format, !photos.is_empty())
                            .on_hover_text(help)
                            .on_disabled_hover_text("Choose a photo folder first")
                            .clicked()
                        {
                            self.export_video(size);
                        }
                    }
                });
            });
        });
        if square {
            self.square_phrases();
        }
        if let Some(b) = set_bpm {
            self.doc.project.bpm = b;
            self.fit = None;
            self.status = format!("The tempo is now {b} bpm, for the photos");
        }
        if let Some(bars) = set_bars {
            self.doc.project.stretch_to(bars);
            self.status = format!("The score is now {bars} bars, to fit {n_photos} photos");
        }
        if let Some(blocks) = fit_to {
            let bars: u32 = blocks.iter().map(|b| b.bars).sum();
            let origin = (0..blocks.len()).map(Some).collect();
            self.apply_arrangement(blocks, origin);
            self.fit = None;
            self.status = format!("The sections now make {bars} bars, for {n_photos} photos");
        }
        if choose {
            self.choose_photos();
        }
    }

    /// Ask for the folder of the gallery's photos.
    pub(crate) fn choose_photos(&mut self) {
        self.ask(crate::dialogs::Want::PhotoFolder, crate::dialogs::Kind::Folder, rfd::AsyncFileDialog::new());
    }

    // ------------------------------------------------------------ transport

    pub(crate) fn transport(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            // panic first, at hand: a red button with a pling
            let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
            let fill = if resp.is_pointer_button_down_on() {
                crate::mixer_ui::VU_RED.gamma_multiply(0.7)
            } else if resp.hovered() {
                crate::mixer_ui::VU_RED
            } else {
                crate::mixer_ui::VU_RED.gamma_multiply(0.85)
            };
            ui.painter().rect_filled(r, 5.0, fill);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "!", t.semibold(17.0), egui::Color32::WHITE);
            if resp.on_hover_text("Panic: stop, and silence every note and the effects' tails at once, for a clean start").clicked() {
                self.panic_stop();
            }
            ui.add_space(4.0);
            let playing = self.playing();
            let recording = self.recording();
            if widgets::icon_button(ui, Icon::SkipBack, false, "To the start of this section, or the one before ([)").clicked() {
                self.skip_section(false);
            }
            if widgets::icon_button(ui, Icon::SkipForward, false, "To the start of the next section (])").clicked() {
                self.skip_section(true);
            }
            if widgets::icon_button(ui, Icon::Stop, false, "Stop (Enter); again goes to the start").clicked() {
                self.stop();
            }
            if widgets::icon_button(ui, if playing { Icon::Pause } else { Icon::Play }, playing, "Play or pause (Space)").clicked() {
                self.toggle_play();
            }
            let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
            let red = t.alert;
            if recording || resp.hovered() {
                ui.painter().rect_filled(r, 4.0, if recording { red.gamma_multiply(0.35) } else { t.hover });
            }
            ui.painter().circle_filled(r.center(), 6.0, if recording { red } else { red.gamma_multiply(0.7) });
            if resp.on_hover_text("Record onto the selected track (⇧R)").clicked() {
                self.toggle_record();
            }
            let mut looping = self.doc.project.loop_bars.is_some();
            if widgets::icon_button(ui, Icon::Loop, looping, "Loop: ⇧-drag on the ruler to set the bars").clicked() {
                looping = !looping;
                self.doc.project.loop_bars = if looping {
                    let bar = (self.doc.project.secs_tick(self.position().max(0.0)) / self.doc.project.bar_ticks())
                        .min(self.doc.project.bars().saturating_sub(1));
                    Some((bar, (bar + 4).min(self.doc.project.bars())))
                } else {
                    None
                };
            }
            ui.separator();
            let p = &self.doc.project;
            let pos = self.position();
            let txt = if pos < 0.0 {
                format!("count-in {:.1}", -pos / p.tick_secs(p.beat_ticks()))
            } else {
                format!("{}   {}", p.position(p.secs_tick(pos)), timecode(pos))
            };
            ui.label(egui::RichText::new(txt).font(t.mono(15.0)).color(if recording { red } else { t.accent }));
            ui.separator();
            ui.add(egui::DragValue::new(&mut self.doc.project.bpm).range(30.0..=220.0).speed(0.2).suffix(" bpm").max_decimals(1))
                .on_hover_text("Tempo: drag or type");
            let mut metro = self.settings.metronome;
            if ui.selectable_label(metro, "Click").on_hover_text("Metronome while playing").clicked() {
                metro = !metro;
            }
            if metro != self.settings.metronome {
                self.settings.metronome = metro;
                self.send(Cmd::Metronome(metro));
            }
            ui.toggle_value(&mut self.settings.count_in, "Count-in").on_hover_text("A bar of clicks before recording starts");
            ui.separator();
            ui.label("Grid");
            egui::ComboBox::from_id_salt("snap").width(64.0).selected_text(self.settings.snap.label()).show_ui(ui, |ui| {
                for s in Snap::ALL {
                    ui.selectable_value(&mut self.settings.snap, s, s.label());
                }
            });
            ui.checkbox(&mut self.settings.quantize_takes, "Quantise takes").on_hover_text("Move recorded notes onto the grid");
            ui.checkbox(&mut self.settings.replace_takes, "Replace")
                .on_hover_text("A take replaces the notes it plays over, rather than adding to them");
            ui.separator();
            let port = self.midi.port.clone();
            egui::ComboBox::from_id_salt("midi-in")
                .width(150.0)
                .truncate()
                .selected_text(port.clone().unwrap_or_else(|| "No MIDI input".into()))
                .show_ui(ui, |ui| {
                    if ui.selectable_label(port.is_none(), "No MIDI input").clicked() {
                        self.midi.connect(None, self.live.clone());
                        self.settings.midi_port = None;
                    }
                    for name in self.midi_ports.clone() {
                        if ui.selectable_label(port.as_deref() == Some(&name), &name).clicked() {
                            self.midi.connect(Some(&name), self.live.clone());
                            self.settings.midi_port = Some(name);
                        }
                    }
                    if ui.button("Look again").clicked() {
                        self.midi_ports = MidiIn::ports();
                    }
                })
                .response
                .on_hover_text(self.midi.error.clone().unwrap_or_else(|| "The MIDI keyboard that plays the selected track".into()));
            ui.toggle_value(&mut self.settings.qwerty, format!("⌨ C{}", self.octave - 1))
                .on_hover_text("Play with the computer keyboard (A W S E D F…); Z X change octave");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                ui.toggle_value(&mut self.settings.show_mixer, "Mixer");
                ui.toggle_value(&mut self.settings.show_keys, "Keys");
                let mut vol = self.settings.volume;
                ui.spacing_mut().slider_width = 90.0;
                if ui
                    .add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false).trailing_fill(true))
                    .on_hover_text("Listening volume (not exported)")
                    .changed()
                {
                    self.settings.volume = vol;
                    self.send(Cmd::Volume(vol));
                }
                ui.label(egui::RichText::new("Volume").color(t.text_dim));
            });
        });
    }

    // ------------------------------------------------------------ performance

    pub(crate) fn performance(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let ctl_w = 300.0;
        let keys = Rect::from_min_max(pos2(full.left() + 8.0, full.top() + 4.0), pos2(full.right() - ctl_w - 12.0, full.bottom() - 4.0));
        let ctl = Rect::from_min_max(pos2(keys.right() + 10.0, full.top() + 4.0), pos2(full.right() - 8.0, full.bottom() - 4.0));
        // the keyboard: three octaves from the computer keyboard's octave
        let held = self.live.held();
        let lo = ((self.octave - 1).max(0) * 12) as u8;
        let whites: Vec<u8> = (lo..lo.saturating_add(36).min(127)).filter(|k| !matches!(k % 12, 1 | 3 | 6 | 8 | 10)).collect();
        let ww = keys.width() / whites.len() as f32;
        let mut rects: Vec<(u8, Rect, bool)> = Vec::new();
        for (i, k) in whites.iter().enumerate() {
            rects.push((*k, Rect::from_min_size(pos2(keys.left() + i as f32 * ww, keys.top()), vec2(ww - 1.0, keys.height())), false));
            if !matches!(k % 12, 4 | 11) && *k < 127 {
                let x = keys.left() + (i as f32 + 1.0) * ww - ww * 0.3;
                rects.push((k + 1, Rect::from_min_size(pos2(x, keys.top()), vec2(ww * 0.6, keys.height() * 0.6)), true));
            }
        }
        let resp = ui.interact(keys, ui.scope_id().with("keys"), Sense::click_and_drag());
        let pointer = if resp.is_pointer_button_down_on() { resp.interact_pointer_pos() } else { None };
        let under = pointer.and_then(|pp| {
            rects
                .iter()
                .filter(|(_, r, _)| r.contains(pp))
                .max_by_key(|(_, _, b)| *b)
                .map(|(k, r, _)| (*k, ((pp.y - r.top()) / r.height()).clamp(0.2, 1.0)))
        });
        let id = ui.scope_id().with("keys-down");
        let was: Option<u8> = ui.data(|d| d.get_temp(id)).flatten();
        let now = under.map(|(k, _)| k);
        if was != now {
            if let Some(k) = was {
                self.play_live(Msg::Off(k));
            }
            if let Some((k, depth)) = under {
                // further down the key plays harder
                self.play_live(Msg::On(k, (40.0 + depth * 87.0) as u8));
            }
            ui.data_mut(|d| d.insert_temp(id, now));
        }
        let painter = ui.painter();
        let (accent, magenta) = (t.accent, t.secondary);
        for black in [false, true] {
            for (k, r, b) in &rects {
                if *b != black {
                    continue;
                }
                let down = held[*k as usize] > 0;
                let fill = match (down, black) {
                    (true, false) => accent,
                    (true, true) => magenta,
                    (false, false) => t.key_white,
                    (false, true) => t.key_black,
                };
                painter.rect_filled(*r, 2.0, fill);
                if k % 12 == 0 {
                    painter.text(
                        pos2(r.center().x, r.bottom() - 8.0),
                        Align2::CENTER_CENTER,
                        crate::roll::key_name(*k),
                        t.mono(9.0),
                        t.key_line,
                    );
                }
            }
        }
        resp.on_hover_text("Click to play; lower on the key plays harder");

        // ribbon, wheel, touch, sustain
        let row_h = (ctl.height() - 6.0) / 3.0;
        let ribbon = Rect::from_min_size(ctl.min, vec2(ctl.width(), row_h));
        let bend_resp = ui.interact(ribbon, ui.scope_id().with("ribbon"), Sense::click_and_drag());
        let bend = match bend_resp.interact_pointer_pos().filter(|_| bend_resp.is_pointer_button_down_on()) {
            Some(pp) => ((pp.x - ribbon.center().x) / (ribbon.width() / 2.0)).clamp(-1.0, 1.0),
            None => 0.0,
        };
        if bend != self.perf.bend {
            self.perf.bend = bend;
            self.play_live(Msg::Bend((bend * 8191.0) as i16));
        }
        let p = ui.painter();
        p.rect_filled(ribbon, 3.0, t.field);
        p.rect_stroke(ribbon, 3.0, Stroke::new(1.0, t.button_border), StrokeKind::Inside);
        p.vline(ribbon.center().x, ribbon.y_range().shrink(3.0), Stroke::new(1.0, t.track));
        let bx = ribbon.center().x + bend * ribbon.width() / 2.0;
        p.rect_filled(Rect::from_center_size(pos2(bx, ribbon.center().y), vec2(4.0, row_h - 6.0)), 1.0, magenta);
        p.text(pos2(ribbon.left() + 6.0, ribbon.center().y), Align2::LEFT_CENTER, "Ribbon", t.font(10.0), t.text_dim);
        bend_resp.on_hover_text(
            "Slide to bend the pitch, like a CS-80 ribbon; springs back when let go. Range under Sound › Glide, sag and ribbon.",
        );

        let row2 = Rect::from_min_size(pos2(ctl.left(), ribbon.bottom() + 3.0), vec2(ctl.width(), row_h));
        let half = (row2.width() - 6.0) / 2.0;
        let wheel_r = Rect::from_min_size(row2.min, vec2(half, row_h));
        let touch_r = Rect::from_min_size(pos2(row2.left() + half + 6.0, row2.top()), vec2(half, row_h));
        let wresp = ui.interact(wheel_r, ui.scope_id().with("wheel"), Sense::click_and_drag());
        if let Some(pp) = wresp.interact_pointer_pos().filter(|_| wresp.is_pointer_button_down_on()) {
            let w = ((pp.x - wheel_r.left()) / wheel_r.width()).clamp(0.0, 1.0);
            if (w - self.perf.wheel).abs() > 0.004 {
                self.perf.wheel = w;
                self.play_live(Msg::Cc(1, (w * 127.0) as u8));
            }
        }
        if wresp.double_clicked() {
            self.perf.wheel = 0.0;
            self.play_live(Msg::Cc(1, 0));
        }
        let tresp = ui.interact(touch_r, ui.scope_id().with("touch"), Sense::click_and_drag());
        let touch = match tresp.interact_pointer_pos().filter(|_| tresp.is_pointer_button_down_on()) {
            Some(pp) => ((pp.x - touch_r.left()) / touch_r.width()).clamp(0.0, 1.0),
            None => 0.0,
        };
        if (touch - self.perf.touch).abs() > 0.004 || (touch == 0.0 && self.perf.touch != 0.0) {
            self.perf.touch = touch;
            self.play_live(Msg::Pressure((touch * 127.0) as u8));
        }
        let p = ui.painter();
        for (r, v, label, col) in [(wheel_r, self.perf.wheel, "Mod wheel", accent), (touch_r, self.perf.touch, "Touch", magenta)] {
            p.rect_filled(r, 3.0, t.field);
            p.rect_filled(Rect::from_min_size(r.min, vec2(r.width() * v, r.height())), 3.0, col.gamma_multiply(0.45));
            p.rect_stroke(r, 3.0, Stroke::new(1.0, t.button_border), StrokeKind::Inside);
            p.text(pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, label, t.font(10.0), t.text_label);
        }
        wresp.on_hover_text("Modulation wheel: vibrato. Stays where you leave it; double-click for none.");
        tresp.on_hover_text("Touch: aftertouch, as if pressing harder on the held keys. Springs back.");
        let row3 = Rect::from_min_size(pos2(ctl.left(), row2.bottom() + 3.0), vec2(ctl.width(), row_h));
        let sresp = ui.interact(row3, ui.scope_id().with("sustain"), Sense::click());
        if sresp.clicked() {
            self.perf.sustain = !self.perf.sustain;
            self.play_live(Msg::Cc(64, if self.perf.sustain { 127 } else { 0 }));
        }
        let p = ui.painter();
        p.rect_filled(row3, 3.0, if self.perf.sustain { accent.gamma_multiply(0.45) } else { t.field });
        p.rect_stroke(row3, 3.0, Stroke::new(1.0, t.button_border), StrokeKind::Inside);
        p.text(
            row3.center(),
            Align2::CENTER_CENTER,
            if self.perf.sustain { "Sustain pedal: down" } else { "Sustain pedal: up" },
            t.font(10.0),
            t.text_label,
        );
        sresp.on_hover_text("Click to hold or release the sustain pedal");
    }
}

/// A section being dragged in the Score tab: one of the arrangement's, or a new one.
/// A track being dragged to another place (by its grip in the track list, its name in
/// the mixer or the overview), from this place among the tracks.
#[derive(Clone, Copy)]
pub(crate) struct TrackDrag(pub(crate) usize);

impl App {
    /// Move a track to another place among all the tracks (beds included): the track
    /// list, the overview and the mixer all show them in this order. The selection stays
    /// on the track it was on.
    pub(crate) fn move_track(&mut self, from: usize, to: usize) {
        let tracks = &mut self.doc.project.tracks;
        if from >= tracks.len() || to >= tracks.len() || from == to {
            return;
        }
        let tr = tracks.remove(from);
        let name = tr.name.clone();
        tracks.insert(to, tr);
        let sel = self.sel;
        self.sel = if sel == from {
            to
        } else if from < sel && to >= sel {
            sel - 1
        } else if from > sel && to <= sel {
            sel + 1
        } else {
            sel
        };
        self.renaming = None;
        self.status = format!("Moved the {name}");
    }

    /// While a track is dragged over a row of tracks (`rows`, showing tracks `row_ids`,
    /// down the list when `vertical`, else across it): a line where it will land, and on
    /// release the move.
    pub(crate) fn drop_track(&mut self, ui: &egui::Ui, from: usize, rows: &[Rect], row_ids: &[usize], vertical: bool, t: &Tokens) {
        let Some(at) = ui.ctx().pointer_interact_pos() else {
            return;
        };
        let list = rows.iter().fold(Rect::NOTHING, |a, r| a.union(*r)).expand(12.0);
        if !list.contains(at) {
            return;
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let slot = rows.iter().filter(|r| if vertical { r.center().y < at.y } else { r.center().x < at.x }).count();
        let edge = match (rows.get(slot), rows.last()) {
            (Some(r), _) => {
                if vertical {
                    r.top() - 2.0
                } else {
                    r.left() - 2.0
                }
            }
            (None, Some(r)) => {
                if vertical {
                    r.bottom() + 1.0
                } else {
                    r.right() + 1.0
                }
            }
            (None, None) => return,
        };
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("track-drop")));
        let stroke = Stroke::new(2.0, t.accent);
        if vertical {
            painter.hline(list.x_range().shrink(12.0), edge, stroke);
        } else {
            painter.vline(edge, list.y_range().shrink(12.0), stroke);
        }
        if ui.input(|i| i.pointer.any_released()) {
            egui::DragAndDrop::clear_payload(ui.ctx());
            // the slot as a place among all the tracks (beds included)
            let at = row_ids.get(slot).copied().unwrap_or_else(|| row_ids.last().map_or(0, |l| l + 1));
            let to = if at > from { at - 1 } else { at };
            self.move_track(from, to.min(self.doc.project.tracks.len().saturating_sub(1)));
        }
    }
}

#[derive(Clone, Copy)]
enum SectionDrag {
    Move(usize),
    New(Part),
}

/// A new section of a part: as long as the last of its kind, or 8 bars.
fn new_block(blocks: &[Block], part: Part) -> Block {
    let bars = blocks.iter().rev().find(|b| b.part == Some(part)).map_or(8, |b| b.bars);
    Block::new(part, bars)
}

#[cfg(test)]
mod tests {
    use super::style_columns;

    /// The groups stay in order and the columns come out about level.
    #[test]
    fn style_groups_fill_columns_evenly() {
        let sizes = [7, 4, 4, 1, 2, 2];
        assert_eq!(style_columns(&sizes, 3), vec![vec![0], vec![1, 2], vec![3, 4, 5]]);
        assert_eq!(style_columns(&sizes, 2), vec![vec![0, 1], vec![2, 3, 4, 5]]);
        for n in 2..=4 {
            let cols = style_columns(&sizes, n);
            assert_eq!(cols.concat(), (0..sizes.len()).collect::<Vec<_>>(), "{n}");
            assert!(cols.iter().all(|c| !c.is_empty()), "{n}: {cols:?}");
        }
    }

    /// Fogline's pane keeps to the width it's given, however many of its dials are turned
    /// (the line naming them once widened the panel past the window, D75).
    #[test]
    fn fogline_controls_keep_their_width() {
        use dd_seq::fogline::{Controls, Dial};
        use eframe::egui;
        let ctx = egui::Context::default();
        crate::theme::install(&ctx, crate::theme::Palette::Amber);
        let t = crate::theme::Tokens::get(&ctx);
        let mut c = Controls::default();
        for turned in 0..=Dial::ALL.len() {
            if turned > 0 {
                c.set(Dial::ALL[turned - 1], 10);
            }
            // (the panel at its narrowest, as it opens, and at its widest)
            for w in [274.0, 324.0, 584.0] {
                let mut used = 0.0;
                for _ in 0..2 {
                    let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                        used = ui.scope(|ui| super::fogline_controls(ui, &t, &mut c, w)).response.rect.width();
                    });
                }
                assert!(used <= w + 10.5, "{turned} dials at {w}: {used}");
            }
        }
    }
}
