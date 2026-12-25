//! The app: its state, keeping the engine in step with the project, the transport and
//! recording, files, and the layout. The panels are in their own modules.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread::JoinHandle;

use crate::dialogs::{Kind, Want};
pub(crate) use dd_gallery::doc::EXTENSION;
use dd_gallery::doc::{Document, OLD_EXTENSION};
use dd_gallery::resolve::Editor;
use dd_seq::compose::{Recipe, compose, keep_levels, keep_sounds};
use dd_seq::engine::{Cmd, Edit, MixSettings, SlotFrom};
use dd_seq::fonts::{FontBank, make_instrument, soundfont_dir};
use dd_seq::project::{Block, PPQ, Project, Source, Track};
use dd_seq::record::Take;
use dd_seq::timeline::{Msg, Timeline};
use eframe::egui;

use crate::audio::Audio;
use crate::live::{Live, MidiIn, qwerty_key};
use crate::roll::RollState;
use crate::theme::{APP_NAME, Palette, Tokens, WORDMARK};
use crate::widgets::{self, Icon};

const KEY_PALETTE: &str = "palette";
const KEY_RECENT: &str = "recent";
const KEY_SETTINGS: &str = "settings";
const UNDO_DEPTH: usize = 200;

/// The grid notes snap to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Snap {
    Bar,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    EighthTriplet,
    SixteenthTriplet,
    Off,
}

impl Snap {
    pub const ALL: [Snap; 8] =
        [Snap::Bar, Snap::Half, Snap::Quarter, Snap::Eighth, Snap::Sixteenth, Snap::EighthTriplet, Snap::SixteenthTriplet, Snap::Off];

    pub fn label(self) -> &'static str {
        match self {
            Snap::Bar => "Bar",
            Snap::Half => "1/2",
            Snap::Quarter => "1/4",
            Snap::Eighth => "1/8",
            Snap::Sixteenth => "1/16",
            Snap::EighthTriplet => "1/8 T",
            Snap::SixteenthTriplet => "1/16 T",
            Snap::Off => "Off",
        }
    }

    pub fn ticks(self, p: &Project) -> u32 {
        match self {
            Snap::Bar => p.bar_ticks(),
            Snap::Half => PPQ * 2,
            Snap::Quarter => PPQ,
            Snap::Eighth => PPQ / 2,
            Snap::Sixteenth => PPQ / 4,
            Snap::EighthTriplet => PPQ / 3,
            Snap::SixteenthTriplet => PPQ / 6,
            Snap::Off => PPQ / 32,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tab {
    Sound,
    Effects,
    Score,
    Gallery,
}

/// Settings remembered between runs.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub snap: Snap,
    pub count_in: bool,
    pub metronome: bool,
    pub quantize_takes: bool,
    pub replace_takes: bool,
    pub qwerty: bool,
    pub show_mixer: bool,
    pub show_keys: bool,
    pub ghosts: bool,
    pub tab: Tab,
    pub midi_port: Option<String>,
    pub volume: f32,
    pub stems_with_gallery: bool,
    /// A new piece keeps the current tracks' sounds and mix.
    pub keep_sounds: bool,
    /// New notes (and a new piece) turn each track's density and complexity somewhere
    /// new (D36).
    pub vary_dials: bool,
    /// Ask GitHub for a newer release when the app opens.
    pub check_updates: bool,
    /// Pause the sound output when idle so the computer can sleep, at the cost of a
    /// moment's delay on the first note after (D41, D42).
    pub sleep_priority: bool,
    /// The mashups saved in the Score tab's Mashups pane (D47).
    pub mashups: Vec<SavedMashup>,
    /// The settings drawer on the right is out (D48).
    pub drawer_open: bool,
    /// How far Remix goes, 0..1: a touch to radical (D67).
    pub remix: f32,
}

/// A mashup kept to make again: its recipe (the styles, seed and key) and the tempo,
/// metre and length it was made at.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedMashup {
    pub name: String,
    pub recipe: Recipe,
    pub bpm: f64,
    pub meter: (u32, u32),
    pub bars: u32,
}

/// Add a mashup to the saved ones under `title` (with a number after it if that name is
/// taken): its name, or the name it is saved under already if it is.
pub fn save_mashup(
    saved: &mut Vec<SavedMashup>,
    title: &str,
    recipe: Recipe,
    bpm: f64,
    meter: (u32, u32),
    bars: u32,
) -> Result<String, String> {
    if let Some(s) = saved.iter().find(|s| s.recipe == recipe && (s.bpm, s.meter, s.bars) == (bpm, meter, bars)) {
        return Err(s.name.clone());
    }
    let base = if title.trim().is_empty() { "Mashup" } else { title.trim() };
    let name = std::iter::once(base.to_string())
        .chain((2..).map(|n| format!("{base} {n}")))
        .find(|n| !saved.iter().any(|s| &s.name == n))
        .unwrap_or_default();
    saved.push(SavedMashup { name: name.clone(), recipe, bpm, meter, bars });
    Ok(name)
}

/// The Score tab's mashup switch, and the styles picked while it is on, the lead first.
#[derive(Default)]
pub struct MashupPick {
    pub on: bool,
    pub pick: Vec<dd_seq::compose::Style>,
}

impl MashupPick {
    /// Show a piece's styles: on, with its styles picked, for a mashup; off for one
    /// style (or none).
    pub fn follow(&mut self, recipe: Option<&Recipe>) {
        match recipe.filter(|r| dd_seq::mashup::is_mashup(r)) {
            Some(r) => *self = MashupPick { on: true, pick: dd_seq::mashup::styles(r) },
            None => *self = MashupPick::default(),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            snap: Snap::Sixteenth,
            count_in: true,
            metronome: false,
            quantize_takes: false,
            replace_takes: false,
            qwerty: true,
            show_mixer: false,
            show_keys: true,
            ghosts: true,
            tab: Tab::Sound,
            midi_port: None,
            volume: 0.9,
            stems_with_gallery: false,
            keep_sounds: false,
            vary_dials: true,
            check_updates: true,
            sleep_priority: true,
            mashups: Vec::new(),
            drawer_open: true,
            remix: 0.4,
        }
    }
}

/// The on-screen performance controls.
#[derive(Clone, Copy, Debug, Default)]
pub struct Perf {
    /// Ribbon / pitch bend, -1..1 (springs back to 0).
    pub bend: f32,
    pub wheel: f32,
    /// Touch (aftertouch), 0..1 (springs back to 0).
    pub touch: f32,
    pub sustain: bool,
}

struct Job {
    label: String,
    handle: Option<JoinHandle<Result<String, String>>>,
    progress: Arc<AtomicU32>,
    cancel: Arc<AtomicBool>,
    /// When it started, and the estimate of its whole length so far (seconds), smoothed.
    started: std::time::Instant,
    total: Option<f64>,
}

impl Job {
    /// Its time so far and, once it has gone far enough to tell, about how long is left:
    /// the time so far stretched to the whole by the progress, smoothed so it settles.
    fn timing(&mut self) -> (f64, Option<f64>) {
        let elapsed = self.started.elapsed().as_secs_f64();
        let f = self.progress.load(Ordering::Relaxed) as f64 / 1000.0;
        if f >= 0.02 && elapsed >= 1.5 {
            let guess = elapsed / f;
            self.total = Some(match self.total {
                Some(t) => t + (guess - t) * 0.05,
                None => guess,
            });
        }
        (elapsed, self.total.map(|t| (t - elapsed).max(0.0)))
    }
}

/// Minutes and seconds (hours too, past an hour).
fn clock(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub struct App {
    pub(crate) doc: Document,
    pub(crate) path: Option<PathBuf>,
    saved: Document,
    undo: Vec<Project>,
    redo: Vec<Project>,
    committed: Project,
    pub(crate) fonts: FontBank,
    pub(crate) font_errors: Vec<String>,
    pub(crate) audio: Option<Audio>,
    audio_error: Option<String>,
    pub(crate) live: Arc<Live>,
    pub(crate) midi: MidiIn,
    pub(crate) midi_ports: Vec<String>,
    /// What the engine was last given: its instruments and mix, and its timeline.
    synced: Option<Project>,
    synced_music: Option<Project>,
    synced_loop: Option<Option<(f64, f64)>>,
    pub(crate) inst_errors: Vec<Option<String>>,
    pub(crate) sel: usize,
    pub(crate) roll: RollState,
    pub(crate) settings: Settings,
    pub(crate) octave: i32,
    pub(crate) key_vel: u8,
    qwerty_down: Vec<(egui::Key, u8)>,
    pub(crate) perf: Perf,
    /// Where playback started, to go back to on stop.
    play_from: f64,
    rec_from: f64,
    job: Option<Job>,
    /// The file or folder dialog open, if any (see `dialogs`).
    pub(crate) asking: Option<crate::dialogs::Asking>,
    /// The calculator's proposed section lengths, while the user tries them.
    pub(crate) fit: Option<crate::panels::FitPlan>,
    pub(crate) status: String,
    /// What opening a file couldn't bring back (a SoundFont not found, and the tracks
    /// that play another sound for it), shown until OK is clicked.
    pub(crate) notice: Vec<String>,
    /// The size of the video being exported (a quick preview isn't kept as the
    /// gallery's choice).
    pub(crate) video_size: dd_gallery::slideshow::VideoSize,
    pub(crate) about: crate::about::About,
    pub(crate) prefs: crate::prefs::Prefs,
    pub(crate) guide: crate::guide::Guide,
    pub(crate) mashup: MashupPick,
    #[cfg(target_os = "macos")]
    menu: Option<crate::menu::MacMenu>,
    /// The pane reordering the gallery's photos, while it's open.
    pub(crate) reorder: Option<crate::reorder::Reorder>,
    update: Option<crate::update::UpdateStatus>,
    update_rx: Option<std::sync::mpsc::Receiver<crate::update::UpdateStatus>>,
    /// The track whose name is being edited (double-click a name).
    pub(crate) renaming: Option<usize>,
    palette: Palette,
    title: String,
    pub(crate) recent: Vec<PathBuf>,
    pub(crate) clipboard: Vec<dd_seq::project::Note>,
    /// The tempo, metre and length last seen, to notice when they change.
    shape: Shape,
    /// A preview to play once the engine has the track's new sound.
    pub(crate) audition: Option<(usize, dd_seq::engine::Preview)>,
    /// What the level meters show: each track's, then the master's left and right. Read
    /// from the engine once a frame and shared by the track list and the mixer, rising at
    /// once and falling smoothly.
    pub(crate) meters: Vec<f32>,
    /// Each track's compressor's gain reduction in dB, rising at once and falling like
    /// the meters.
    pub(crate) reductions: Vec<f32>,
    meters_at: f64,
    snapshot: Option<crate::snapshot::Snapshot>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let storage = cc.storage;
        let storage = if crate::snapshot::Snapshot::from_env().is_some() { None } else { storage };
        let palette = storage
            .and_then(|s| eframe::get_value::<String>(s, KEY_PALETTE))
            .and_then(|k| Palette::from_key(&k))
            .or_else(|| std::env::var("KIBBLE_PALETTE").ok().and_then(|k| Palette::from_key(&k)))
            .unwrap_or(Palette::Amber);
        let settings: Settings = storage.and_then(|s| eframe::get_value(s, KEY_SETTINGS)).unwrap_or_default();
        let recent: Vec<PathBuf> = storage.and_then(|s| eframe::get_value(s, KEY_RECENT)).unwrap_or_default();
        crate::theme::install(&cc.egui_ctx, palette);

        let mut fonts = FontBank::default();
        let font_errors = match soundfont_dir() {
            Some(d) => fonts.load_dir(&d),
            None => vec!["The bundled SoundFonts weren't found: SoundFont tracks will be silent. Load one under Sound.".into()],
        };
        let (audio, audio_error) = match Audio::start() {
            Ok(a) => (Some(a), None),
            Err(e) => (None, Some(e)),
        };
        if let Some(a) = &audio {
            dd_dsp::sampler::warm_up(a.sample_rate);
        }
        let live = Live::new(audio.as_ref().map(|a| a.sender()), audio.as_ref().map(|a| a.shared.clone()), cc.egui_ctx.clone());
        // a new piece every time it opens
        let seed = if std::env::var_os("KIBBLE_SCREENSHOT").is_some() { 7 } else { entropy() };
        let doc = Document::new(compose(&Recipe::random(seed), 66.0, (4, 4), 24));
        let mut app = App {
            saved: doc.clone(),
            committed: doc.project.clone(),
            doc,
            path: None,
            undo: Vec::new(),
            redo: Vec::new(),
            fonts,
            font_errors,
            audio,
            audio_error,
            live,
            midi: MidiIn::new(),
            midi_ports: MidiIn::ports(),
            synced: None,
            synced_music: None,
            synced_loop: None,
            inst_errors: Vec::new(),
            sel: 0,
            roll: RollState::default(),
            settings,
            octave: 4,
            key_vel: 100,
            qwerty_down: Vec::new(),
            perf: Perf::default(),
            play_from: 0.0,
            rec_from: 0.0,
            job: None,
            asking: None,
            fit: None,
            status: String::new(),
            notice: Vec::new(),
            video_size: Default::default(),
            about: Default::default(),
            prefs: Default::default(),
            guide: Default::default(),
            mashup: Default::default(),
            #[cfg(target_os = "macos")]
            menu: crate::menu::MacMenu::install(&cc.egui_ctx),
            reorder: None,
            update: None,
            update_rx: None,
            renaming: None,
            palette,
            title: String::new(),
            recent,
            clipboard: Vec::new(),
            shape: Shape::default(),
            audition: None,
            meters: Vec::new(),
            reductions: Vec::new(),
            meters_at: 0.0,
            snapshot: crate::snapshot::Snapshot::from_env(),
        };
        if app.settings.check_updates && app.snapshot.is_none() {
            app.start_update_check(&cc.egui_ctx);
        }
        if let Some(port) = app.settings.midi_port.clone()
            && app.midi_ports.contains(&port)
        {
            app.midi.connect(Some(&port), app.live.clone());
        } else if app.settings.midi_port.is_none()
            && let Some(first) = app.midi_ports.first().cloned()
        {
            // a keyboard plugged in plays straight away
            app.midi.connect(Some(&first), app.live.clone());
        }
        app.roll.fit_to(&app.doc.project);
        app.shape = Shape::of(&app.doc.project);
        // (a photo folder for the gallery, without the reorder pane)
        if app.snapshot.as_ref().is_some_and(|s| s.wants("photos"))
            && let Some(dir) = std::env::var_os("KIBBLE_SCREENSHOT_PHOTOS")
        {
            app.doc.gallery.folder = Some(dir.into());
        }
        if app.snapshot.as_ref().is_some_and(|s| s.wants("reorder")) {
            if let Some(dir) = std::env::var_os("KIBBLE_SCREENSHOT_PHOTOS") {
                app.doc.gallery.folder = Some(dir.into());
            }
            // (the last two left out, to show both rows)
            let photos = app.doc.gallery.photos().unwrap_or_default();
            let names = photos.iter().rev().take(2).filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
            app.doc.gallery.left_out = names.collect();
            if app.snapshot.as_ref().is_some_and(|s| s.wants("short")) {
                app.doc.gallery.format = dd_gallery::slideshow::Format::Short;
            }
            app.open_reorder(&cc.egui_ctx);
        }
        if let Some(snap) = &app.snapshot {
            // screenshots start from defaults and never touch the user's settings
            app.settings = Settings::default();
            let pick = |name: &str| app.doc.project.tracks.iter().position(|t| t.name == name);
            if snap.wants("mixer") {
                app.settings.show_mixer = true;
            }
            for (w, tab) in [("effects", Tab::Effects), ("score", Tab::Score), ("gallery", Tab::Gallery)] {
                if snap.wants(w) {
                    app.settings.tab = tab;
                }
            }
            if snap.wants("sax") {
                app.sel = pick("Sax").unwrap_or(0);
            }
            if snap.wants("bells") {
                app.sel = pick("Bells").unwrap_or(0);
            }
            for (w, name) in [("bass", "Bass"), ("city", "City"), ("drone", "Drone")] {
                if snap.wants(w) {
                    app.sel = pick(name).unwrap_or(0);
                }
            }
            if snap.wants("layer2") {
                cc.egui_ctx.data_mut(|d| d.insert_temp(egui::Id::unique("dd-edit-layer"), 1usize));
            }
            app.about.open = snap.wants("about");
            app.prefs.open = snap.wants("prefs");
            app.guide.open = snap.wants("guide");
            if snap.wants("inout") {
                let g = &mut app.doc.gallery;
                (g.transition, g.outro_bars, g.fade_in, g.fade_out, g.first_fade_in) =
                    (dd_gallery::slideshow::Transition::FadeInOut, 0, 8.0, 8.0, 4.0);
            }
            if let Some(dir) = std::env::var_os("KIBBLE_SCREENSHOT_PHOTOS") {
                app.doc.gallery.folder = Some(dir.into());
            }

            // these change the piece after it opens, as a user would
            if snap.wants("edited") {
                app.doc.project.tracks[0].notes.pop();
                app.shape.untouched = false;
            }
            if snap.wants("added") {
                let mut b = app.doc.project.arrangement();
                b.push(Block::new(dd_seq::project::Part::Neon, 4));
                app.doc.project.set_arrangement(&b);
            }
            if snap.wants("long") {
                app.doc.project.length_bars = 48;
            }
            if snap.wants("fast") {
                app.doc.project.bpm = 124.0;
            }
            for (w, style) in [
                ("pursuit", dd_seq::compose::Style::Pursuit),
                ("blackout", dd_seq::compose::Style::Blackout),
                ("momento", dd_seq::compose::Style::Momento),
                ("noir", dd_seq::compose::Style::Noir),
                ("overcity", dd_seq::compose::Style::Overcity),
                ("derelict", dd_seq::compose::Style::Derelict),
                ("homeward", dd_seq::compose::Style::Homeward),
                ("return", dd_seq::compose::Style::Return),
                ("chamber", dd_seq::compose::Style::Chamber),
                ("orbit", dd_seq::compose::Style::Orbit),
                ("nebula", dd_seq::compose::Style::Nebula),
                ("vigil", dd_seq::compose::Style::Vigil),
                ("cinder", dd_seq::compose::Style::Cinder),
                ("filmstrip", dd_seq::compose::Style::Filmstrip),
                ("strata", dd_seq::compose::Style::Strata),
                ("canopy", dd_seq::compose::Style::Canopy),
                ("tarn", dd_seq::compose::Style::Tarn),
                ("glassmere", dd_seq::compose::Style::Glassmere),
                ("quiet", dd_seq::compose::Style::QuietHours),
                ("deepfield", dd_seq::compose::Style::DeepField),
                ("mistlight", dd_seq::compose::Style::Mistlight),
                ("haar", dd_seq::compose::Style::Haar),
                ("sunreel", dd_seq::compose::Style::Sunreel),
                ("fogline", dd_seq::compose::Style::Fogline),
            ] {
                if snap.wants(w)
                    && let Some(r) = &mut app.doc.project.recipe
                {
                    r.style = style;
                    style.settle(r);
                    app.doc.project.bpm = style.tempo();
                    app.doc.project.meter = style.meter_from(app.doc.project.meter);
                    if let Some(bars) = style.bars() {
                        app.doc.project.length_bars = bars;
                    }
                    // (a few of Fogline's controls set, to show them)
                    if style == dd_seq::compose::Style::Fogline {
                        r.controls = dd_seq::fogline::Controls::parse("depth=8,density=7,organic=6,sections=6,contrast=6,arc=dawn")
                            .unwrap_or_default();
                    }
                }
            }
            if snap.wants("mashup")
                && let Some(r) = &mut app.doc.project.recipe
            {
                use dd_seq::compose::Style;
                r.style = Style::Tarn;
                r.with = [Some(Style::DeepField), None];
                Style::Tarn.settle(r);
                app.doc.project.bpm = Style::Tarn.tempo();
                app.mashup = MashupPick { on: true, pick: vec![Style::Tarn, Style::DeepField] };
                let (bpm, bars) = (app.doc.project.bpm, app.doc.project.length_bars);
                app.settings.mashups.clear();
                let _ = save_mashup(&mut app.settings.mashups, "Golden Drift", *r, bpm, (4, 4), bars);
                let other = Recipe { seed: r.seed + 1, ..*r };
                let _ = save_mashup(&mut app.settings.mashups, "Golden Drift", other, bpm, (4, 4), bars);
                let three = Recipe { style: Style::Nocturne, with: [Some(Style::Canopy), Some(Style::Pursuit)], ..*r };
                let _ = save_mashup(&mut app.settings.mashups, "Blue Memory", three, 66.0, (4, 4), 40);
            }
            if snap.wants("vary") {
                // the tracks varied (D66), as a remix at 60% leaves them
                let _ = dd_seq::remix::remix(&mut app.doc.project, 0.6, 9);
                app.settings.remix = 0.6;
            }
            if snap.wants("drawer-closed") {
                app.settings.drawer_open = false;
            }
            if snap.wants("comp") {
                // the compressor on for the first three tracks, from their parts' settings
                for t in app.doc.project.tracks.iter_mut().take(3) {
                    t.strip.comp = dd_seq::project::Comp::for_role(t.role, t.source.is_drums());
                }
            }
            if snap.wants("volume") {
                // the volume lane, with the selected track rising over six bars and falling at the end
                app.roll.lane = crate::roll::Lane::Volume;
                let levels = &mut app.doc.project.tracks[app.sel].levels;
                for (bar, value) in [(4, 30), (10, 110), (20, 110), (23, 20)] {
                    dd_seq::project::set_level(levels, bar, value);
                }
            }
        }
        app.send(Cmd::Metronome(app.settings.metronome));
        app.send(Cmd::Volume(app.settings.volume));
        app.status = match (&app.audio_error, app.font_errors.first()) {
            (Some(e), _) => format!("No audio output: {e}"),
            (None, Some(e)) => e.clone(),
            (None, None) => format!(
                "{} SoundFonts loaded. Press Space to play \u{201c}{}\u{201d}; 🎲 for another piece.",
                app.fonts.fonts.len(),
                app.doc.project.title
            ),
        };
        app
    }

    pub(crate) fn project(&self) -> &Project {
        &self.doc.project
    }

    pub(crate) fn send(&self, cmd: Cmd) {
        if let Some(a) = &self.audio {
            a.send(cmd);
        }
    }

    pub(crate) fn position(&self) -> f64 {
        self.audio.as_ref().map_or(0.0, |a| a.shared.position())
    }

    pub(crate) fn heard(&self) -> f64 {
        self.audio.as_ref().map_or(0.0, |a| a.shared.heard_now())
    }

    pub(crate) fn playing(&self) -> bool {
        self.audio.as_ref().is_some_and(|a| a.shared.is_playing())
    }

    pub(crate) fn recording(&self) -> bool {
        self.live.recording()
    }

    // ------------------------------------------------------------ engine sync

    /// Bring the engine up to date with the project: instruments, the mix, the
    /// timeline (not during a drag or a take), and the loop.
    fn sync_engine(&mut self, dragging: bool) {
        // the beds run the whole piece, however it has changed (not mid-drag; before the
        // undo step is taken, so an edit and this are one step)
        if !dragging {
            dd_seq::ambience::fit(&mut self.doc.project);
        }
        if self.audio.is_none() {
            return;
        }
        let sr = self.audio.as_ref().map_or(48000, |a| a.sample_rate);
        let p = self.doc.project.clone();
        let prev = self.synced.take();
        // where each track was before: tracks added, removed or moved leave the others
        // playing (D73)
        let places = match &prev {
            Some(q) => match_tracks(&q.tracks, &p.tracks),
            None => vec![None; p.tracks.len()],
        };
        let moved = prev.as_ref().is_none_or(|q| q.tracks.len() != p.tracks.len()) || places.iter().enumerate().any(|(i, j)| *j != Some(i));
        // at a new tempo the playhead stays on the same beat, not the same second
        let scale = self.synced_music.as_ref().map_or(1.0, |q| if q.bpm > 0.0 && p.bpm > 0.0 { q.bpm / p.bpm } else { 1.0 });
        if moved {
            // keys held on the keyboard are let go on the track they were played on
            self.live.release_all();
            let (mut list, mut errors) = (Vec::new(), Vec::new());
            for (t, place) in p.tracks.iter().zip(&places) {
                match place {
                    Some(j) => {
                        list.push(SlotFrom::Keep(*j));
                        errors.push(self.inst_errors.get(*j).cloned().flatten());
                    }
                    None => {
                        let (inst, err) = make_instrument(&t.source, &self.fonts, sr);
                        list.push(SlotFrom::New(inst));
                        errors.push(err);
                    }
                }
            }
            self.inst_errors = errors;
            // instruments, mix and notes together, so no block plays one track's notes on
            // another's instrument
            self.send(Cmd::Edit(Box::new(Edit {
                timeline: Arc::new(Timeline::from_project(&p)),
                scale,
                tracks: Some((list, Box::new(MixSettings::of(&p)))),
            })));
            self.play_from *= scale;
            self.synced_music = Some(p.clone());
        }
        if let Some(q) = &prev {
            for (i, (a, place)) in p.tracks.iter().zip(&places).enumerate() {
                let Some(b) = place.and_then(|j| q.tracks.get(j)) else { continue };
                if a.source == b.source {
                    continue;
                }
                match (&a.source, &b.source) {
                    // a dial being turned: the held notes follow it
                    (Source::Synth(pa), Source::Synth(_)) if dragging => self.send(Cmd::Tweak(i, Box::new(pa.clone()))),
                    (Source::Synth(pa), Source::Synth(_)) => self.send(Cmd::Patch(i, Box::new(pa.clone()))),
                    _ => {
                        let (inst, err) = make_instrument(&a.source, &self.fonts, sr);
                        self.send(Cmd::Instrument(i, inst));
                        self.inst_errors[i] = err;
                    }
                }
            }
        }
        if !moved && prev.as_ref().is_some_and(|q| MixSettings::of(q) != MixSettings::of(&p)) {
            self.send(Cmd::Mix(Box::new(MixSettings::of(&p))));
        }
        let music_changed = !moved && self.synced_music.as_ref().is_none_or(|q| !same_music(q, &p));
        if music_changed && !dragging && !self.recording() {
            self.send(Cmd::Edit(Box::new(Edit { timeline: Arc::new(Timeline::from_project(&p)), scale, tracks: None })));
            self.play_from *= scale;
            self.synced_music = Some(p.clone());
        }
        let lp = p.loop_bars.map(|(a, b)| (p.bar_secs() * a as f64, p.bar_secs() * b as f64));
        if self.synced_loop != Some(lp) {
            self.send(Cmd::Loop(lp));
            self.synced_loop = Some(lp);
        }
        self.synced = Some(p);
        let target = self.sel.min(self.doc.project.tracks.len().saturating_sub(1));
        if self.live.track.load(Ordering::Relaxed) != target {
            self.live.release_all();
            self.live.track.store(target, Ordering::Relaxed);
        }
    }

    /// Force every instrument to be made again (after loading a SoundFont).
    pub(crate) fn rebuild_instruments(&mut self) {
        self.synced = None;
    }

    // ------------------------------------------------------------ transport

    pub(crate) fn toggle_play(&mut self) {
        if self.recording() {
            self.stop_recording();
        } else if self.playing() {
            self.send(Cmd::Pause);
        } else {
            let mut at = self.position().max(0.0);
            if at >= self.project().music_secs() - 0.05 {
                at = 0.0;
            }
            self.play_from = at;
            self.send(Cmd::Play(at));
        }
    }

    /// Stop; a second stop goes back to the start.
    pub(crate) fn stop(&mut self) {
        if self.recording() {
            self.stop_recording();
            return;
        }
        if self.playing() {
            self.send(Cmd::Pause);
            self.send(Cmd::Seek(self.play_from));
        } else {
            self.send(Cmd::Seek(0.0));
            self.play_from = 0.0;
        }
    }

    pub(crate) fn seek(&mut self, secs: f64) {
        self.play_from = secs.max(0.0);
        self.send(Cmd::Seek(secs.max(0.0)));
    }

    /// Move the playhead to the start of the next section, or back to the start of this
    /// one (the one before, if it's just there, or playing within a second of it), and
    /// show it in the roll.
    pub(crate) fn skip_section(&mut self, forward: bool) {
        let p = &self.doc.project;
        let starts: Vec<u32> = p.block_ticks().iter().map(|(a, _)| *a).collect();
        let labels = p.section_labels();
        let now = p.secs_tick(self.position().max(0.0));
        let grace = if self.playing() { p.secs_tick(1.0) } else { p.beat_ticks() / 8 };
        let found =
            if forward { starts.iter().position(|&s| s > now + p.beat_ticks() / 8) } else { starts.iter().rposition(|&s| s + grace < now) };
        let (tick, what) = match found {
            Some(i) => (starts[i], labels.get(i).cloned().unwrap_or_default()),
            None if forward => {
                self.status = "The last section".into();
                return;
            }
            None => (0, "The start".into()),
        };
        let (secs, bar) = (p.tick_secs(tick), tick / p.bar_ticks().max(1) + 1);
        self.seek(secs);
        self.roll.reveal = Some(tick as f64);
        self.status = format!("{what}, bar {bar}");
    }

    pub(crate) fn toggle_record(&mut self) {
        if self.recording() {
            self.stop_recording();
            return;
        }
        if self.doc.project.tracks.is_empty() {
            self.status = "No track to record onto: start a new piece from File".into();
            return;
        }
        let was_playing = self.playing();
        let start = self.position().max(0.0);
        *self.live.take.lock().unwrap_or_else(|e| e.into_inner()) = Some(Take::new(self.sel));
        self.rec_from = start;
        self.send(Cmd::Endless(true));
        if !was_playing {
            let pre = if self.settings.count_in { self.project().bar_secs() } else { 0.0 };
            self.play_from = start;
            self.send(Cmd::Play(start - pre));
        }
        self.status = format!("Recording onto {}", self.doc.project.tracks[self.sel].name);
    }

    pub(crate) fn stop_recording(&mut self) {
        let take = self.live.take.lock().unwrap_or_else(|e| e.into_inner()).take();
        let now = self.heard();
        self.send(Cmd::Pause);
        self.send(Cmd::Endless(false));
        self.send(Cmd::Seek(self.rec_from));
        if let Some(take) = take {
            if take.is_empty() {
                self.status = "Nothing was played".into();
                return;
            }
            let grid = self.settings.snap.ticks(&self.doc.project);
            let q = self.settings.quantize_takes.then_some((grid, 1.0));
            let track = take.track;
            let n = take.commit(&mut self.doc.project, now, q, self.settings.replace_takes);
            self.status = format!("Recorded {n} notes onto {}", self.doc.project.tracks.get(track).map_or("", |t| t.name.as_str()));
        }
    }

    /// The panic button: stop where it is (a take ends), and silence every note and the
    /// reverb's, echo's and tape's tails at once, for a clean start.
    pub(crate) fn panic_stop(&mut self) {
        if self.recording() {
            self.stop_recording();
        } else if self.playing() {
            self.send(Cmd::Pause);
        }
        self.panic();
        self.status = "Panic: everything silenced".into();
    }

    pub(crate) fn panic(&mut self) {
        self.live.release_all();
        self.send(Cmd::Panic);
        self.perf = Perf::default();
    }

    /// A message from an on-screen control.
    pub(crate) fn play_live(&self, msg: Msg) {
        self.live.play(msg);
    }

    // ------------------------------------------------------------ undo

    fn track_undo(&mut self, pointer_down: bool) {
        if pointer_down || self.doc.project == self.committed {
            return;
        }
        let before = std::mem::replace(&mut self.committed, self.doc.project.clone());
        self.undo.push(before);
        if self.undo.len() > UNDO_DEPTH {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub(crate) fn undo(&mut self) {
        if let Some(p) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.doc.project, p));
            self.after_history();
            self.status = "Undone".into();
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(p) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.doc.project, p));
            self.after_history();
            self.status = "Redone".into();
        }
    }

    /// After undo or redo: what the screen keeps beside the piece follows the piece
    /// brought back. The Score tab's mashup switch and picks show its styles (a piece
    /// that isn't a mashup turns the switch off), and the calculator's proposal and a
    /// name being edited are let go.
    fn after_history(&mut self) {
        self.committed = self.doc.project.clone();
        self.shape = Shape::of(&self.doc.project);
        self.roll.selected.clear();
        self.sel = self.sel.min(self.doc.project.tracks.len().saturating_sub(1));
        self.mashup.follow(self.doc.project.recipe.as_ref());
        self.fit = None;
        self.renaming = None;
    }

    // ------------------------------------------------------------ files

    fn set_doc(&mut self, doc: Document, path: Option<PathBuf>) {
        self.panic();
        self.send(Cmd::Pause);
        self.send(Cmd::Seek(0.0));
        self.doc = doc;
        self.saved = self.doc.clone();
        self.committed = self.doc.project.clone();
        self.undo.clear();
        self.redo.clear();
        self.sel = 0;
        self.roll = RollState::default();
        self.roll.fit_to(&self.doc.project);
        self.synced = None;
        self.synced_music = None;
        self.shape = Shape::of(&self.doc.project);
        if let Some(p) = &path {
            self.recent.retain(|r| r != p);
            self.recent.insert(0, p.clone());
            self.recent.truncate(8);
        }
        self.path = path;
    }

    /// Write the piece again for a recipe at the current tempo, metre and length.
    /// `same_style`: the piece was in this style before (its dials and beds of ambience
    /// are kept; another style brings its own).
    pub(crate) fn recompose(&mut self, recipe: Recipe, keep: bool, same_style: bool) {
        self.recompose_to(recipe, keep, same_style, None);
    }

    /// Write the piece again in square phrases (one, two or four bars a chord), its
    /// sections moved to whole chords of the new length, its sounds, dials and beds kept.
    pub(crate) fn square_phrases(&mut self) {
        let p = &self.doc.project;
        let Some(r) = p.recipe else { return };
        let recipe = Recipe { square: true, written_at: 0.0, ..r };
        let probe = Project { recipe: Some(recipe), ..p.clone() };
        let cb = dd_seq::compose::chord_bars_at(&probe, p.bpm);
        let plan = p.plan().map(|plan| dd_seq::compose::snap_plan(&plan, cb));
        self.recompose_to(recipe, true, true, plan);
        self.status = format!("Written again in square phrases: {cb} bar{} a chord", if cb == 1 { "" } else { "s" });
    }

    /// Write the piece again for a recipe, to an arrangement of sections if one is
    /// given, else to the current one (if the composer can write it).
    fn recompose_to(&mut self, recipe: Recipe, keep: bool, same_style: bool, plan: Option<Vec<(dd_seq::project::Part, u32)>>) {
        let old = &self.doc.project;
        let same_sections = plan.is_none();
        let mut p = match plan.or_else(|| old.plan()) {
            Some(plan) => dd_seq::compose::compose_plan(&recipe, old.bpm, old.meter, &plan),
            None => compose(&recipe, old.bpm, old.meter, old.length_bars.max(2)),
        };
        if keep {
            keep_sounds(&mut p, old);
        }
        // the bar levels set by hand outlast new notes; but a mashup's turns are its own
        // (another set of styles, or a mashup's new sections, draws them afresh)
        let same_styles = old.recipe.map(|o| dd_seq::mashup::styles(&o)) == Some(dd_seq::mashup::styles(&recipe));
        if same_styles && !(dd_seq::mashup::is_mashup(&recipe) && !same_sections) {
            keep_levels(&mut p, old);
        }
        // the same style keeps its dials and its beds of ambience as they were set
        // (the recipe may already name the new style: the caller knows)
        if same_style {
            dd_seq::shape::keep_dials(&mut p, old);
            // (but Fogline's dials turned choose its beds: the hiss, crackle and drizzle)
            if old.recipe.is_none_or(|o| o.controls.same_sound(&recipe.controls)) {
                dd_seq::ambience::keep(&mut p, old);
            }
        }
        dd_seq::compose::keep_added(&mut p, old, keep);
        // the same sections keep the names they were given
        if same_sections && p.sections.len() == old.sections.len() {
            for (s, o) in p.sections.iter_mut().zip(&old.sections) {
                s.name = o.name.clone();
            }
        }
        let bars = p.bars();
        p.loop_bars = old.loop_bars.filter(|(a, _)| *a < bars).map(|(a, b)| (a, b.min(bars)));
        self.doc.project = p;
        self.sel = self.sel.min(self.doc.project.tracks.len().saturating_sub(1));
        self.roll.selected.clear();
        self.shape = Shape::of(&self.doc.project);
    }

    /// Take the peaks the engine has measured since the last frame (taking them resets
    /// them, so this is the only reader) and let the meters fall at 26 dB a second.
    fn update_meters(&mut self, ctx: &egui::Context) {
        let n = self.doc.project.tracks.len();
        let now = ctx.input(|i| i.time);
        let dt = (now - self.meters_at).clamp(0.0, 0.25) as f32;
        self.meters_at = now;
        let fall = 10f32.powf(-26.0 * dt / 20.0);
        let mut fresh: Vec<f32> = (0..n).map(|i| self.audio.as_ref().map_or(0.0, |a| a.shared.take_peak(i))).collect();
        let (l, r) = self.audio.as_ref().map_or((0.0, 0.0), |a| a.shared.take_master());
        fresh.extend([l, r]);
        self.meters.resize(n + 2, 0.0);
        for (m, f) in self.meters.iter_mut().zip(fresh) {
            *m = f.max(*m * fall);
            if *m < 1e-5 {
                *m = 0.0;
            }
        }
        self.reductions.resize(n, 0.0);
        for (i, g) in self.reductions.iter_mut().enumerate() {
            let fresh = self.audio.as_ref().map_or(0.0, |a| a.shared.take_reduction(i));
            *g = fresh.max(*g - 26.0 * dt);
            if *g < 0.05 {
                *g = 0.0;
            }
        }
        if self.meters.iter().any(|m| *m > 0.0) || self.reductions.iter().any(|g| *g > 0.0) {
            ctx.request_repaint();
        }
    }

    /// The selected track is always one of the music's (a bed of ambience isn't played,
    /// recorded or edited in the roll): the nearest one after it, else before.
    fn keep_sel_on_music(&mut self) {
        let tracks = &self.doc.project.tracks;
        if tracks.get(self.sel).is_none_or(|t| !t.ambience) {
            return;
        }
        if let Some(i) = (self.sel..tracks.len()).chain((0..self.sel).rev()).find(|&i| !tracks[i].ambience) {
            self.sel = i;
        }
    }

    /// A track's meter level.
    pub(crate) fn meter(&self, track: usize) -> f32 {
        self.meters.get(track).copied().unwrap_or(0.0)
    }

    /// A new seed, key and mode in the same style, at this tempo and length: with
    /// `new_sections`, a new arrangement of sections too (🎲 New piece); without, the
    /// sections as they are (New notes).
    pub(crate) fn new_piece(&mut self, new_sections: bool) {
        let style = self.doc.project.recipe.map(|r| r.style).unwrap_or_default();
        // (a mashup stays one: the same styles, new notes for each)
        let with = self.doc.project.recipe.map(|r| r.with).unwrap_or_default();
        // (Fogline's controls are the foundation: new notes keep them)
        let controls = self.doc.project.recipe.map(|r| r.controls).unwrap_or_default();
        let mut r = Recipe { style, with, controls, ..Recipe::random(entropy()) };
        style.settle(&mut r);
        let p = &self.doc.project;
        let plan = new_sections.then(|| dd_seq::compose::random_plan(&r, p.bpm, p.meter, p.length_bars.max(2)));
        self.recompose_to(r, self.settings.keep_sounds, true, plan);
        if self.settings.vary_dials {
            dd_seq::shape::vary(&mut self.doc.project, r.seed);
        }
        self.roll.fit_to(&self.doc.project);
        let styles = dd_seq::mashup::styles(&r).iter().map(|s| s.label()).collect::<Vec<_>>().join(" + ");
        self.status = format!("\u{201c}{}\u{201d}: {styles} in {}, seed {}", self.doc.project.title, r.key_label(), r.seed);
    }

    /// Remix the piece by the amount set (D67): its dials turned, and further up other
    /// styles leading, breakdowns and new notes for some tracks. Undo brings it back.
    pub(crate) fn remix(&mut self) {
        let amount = self.settings.remix;
        let seed = entropy() % 1_000_000;
        let out = dd_seq::remix::remix(&mut self.doc.project, amount, seed);
        self.shape = Shape::of(&self.doc.project);
        self.status = format!("Remixed {:.0}%: {}", amount * 100.0, out.summary());
    }

    /// Do what a section's button or menu asked: the piece keeps its other notes, and
    /// isn't written again around the change (it now counts as edited).
    pub(crate) fn section_action(&mut self, act: crate::roll::SectionAct) {
        use crate::roll::SectionAct;
        let i = act.section();
        let what = self.doc.project.section_labels().get(i).cloned().unwrap_or_default();
        let p = &mut self.doc.project;
        self.status = match act {
            SectionAct::Regenerate(i) => {
                let seed = entropy() % 1_000_000;
                if dd_seq::compose::regenerate_section(p, i, seed) {
                    format!("New notes for {what} (seed {seed})")
                } else {
                    "Only a composed piece can have new notes written".into()
                }
            }
            SectionAct::RegenerateTrack(i, k) => {
                let seed = entropy() % 1_000_000;
                let name = p.tracks.get(k).map_or(String::new(), |t| t.name.clone());
                if dd_seq::compose::regenerate_track_section(p, i, k, seed) {
                    self.sel = k;
                    format!("New notes for the {name} in {what} (seed {seed})")
                } else if p.recipe.is_none() || p.plan().is_none() {
                    "Only a composed piece can have new notes written".into()
                } else {
                    format!("The style doesn't write a part for the {name}")
                }
            }
            SectionAct::Copy(i, after) => {
                p.copy_section(i, after);
                format!("Copied {what} {}", if after { "after itself" } else { "in front of itself" })
            }
            SectionAct::Delete(i) => {
                p.delete_section(i);
                format!("Took out {what}")
            }
            SectionAct::Rename(i, name) => {
                let mut blocks = p.arrangement();
                if let Some(b) = blocks.get_mut(i) {
                    b.name = if name.is_empty() { b.part.map_or(String::new(), |p| p.label().into()) } else { name };
                }
                p.set_arrangement(&blocks);
                let now = p.section_labels().get(i).cloned().unwrap_or_default();
                format!("{what} is now {now}")
            }
            SectionAct::SetPart(i, part) => {
                let mut blocks = p.arrangement();
                let origin: Vec<Option<usize>> = (0..blocks.len()).map(Some).collect();
                if let Some(b) = blocks.get_mut(i) {
                    let named = b.own_name().is_some();
                    *b =
                        Block { name: if named { b.name.clone() } else { part.label().into() }, part: Some(part), seed: None, ..b.clone() };
                }
                self.apply_arrangement_with(blocks, origin, &[i]);
                format!("{what} is now a {}", part.label())
            }
        };
        self.roll.selected.clear();
        // so the change isn't taken for a new arrangement to write the piece again to
        self.shape = Shape::of(&self.doc.project);
    }

    /// Lay the sections out anew (`origin[i]`: the section block `i` was, none for a new
    /// one). An untouched composed piece is written again whole to fit (once the mouse
    /// is let go). Otherwise each section's notes move with it, and in a composed piece
    /// every section that is new, another part or another length is written again for
    /// its part and length, the rest kept as they are; in one that wasn't composed, a
    /// longer section plays its notes again to fill it.
    pub(crate) fn apply_arrangement(&mut self, blocks: Vec<Block>, origin: Vec<Option<usize>>) {
        self.apply_arrangement_with(blocks, origin, &[]);
    }

    /// As [`apply_arrangement`](Self::apply_arrangement), writing sections `also` again too.
    fn apply_arrangement_with(&mut self, blocks: Vec<Block>, origin: Vec<Option<usize>>, also: &[usize]) {
        let p = &mut self.doc.project;
        if blocks.is_empty() {
            p.sections.clear();
            return;
        }
        if p.untouched() {
            p.rearrange(&blocks, &origin);
            return;
        }
        let old = p.arrangement();
        let rewrite: Vec<usize> = blocks
            .iter()
            .zip(&origin)
            .enumerate()
            .filter(|(i, (b, o))| also.contains(i) || o.and_then(|j| old.get(j)).is_none_or(|ob| ob.part != b.part || ob.bars != b.bars))
            .map(|(i, _)| i)
            .collect();
        p.rearrange_with_notes(&blocks, &origin);
        if !rewrite.is_empty() {
            dd_seq::compose::rewrite_sections(p, &rewrite);
        }
        self.roll.selected.clear();
        self.shape = Shape::of(&self.doc.project);
    }

    /// Add a track of `role` with the notes the piece's style writes for it (else a
    /// part written over the piece's chords).
    pub(crate) fn add_track(&mut self, role: dd_seq::palette::Role) {
        let style = self.doc.project.recipe.map(|r| r.style);
        let (i, by_style) = dd_seq::compose::add_track(&mut self.doc.project, role, None);
        self.sel = i;
        let name = self.doc.project.tracks[i].name.clone();
        self.status = match (by_style, style) {
            (true, Some(s)) => format!("Added the {name}, as {} writes it", s.label()),
            (false, Some(s)) => {
                format!("Added the {name}: {} doesn't write a {} part, so one is written over the piece's chords", s.label(), role.label())
            }
            (_, None) => format!("Added the {name}, written over the piece's chords"),
        };
        self.shape = Shape::of(&self.doc.project);
    }

    /// When the tempo, metre, length or sections change, a composed piece that hasn't been
    /// edited is written again to fit; an edited one keeps its notes, with those held
    /// to the end held to the new end. A changed recipe (key, mode, seed, density)
    /// always writes the piece again. All of it waits for the mouse to be let go.
    fn follow_shape(&mut self, pointer_down: bool) {
        let now = Shape::of(&self.doc.project);
        if pointer_down || self.recording() || now.same(&self.shape) {
            self.shape.untouched = now.untouched;
            return;
        }
        let before = std::mem::replace(&mut self.shape, now.clone());
        match (before.recipe, now.recipe) {
            (Some(old), Some(r)) if old != r => {
                // (another set of styles, made a mashup or no longer one, counts as a new style)
                let same_style = r.style == old.style && r.with == old.with;
                // a new style chooses its chord length from the tempo again
                let r = if !same_style { Recipe { written_at: 0.0, ..r } } else { r };
                // a new seed brings new sounds, unless they're kept; a new style always
                // brings its own (another style's instruments don't suit it); Fogline's
                // dials turned bring the sounds and mix they ask for (D70)
                let dials_turned = !r.controls.same_sound(&old.controls);
                let keep = same_style && (r.seed == old.seed || self.settings.keep_sounds) && !dials_turned;
                // (Fogline leading, chosen or its sections asked for: its own arrangement,
                // written afresh at this length; its sections are one of its controls)
                let fog_sections = r.style == dd_seq::compose::Style::Fogline
                    && (old.style != r.style || r.controls.sections() != old.controls.sections());
                let plan = fog_sections.then(|| {
                    dd_seq::compose::default_plan_for(&r, self.doc.project.bpm, self.doc.project.meter, self.doc.project.length_bars.max(2))
                });
                self.recompose_to(r, keep, same_style, plan);
                self.status = if same_style && r.controls != old.controls {
                    format!("Fogline: {}", r.controls.describe())
                } else {
                    format!("\u{201c}{}\u{201d}: {}, seed {}", self.doc.project.title, r.key_label(), r.seed)
                };
            }
            (_, Some(r)) if before.untouched => {
                // at a new tempo the piece keeps its notes in the bar, so every part slows
                // or quickens together (else the parts the composer times in seconds,
                // its chords and bells, would change while the rest kept to the beat)
                let r = if now.bpm != before.bpm && now.meter == before.meter {
                    let was = Project { bpm: before.bpm, ..self.doc.project.clone() };
                    dd_seq::compose::at_any_tempo(&was).unwrap_or(r)
                } else {
                    r
                };
                self.recompose(r, true, true);
                self.status = format!("Written again for {} bars at {} bpm", self.doc.project.length_bars, self.doc.project.bpm);
            }
            _ if now.bars != before.bars => {
                dd_seq::compose::resize(&mut self.doc.project, before.bars, now.bars);
                self.shape = Shape::of(&self.doc.project);
            }
            _ => {}
        }
    }

    pub(crate) fn new_doc(&mut self) {
        self.set_doc(Document::new(dd_seq::demo::blank()), None);
    }

    pub(crate) fn open(&mut self) {
        let d = rfd::AsyncFileDialog::new().add_filter("Kibble-481 project or MIDI", &[EXTENSION, OLD_EXTENSION, "mid", "midi"]);
        self.ask(Want::Open, Kind::File, d);
    }

    pub(crate) fn open_path(&mut self, path: PathBuf) {
        let is_midi =
            path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("mid") || e.eq_ignore_ascii_case("midi"));
        if is_midi {
            match dd_seq::midi_file::load(&path, &self.fonts) {
                Ok(p) => {
                    self.status = format!("Opened {}", path.display());
                    self.set_doc(Document::new(p), None);
                }
                Err(e) => self.status = format!("Couldn't open: {e}"),
            }
            return;
        }
        match Document::open(&path) {
            Ok(o) => {
                // its SoundFonts load from where they were; a track whose font can't be
                // found plays its style's sound instead, and the person is told
                let as_saved = o.doc.clone();
                let mut doc = o.doc;
                let notice = dd_gallery::doc::restore_fonts(&mut doc, &o.fonts, path.parent(), &mut self.fonts);
                self.status = format!("Opened {}", path.display());
                self.set_doc(doc, Some(path));
                if !notice.is_empty() {
                    // (not what was saved: saving keeps the sounds it plays now)
                    self.saved = as_saved;
                    self.notice = notice;
                }
            }
            Err(e) => self.status = format!("Couldn't open: {e}"),
        }
    }

    /// Add the tracks of a MIDI file to this project.
    pub(crate) fn merge_midi(&mut self) {
        self.ask(Want::MergeMidi, Kind::File, rfd::AsyncFileDialog::new().add_filter("MIDI", &["mid", "midi"]));
    }

    pub(crate) fn merge_midi_from(&mut self, path: PathBuf) {
        match dd_seq::midi_file::load(&path, &self.fonts) {
            Ok(q) => {
                let n = q.tracks.len();
                let base = self.doc.project.tracks.len();
                for (i, mut t) in q.tracks.into_iter().enumerate() {
                    t.color = dd_seq::project::NEON[(base + i) % dd_seq::project::NEON.len()];
                    self.doc.project.tracks.push(t);
                }
                self.status = format!("Added {n} tracks from {}", path.display());
            }
            Err(e) => self.status = format!("Couldn't read that MIDI file: {e}"),
        }
    }

    pub(crate) fn save(&mut self, as_new: bool) {
        match (&self.path, as_new) {
            (Some(p), false) => self.save_to(p.clone()),
            _ => {
                let name = format!("{}.{EXTENSION}", self.version_name());
                let d = rfd::AsyncFileDialog::new().add_filter("Kibble-481 project", &[EXTENSION]).set_file_name(name);
                self.ask(Want::Save, Kind::Save, d);
            }
        }
    }

    pub(crate) fn save_to(&mut self, path: PathBuf) {
        match self.doc.save(&path, &self.fonts) {
            Ok(()) => {
                self.saved = self.doc.clone();
                self.status = format!("Saved {}", path.display());
                self.recent.retain(|r| r != &path);
                self.recent.insert(0, path.clone());
                self.path = Some(path);
            }
            Err(e) => self.status = format!("Couldn't save: {e}"),
        }
    }

    /// The name a save or export suggests: the title, the seed and the time in UTC.
    fn version_name(&self) -> String {
        dd_gallery::export::version_name(&self.doc.project, std::time::SystemTime::now())
    }

    /// What opening a file couldn't bring back, with an OK.
    fn show_notice(&mut self, ctx: &egui::Context) {
        if self.notice.is_empty() {
            return;
        }
        let mut ok = false;
        egui::Modal::new(egui::Id::unique("open-notice")).show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.heading("Some sounds aren't available");
            ui.add_space(6.0);
            for line in &self.notice {
                ui.label(line);
            }
            ui.add_space(6.0);
            ui.label("Load the SoundFont again (Sound tab, Load .sf2…) to choose it once more.");
            ui.add_space(8.0);
            ok = ui.button("OK").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape));
        });
        if ok {
            self.notice.clear();
        }
    }

    pub(crate) fn dirty(&self) -> bool {
        self.doc != self.saved
    }

    pub(crate) fn save_midi(&mut self) {
        let d = rfd::AsyncFileDialog::new().add_filter("MIDI", &["mid"]).set_file_name(format!("{}.mid", self.version_name()));
        self.ask(Want::SaveMidi, Kind::Save, d);
    }

    pub(crate) fn save_midi_to(&mut self, path: PathBuf) {
        self.status = match dd_seq::midi_file::save(&self.doc.project, &path) {
            Ok(()) => format!("Saved {}", path.display()),
            Err(e) => format!("Couldn't save the MIDI file: {e}"),
        };
    }

    /// The gallery's image changes as a cue list, only when asked for (D71).
    pub(crate) fn save_cues(&mut self) {
        let d = rfd::AsyncFileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("{}-cues.csv", self.version_name()));
        self.ask(Want::SaveCues, Kind::Save, d);
    }

    pub(crate) fn save_cues_to(&mut self, path: PathBuf) {
        self.status = match dd_gallery::export::save_cues(&self.doc, &path) {
            Ok(()) => format!("Saved {}", path.display()),
            Err(e) => format!("Couldn't save the cue list: {e}"),
        };
    }

    pub(crate) fn export_wav(&mut self) {
        let d = rfd::AsyncFileDialog::new().add_filter("WAV", &["wav"]).set_file_name(format!("{}.wav", self.version_name()));
        self.ask(Want::ExportWav, Kind::Save, d);
    }

    pub(crate) fn export_wav_to(&mut self, path: PathBuf) {
        let (p, fonts) = (self.doc.project.clone(), self.fonts.clone());
        self.start_job("Rendering the mix", move |progress, cancel| {
            dd_seq::render::render_wav(&p, &fonts, None, &path, progress, cancel)?;
            Ok(format!("Exported {}", path.display()))
        });
    }

    pub(crate) fn export_stems(&mut self) {
        self.ask(Want::Stems, Kind::Folder, rfd::AsyncFileDialog::new().set_title("Choose a folder for the stems"));
    }

    pub(crate) fn export_stems_to(&mut self, dir: PathBuf) {
        let (p, fonts, name) = (self.doc.project.clone(), self.fonts.clone(), self.version_name());
        self.start_job("Rendering stems", move |progress, cancel| {
            let mut n = 0;
            for (i, t) in p.tracks.iter().enumerate() {
                if t.notes.is_empty() {
                    continue;
                }
                let path = dir.join(format!("{name} - {}.wav", dd_gallery::export::safe_name(&t.name)));
                dd_seq::render::render_wav(&p, &fonts, Some(i), &path, progress, cancel)?;
                n += 1;
            }
            Ok(format!("Exported {n} stems to {}", dir.display()))
        });
    }

    /// Export the gallery for a video editor: the soundtrack, the timeline of photos,
    /// the markers, and the piece as a .kibble, in a folder chosen.
    pub(crate) fn export_editor(&mut self, editor: Editor) {
        let title = format!("Choose a folder for the {} export", editor.label());
        self.ask(Want::Editor(editor), Kind::Folder, rfd::AsyncFileDialog::new().set_title(title));
    }

    pub(crate) fn export_editor_to(&mut self, editor: Editor, dir: PathBuf) {
        let (doc, fonts, stems, name) = (self.doc.clone(), self.fonts.clone(), self.settings.stems_with_gallery, self.version_name());
        self.start_job(&format!("Exporting for {}", editor.label()), move |progress, cancel| {
            let out = dd_gallery::export::export_for(editor, &doc, &fonts, &dir, &name, stems, progress, cancel)?;
            let kibble = out.kibble.file_name().unwrap_or_default().to_string_lossy().into_owned();
            Ok(match (out.timeline, editor) {
                (Some(t), Editor::FinalCut) => {
                    format!("Exported {} with the soundtrack and {kibble} — in Final Cut Pro: File › Import › XML", t.display())
                }
                (Some(t), Editor::Resolve) => {
                    format!("Exported {} with the soundtrack and {kibble} — in Resolve: File › Import › Timeline", t.display())
                }
                (None, _) => format!("Exported the soundtrack and {kibble} to {} (choose a photo folder for a timeline)", dir.display()),
            })
        });
    }

    /// Export the gallery as a video of `size` (kept as the gallery's choice, unless it
    /// is a quick preview).
    pub(crate) fn export_video(&mut self, size: dd_gallery::slideshow::VideoSize) {
        let preview = size == dd_gallery::slideshow::VideoSize::Preview;
        if !preview {
            self.doc.gallery.video = size;
        }
        self.video_size = size;
        if self.doc.gallery.folder.is_none() {
            self.status = "Choose a photo folder on the Gallery tab first: the video shows its photos".into();
            return;
        }
        if dd_gallery::video::ffmpeg().is_none() {
            self.status =
                "Video export needs ffmpeg (macOS: brew install ffmpeg; Windows: ffmpeg.exe beside Kibble-481 or on the PATH)".into();
            return;
        }
        let d = rfd::AsyncFileDialog::new().add_filter("MPEG-4 video", &["mp4"]).add_filter("QuickTime movie", &["mov"]).set_file_name(
            format!(
                "{}{}{}.mp4",
                self.version_name(),
                if self.doc.gallery.format == dd_gallery::slideshow::Format::Short { " short" } else { "" },
                if preview { " preview" } else { "" }
            ),
        );
        self.ask(Want::Video, Kind::Save, d);
    }

    pub(crate) fn export_video_to(&mut self, path: PathBuf) {
        let path = match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase) {
            Some(e) if e == "mp4" || e == "mov" => path,
            _ => path.with_extension("mp4"),
        };
        let (mut doc, fonts) = (self.doc.clone(), self.fonts.clone());
        doc.gallery.video = self.video_size;
        let short = if doc.gallery.format == dd_gallery::slideshow::Format::Short { " short" } else { "" };
        let what = if self.video_size == dd_gallery::slideshow::VideoSize::Preview {
            format!("Rendering a quick{short} preview")
        } else if short.is_empty() {
            "Rendering the video".to_string()
        } else {
            "Rendering the short".to_string()
        };
        let what = what.as_str();
        self.start_job(what, move |progress, cancel| {
            let made = dd_gallery::video::export_video(&doc, &fonts, &path, progress, cancel)?;
            // the piece as it made this video, beside it, to come back to
            let kibble = path.with_extension(EXTENSION);
            doc.save(&kibble, &fonts)?;
            let unread = match made.unread.len() {
                0 => String::new(),
                n => format!(" ({n} photos couldn't be read and show as black)"),
            };
            Ok(format!(
                "Exported {}: {}×{}, {} fps, {} frames ({}){unread}; with {}",
                path.display(),
                made.dims.0,
                made.dims.1,
                made.fps,
                made.frames,
                dd_gallery::slideshow::timecode(made.secs),
                kibble.file_name().unwrap_or_default().to_string_lossy()
            ))
        });
    }

    /// Open the pane to reorder the gallery's photos by hand.
    pub(crate) fn open_reorder(&mut self, ctx: &egui::Context) {
        let g = &self.doc.gallery;
        let Some(folder) = &g.folder else { return };
        let base = if g.order == dd_gallery::resolve::PhotoOrder::Custom { dd_gallery::resolve::PhotoOrder::Name } else { g.order };
        match (g.photos(), dd_gallery::resolve::photos(folder, base)) {
            (Ok(now), Ok(listed)) if !listed.is_empty() => {
                // those left out, in the order they were left out
                let mut left_out: Vec<_> = listed.iter().filter(|p| g.is_left_out(p)).cloned().collect();
                let rank = |p: &std::path::Path| {
                    let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    g.left_out.iter().position(|l| *l == n)
                };
                left_out.sort_by_key(|p| rank(p));
                let rows = crate::reorder::Rows { timeline: now, left_out };
                let (project, gallery) = (self.doc.project.clone(), g.clone());
                self.reorder = Some(crate::reorder::Reorder::new(ctx, rows, folder.clone(), base, listed, project, gallery));
            }
            (Err(e), _) | (_, Err(e)) => self.status = e,
            _ => self.status = "No photos in the folder".into(),
        }
    }

    fn start_job(&mut self, label: &str, f: impl FnOnce(&AtomicU32, &AtomicBool) -> Result<String, String> + Send + 'static) {
        if self.job.is_some() {
            return;
        }
        let progress = Arc::new(AtomicU32::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let (p2, c2) = (progress.clone(), cancel.clone());
        let handle = std::thread::spawn(move || f(&p2, &c2));
        self.job =
            Some(Job { label: label.into(), handle: Some(handle), progress, cancel, started: std::time::Instant::now(), total: None });
    }

    fn poll_job(&mut self) {
        let Some(job) = &mut self.job else { return };
        if job.handle.as_ref().is_some_and(|h| h.is_finished()) {
            let r = job.handle.take().map(|h| h.join().unwrap_or(Err("the export stopped unexpectedly".into())));
            let took = clock(job.started.elapsed().as_secs_f64());
            self.status = match r {
                Some(Ok(s)) => format!("{s} (took {took})"),
                Some(Err(e)) => format!("Export failed after {took}: {e}"),
                None => String::new(),
            };
            self.job = None;
        }
    }

    // ------------------------------------------------------------ keyboard

    fn keyboard(&mut self, ctx: &egui::Context) {
        let typing = ctx.memory(|m| m.focused().is_some());
        let events = ctx.input(|i| i.events.clone());
        let cmd = egui::Modifiers::COMMAND;
        // on macOS the menu bar's File menu has these keys
        if !self.native_menu() {
            if ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::S)) {
                self.save(true);
            } else if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::S)) {
                self.save(false);
            }
            if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::O)) {
                self.open();
            }
        }
        if typing {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::Z)) {
            self.redo();
        } else if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Z)) {
            self.undo();
        }
        for e in events {
            let egui::Event::Key { key, pressed, repeat, modifiers, .. } = e else { continue };
            if repeat || modifiers.command || modifiers.ctrl {
                continue;
            }
            match key {
                egui::Key::Space if pressed => self.toggle_play(),
                egui::Key::R if pressed && modifiers.shift => self.toggle_record(),
                egui::Key::Enter if pressed => self.stop(),
                egui::Key::OpenBracket if pressed => self.skip_section(false),
                egui::Key::CloseBracket if pressed => self.skip_section(true),
                _ => {}
            }
            if !self.settings.qwerty || modifiers.shift {
                continue;
            }
            match key {
                egui::Key::Z if pressed => self.octave = (self.octave - 1).max(0),
                egui::Key::X if pressed => self.octave = (self.octave + 1).min(8),
                egui::Key::C if pressed => self.key_vel = self.key_vel.saturating_sub(16).max(16),
                egui::Key::V if pressed => self.key_vel = (self.key_vel + 16).min(127),
                _ => {}
            }
            if let Some(off) = qwerty_key(key) {
                if pressed {
                    let k = (self.octave * 12 + off).clamp(0, 127) as u8;
                    if !self.qwerty_down.iter().any(|(q, _)| *q == key) {
                        self.qwerty_down.push((key, k));
                        self.play_live(Msg::On(k, self.key_vel));
                    }
                } else if let Some(i) = self.qwerty_down.iter().position(|(q, _)| *q == key) {
                    let (_, k) = self.qwerty_down.remove(i);
                    self.play_live(Msg::Off(k));
                }
            }
        }
    }

    /// Whether the macOS menu bar is up (and has the File menu's keys).
    fn native_menu(&self) -> bool {
        #[cfg(target_os = "macos")]
        return self.menu.is_some();
        #[cfg(not(target_os = "macos"))]
        false
    }

    /// Do what was chosen in the macOS menu bar, and keep its recent files current.
    #[cfg(target_os = "macos")]
    fn menu_actions(&mut self) {
        use crate::menu::Action;
        let Some(menu) = &mut self.menu else { return };
        menu.set_recent(&self.recent);
        for action in menu.take() {
            match action {
                Action::About => self.about.open = true,
                Action::Preferences => self.prefs.open = true,
                Action::Guide => self.guide.open = true,
                Action::NewPiece(sections) => self.new_piece(sections),
                Action::NewEmpty => self.new_doc(),
                Action::Open => self.open(),
                Action::OpenRecent(n) => {
                    if let Some(p) = self.recent.get(n).cloned() {
                        self.open_path(p);
                    }
                }
                Action::AddMidi => self.merge_midi(),
                Action::Photos => self.choose_photos(),
                Action::Save => self.save(false),
                Action::SaveAs => self.save(true),
                Action::ExportMidi => self.save_midi(),
                Action::ExportCues => self.save_cues(),
                Action::ExportWav => self.export_wav(),
                Action::ExportStems => self.export_stems(),
                Action::ExportFinalCut => self.export_editor(Editor::FinalCut),
                Action::ExportResolve => self.export_editor(Editor::Resolve),
                Action::ExportVideo(size) => self.export_video(size),
            }
        }
    }

    // ------------------------------------------------------------ layout

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(WORDMARK).font(t.label(14.0)).color(t.accent))
                .on_hover_text("Neon-noir synthesiser and sequencer");
            ui.add_space(8.0);
            ui.menu_button("File", |ui| {
                if ui.button("New composed piece  🎲").on_hover_text("New notes and new sections").clicked() {
                    self.new_piece(true);
                    ui.close();
                }
                if ui.button("New notes, same sections").clicked() {
                    self.new_piece(false);
                    ui.close();
                }
                if ui.button("New, empty").clicked() {
                    self.new_doc();
                    ui.close();
                }
                ui.separator();
                if ui.button("Open…  ⌘O").on_hover_text("A Kibble-481 project, or any MIDI file").clicked() {
                    ui.close();
                    self.open();
                }
                if !self.recent.is_empty() {
                    ui.menu_button("Open recent", |ui| {
                        for p in self.recent.clone() {
                            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                            if ui.button(name).on_hover_text(p.display().to_string()).clicked() {
                                self.open_path(p);
                                ui.close();
                            }
                        }
                    });
                }
                if ui.button("Add tracks from a MIDI file…").on_hover_text("From Ambient MIDI Generator, a DAW, anything").clicked() {
                    ui.close();
                    self.merge_midi();
                }
                ui.separator();
                if ui.button("Save  ⌘S").clicked() {
                    ui.close();
                    self.save(false);
                }
                if ui.button("Save as…  ⇧⌘S").clicked() {
                    ui.close();
                    self.save(true);
                }
                // macOS has these in the Kibble-481 menu
                if !cfg!(target_os = "macos") {
                    ui.separator();
                    if ui.button("Preferences…").clicked() {
                        ui.close();
                        self.prefs.open = true;
                    }
                    if ui.button(format!("About {}", crate::theme::APP_NAME)).clicked() {
                        ui.close();
                        self.about.open = true;
                    }
                    if ui.button(format!("{} Guide", crate::theme::APP_NAME)).clicked() {
                        ui.close();
                        self.guide.open = true;
                    }
                }
            });
            if ui
                .button(egui::RichText::new("🎲 New piece").color(t.accent))
                .on_hover_text(
                    "Compose a new piece: new notes (a new seed, key and mode) and a new arrangement of sections, at this tempo and length. Undo brings the last one back.",
                )
                .clicked()
            {
                self.new_piece(true);
            }
            if ui
                .button("New notes")
                .on_hover_text("New notes (a new seed, key and mode) to the sections as they are. Undo brings the last ones back.")
                .clicked()
            {
                self.new_piece(false);
            }
            ui.menu_button("Export", |ui| {
                if ui.button("MIDI file…").on_hover_text("Standard MIDI, a track per track, for any DAW or notation app").clicked() {
                    ui.close();
                    self.save_midi();
                }
                if ui
                    .button("Cue list (CSV)…")
                    .on_hover_text("The gallery's image changes as a spreadsheet of times: saved only when asked for")
                    .clicked()
                {
                    ui.close();
                    self.save_cues();
                }
                if ui.button("Soundtrack (WAV)…").on_hover_text("The mix, 24-bit 48 kHz, with its reverb tail").clicked() {
                    ui.close();
                    self.export_wav();
                }
                if ui
                    .button("Stems (WAV per track)…")
                    .on_hover_text("Each track alone with its reverb and echo, for mixing in Fairlight")
                    .clicked()
                {
                    ui.close();
                    self.export_stems();
                }
                ui.separator();
                for editor in Editor::ALL {
                    if ui.button(format!("Gallery for {}…", editor.label())).on_hover_text(editor.help()).clicked() {
                        ui.close();
                        self.export_editor(editor);
                    }
                }
                for size in dd_gallery::slideshow::VideoSize::ALL {
                    let (w, h) = size.dims_for(self.doc.gallery.format);
                    if ui
                        .button(format!("Gallery as {} video…", size.label()))
                        .on_hover_text(if size == dd_gallery::slideshow::VideoSize::Preview {
                            format!("A quick look at the timing: {w}×{h}, rendered fast, with the full-quality soundtrack (needs ffmpeg)")
                        } else {
                            format!("Your photos over the soundtrack with the gallery's transition, {w}×{h} H.264 at its frame rate (needs ffmpeg)")
                        })
                        .clicked()
                    {
                        ui.close();
                        self.export_video(size);
                    }
                }
            });
            ui.add_space(8.0);
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("↶")).on_hover_text("Undo (⌘Z)").clicked() {
                self.undo();
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("↷")).on_hover_text("Redo (⇧⌘Z)").clicked() {
                self.redo();
            }
            ui.add_space(8.0);
            ui.add(egui::TextEdit::singleline(&mut self.doc.project.title).desired_width(200.0).font(t.semibold(13.0)))
                .on_hover_text("The title: used for exported file names");
            if self.dirty() {
                ui.label(egui::RichText::new("●").color(t.text_dim)).on_hover_text("Unsaved changes");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                if let Some(crate::update::UpdateStatus::Available { version, url }) = &self.update {
                    let resp = ui
                        .add(egui::Button::new(egui::RichText::new(format!("⬆ {version}")).color(Tokens::get(ui.ctx()).accent)).small())
                        .on_hover_text(format!(
                            "Version {version} is available (you have {}). Click to download.",
                            crate::update::VERSION
                        ));
                    if resp.clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                }
                let resp = widgets::icon_button(ui, Icon::Palette, false, &format!("Colour palette: {}", self.palette.label()));
                egui::Popup::menu(&resp).show(|ui| {
                    ui.set_min_width(250.0);
                    for p in Palette::ALL {
                        if widgets::palette_row(ui, p, p == self.palette).clicked() {
                            self.palette = p;
                            crate::theme::set_palette(ui.ctx(), p);
                            ui.close();
                        }
                    }
                });
                if let Some(job) = &mut self.job {
                    if ui.button("Cancel").clicked() {
                        job.cancel.store(true, Ordering::Relaxed);
                    }
                    let f = job.progress.load(Ordering::Relaxed) as f32 / 1000.0;
                    // the time so far and an estimate of what's left (rough: the progress so far, stretched)
                    let (elapsed, left) = job.timing();
                    let timing = match left {
                        Some(l) => format!("{} so far · about {} left", clock(elapsed), clock(l)),
                        None => format!("{} so far · estimating…", clock(elapsed)),
                    };
                    ui.label(egui::RichText::new(timing).font(t.font(11.0)).color(t.text_dim)).on_hover_text(
                        "The time the export has taken so far, and roughly how long it has left (worked out from how far it has got, so it settles as it goes)",
                    );
                    ui.add(egui::ProgressBar::new(f).desired_width(180.0).text(job.label.clone()));
                } else if !self.status.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(&self.status).color(t.text_dim).font(t.font(11.5))).truncate());
                }
            });
        });
    }
}

/// The time over which a project is written.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shape {
    bpm: f64,
    meter: (u32, u32),
    bars: u32,
    /// The sections' parts and lengths.
    plan: Vec<(Option<dd_seq::project::Part>, u32)>,
    recipe: Option<Recipe>,
    /// Composed and not edited, as of the last frame.
    untouched: bool,
}

impl Shape {
    fn of(p: &Project) -> Shape {
        Shape {
            bpm: p.bpm,
            meter: p.meter,
            bars: p.length_bars,
            plan: p.arrangement().into_iter().map(|b| (b.part, b.bars)).collect(),
            recipe: p.recipe,
            untouched: p.untouched(),
        }
    }

    fn same(&self, o: &Shape) -> bool {
        (self.bpm, self.meter, self.bars, &self.plan, self.recipe) == (o.bpm, o.meter, o.bars, &o.plan, o.recipe)
    }
}

pub(crate) fn entropy() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
}

/// Where each of the `new` tracks was among the `old`, if it was there: one unchanged is
/// found wherever it has moved to, and one edited is known by its place (as long as none
/// were added or removed), or else by its name and sound.
fn match_tracks(old: &[Track], new: &[Track]) -> Vec<Option<usize>> {
    let sound = |a: &Track, b: &Track| a.name == b.name && a.source == b.source;
    let same = |a: &Track, b: &Track| sound(a, b) && a.notes == b.notes;
    let mut out: Vec<Option<usize>> = vec![None; new.len()];
    let mut used = vec![false; old.len()];
    let mut pass = |find: &dyn Fn(usize, &[bool]) -> Option<usize>| {
        for (i, o) in out.iter_mut().enumerate().filter(|(_, o)| o.is_none()) {
            if let Some(j) = find(i, &used) {
                used[j] = true;
                *o = Some(j);
            }
        }
    };
    let free = |i: usize, used: &[bool]| i < old.len() && !used[i];
    pass(&|i, u| (free(i, u) && same(&old[i], &new[i])).then_some(i));
    pass(&|i, u| (0..old.len()).find(|&j| !u[j] && same(&old[j], &new[i])));
    if old.len() == new.len() {
        pass(&|i, u| free(i, u).then_some(i));
    }
    pass(&|i, u| (0..old.len()).find(|&j| !u[j] && sound(&old[j], &new[i])));
    out
}

/// Whether two projects play the same notes at the same times, at the same bar levels.
fn same_music(a: &Project, b: &Project) -> bool {
    a.bpm == b.bpm
        && a.meter == b.meter
        && a.length_bars == b.length_bars
        && a.tracks.len() == b.tracks.len()
        && a.tracks.iter().zip(&b.tracks).all(|(x, y)| {
            x.notes == y.notes
                && x.density == y.density
                && x.complexity == y.complexity
                && x.variety == y.variety
                && x.variant == y.variant
                && x.ctrls == y.ctrls
                && x.levels == y.levels
                && x.source.is_drums() == y.source.is_drums()
        })
}

impl App {
    /// Ask GitHub for the latest release on a thread; the answer is picked up each frame.
    fn start_update_check(&mut self, ctx: &egui::Context) {
        if matches!(self.update, Some(crate::update::UpdateStatus::Checking)) {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::update::check());
            ctx.request_repaint();
        });
        self.update = Some(crate::update::UpdateStatus::Checking);
        self.update_rx = Some(rx);
    }

    fn poll_update_check(&mut self) {
        if let Some(rx) = &self.update_rx
            && let Ok(status) = rx.try_recv()
        {
            self.update = Some(status);
            self.update_rx = None;
        }
    }
}

/// The settings drawer at its widest, whatever is in it.
const DRAWER_MAX: f32 = 640.0;

impl eframe::App for App {
    fn persist_egui_memory(&self) -> bool {
        self.snapshot.is_none()
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(s) = &mut self.snapshot {
            s.inject(raw);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.snapshot.is_some() {
            return;
        }
        eframe::set_value(storage, KEY_PALETTE, &self.palette.key().to_string());
        self.settings.midi_port = self.midi.port.clone();
        eframe::set_value(storage, KEY_SETTINGS, &self.settings);
        eframe::set_value(storage, KEY_RECENT, &self.recent);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.keyboard(&ctx);
        self.poll_job();
        self.poll_dialog(&ctx);
        // a file opened from the Finder or Explorer (or given at launch)
        for path in crate::opened::take() {
            self.open_path(path);
        }
        self.show_notice(&ctx);
        self.update_meters(&ctx);
        self.keep_sel_on_music();
        if self.recording() && !self.playing() && self.position() > 0.0 {
            // the take ran into the end
            self.stop_recording();
        }
        let title = match &self.path {
            Some(p) => format!("{} — {APP_NAME}", p.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()),
            None => format!("{} — {APP_NAME}", self.doc.project.title),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        let tokens = Tokens::get(&ctx);
        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("transport").resizable(false).exact_size(44.0).show(ui, |ui| self.transport(ui));
        // the settings run the full height, beside the keys and the mixer as well
        // the settings, a drawer sliding in and out from the right (dragged narrower than
        // it goes, it closes), with its handle on its inner edge
        let mut open = self.settings.drawer_open;
        egui::Panel::right("inspector")
            .frame(egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin::symmetric(0, 4)))
            .resizable(true)
            .default_size(380.0)
            .size_range(330.0..=DRAWER_MAX)
            .show_collapsible(ui, &mut open, |ui| crate::widgets::within(ui, DRAWER_MAX, |ui| self.inspector(ui)));
        egui::Panel::right("drawer-handle")
            .frame(egui::Frame::new().fill(tokens.chrome))
            .resizable(false)
            .show_separator_line(false)
            .exact_size(crate::widgets::DRAWER_HANDLE_W)
            .show(ui, |ui| {
                if crate::widgets::drawer_handle(ui, open).clicked() {
                    open = !open;
                }
            });
        self.settings.drawer_open = open;
        if self.settings.show_keys {
            egui::Panel::bottom("keys").resizable(false).exact_size(96.0).show(ui, |ui| self.performance(ui));
        }
        if self.settings.show_mixer {
            egui::Panel::bottom("mixer").resizable(false).show(ui, |ui| self.mixer(ui));
        }
        egui::Panel::left("tracks")
            .frame(egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin::symmetric(6, 6)))
            .resizable(true)
            .default_size(300.0)
            .size_range(260.0..=460.0)
            .show(ui, |ui| self.tracks_panel(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).fill(tokens.canvas).inner_margin(0.0))
            .show(ui, |ui| self.roll_ui(ui));
        self.poll_update_check();
        #[cfg(target_os = "macos")]
        self.menu_actions();
        self.about.show(&ctx, &self.update, &mut self.settings.check_updates, &self.fonts);
        self.prefs.show(&ctx, &mut self.settings);
        self.guide.show(&ctx);
        if let Some(r) = &mut self.reorder
            && let Some(done) = r.show(&ctx)
        {
            if let crate::reorder::Outcome::Save { order, left_out, format, crops } = done {
                let names = |v: &[std::path::PathBuf]| -> Vec<String> {
                    v.iter().filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).collect()
                };
                let g = &mut self.doc.gallery;
                g.arranged = names(&order);
                g.left_out = names(&left_out);
                g.order = dd_gallery::resolve::PhotoOrder::Custom;
                g.format = format;
                g.crops = crops;
                let short =
                    if format == dd_gallery::slideshow::Format::Short { "; videos export as a short (9:16), with your crops" } else { "" };
                self.status = match left_out.len() {
                    0 => format!("The gallery's {} photos are in your order now{short}", order.len()),
                    k => format!("The gallery's {} photos are in your order now, {k} left out{short}", order.len()),
                };
            }
            self.reorder = None;
        }
        if std::mem::take(&mut self.about.check_requested) {
            self.start_update_check(&ctx);
        }

        let pointer_down = ctx.input(|i| i.pointer.any_down());
        self.sel = self.sel.min(self.doc.project.tracks.len().saturating_sub(1));
        self.sync_engine(pointer_down);
        // after the sync, so the preview plays on the new sound
        if let Some((track, notes)) = self.audition.take() {
            self.send(Cmd::Audition(track, notes));
        }
        self.follow_shape(pointer_down);
        self.track_undo(pointer_down);
        if let Some(s) = &mut self.snapshot {
            s.tick(&ctx);
        }
        // (the mixer's meters ask for frames themselves while they move: an open mixer
        // over silence lets the app idle)
        if self.playing() || self.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        // the output pauses when it has been silent a while, so the Mac may sleep
        if let Some(after) = self.audio.as_ref().and_then(|a| a.tick(self.settings.sleep_priority)) {
            ctx.request_repaint_after(after);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_seq::compose::Style;

    /// Removing, moving, adding and editing tracks leaves the others where they were.
    #[test]
    fn tracks_are_matched_across_an_edit() {
        let old = dd_seq::demo::rain_on_neon().tracks;
        let n = old.len();
        let all: Vec<Option<usize>> = (0..n).map(Some).collect();
        assert_eq!(match_tracks(&old, &old), all);
        let mut gone = old.clone();
        gone.remove(1);
        assert_eq!(match_tracks(&old, &gone), (0..n).filter(|i| *i != 1).map(Some).collect::<Vec<_>>());
        let mut moved = old.clone();
        moved.swap(0, 2);
        let mut want = all.clone();
        want.swap(0, 2);
        assert_eq!(match_tracks(&old, &moved), want);
        let mut edited = old.clone();
        edited[1].notes.clear();
        edited[1].name = "Other".into();
        assert_eq!(match_tracks(&old, &edited), all);
        // a copy is new; the one copied stays
        let mut twice = old.clone();
        twice.insert(1, old[0].clone());
        let m = match_tracks(&old, &twice);
        assert_eq!((m[0], m[1], m[2]), (Some(0), None, Some(1)));
    }

    /// Mashups save side by side: a second with the same title is numbered, a third
    /// another, and saving one that is there already adds nothing.
    #[test]
    fn the_mashup_switch_follows_undo() {
        let mut m = MashupPick { on: true, pick: vec![Style::Tarn, Style::Canopy, Style::Noir] };
        // back to a piece in one style: the switch off, nothing picked
        m.follow(Some(&Recipe { style: Style::Nocturne, ..Recipe::default() }));
        assert!(!m.on && m.pick.is_empty());
        // back to a mashup: on, its styles picked, the lead first
        m.follow(Some(&Recipe { style: Style::Tarn, with: [Some(Style::DeepField), None], ..Recipe::default() }));
        assert!(m.on);
        assert_eq!(m.pick, [Style::Tarn, Style::DeepField]);
        m.follow(None);
        assert!(!m.on);
    }

    #[test]
    fn many_mashups_save_side_by_side() {
        let mut saved = Vec::new();
        let r = |seed: u64| Recipe { seed, style: Style::Tarn, with: [Some(Style::DeepField), None], ..Recipe::default() };
        assert_eq!(save_mashup(&mut saved, "Faded Pines", r(1), 54.0, (4, 4), 40), Ok("Faded Pines".into()));
        assert_eq!(save_mashup(&mut saved, "Faded Pines", r(2), 54.0, (4, 4), 40), Ok("Faded Pines 2".into()));
        assert_eq!(save_mashup(&mut saved, "Faded Pines", r(3), 54.0, (4, 4), 40), Ok("Faded Pines 3".into()));
        assert_eq!(save_mashup(&mut saved, "Other", r(2), 54.0, (4, 4), 40), Err("Faded Pines 2".into()));
        // the same recipe at another length is another mashup
        assert_eq!(save_mashup(&mut saved, "", r(2), 54.0, (4, 4), 80), Ok("Mashup".into()));
        assert_eq!(saved.len(), 4);
    }
}
