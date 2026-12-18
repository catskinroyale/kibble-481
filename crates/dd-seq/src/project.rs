//! A project: tracks of notes and controller moves on a beat grid at one tempo, the
//! score's sections, and the mix (each track's channel strip and the shared effects).

pub use dd_dsp::effects::{HIGH_CUT_OFF, LOW_CUT_OFF};
use dd_dsp::fx::Fx;
use dd_dsp::patch::Patch;
use dd_dsp::sampler::KitKind;
use serde::{Deserialize, Serialize};

/// Ticks per quarter note.
pub const PPQ: u32 = 960;
/// Seconds of reverb tail after the last bar.
pub const TAIL_SECS: f64 = 4.0;
pub const SILENT_DB: f32 = -60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub start: u32,
    pub len: u32,
    pub key: u8,
    pub vel: u8,
}

impl Note {
    pub fn end(&self) -> u32 {
        self.start + self.len
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CtrlKind {
    /// A MIDI controller number: 1 modulation, 7 volume, 11 expression, 64 sustain, 74 brightness.
    Cc(u8),
    /// -8192..=8191.
    Bend,
    /// Channel pressure (aftertouch), 0..=127.
    Pressure,
}

impl CtrlKind {
    pub fn label(self) -> String {
        match self {
            CtrlKind::Cc(1) => "Mod wheel".into(),
            CtrlKind::Cc(7) => "Volume".into(),
            CtrlKind::Cc(11) => "Expression".into(),
            CtrlKind::Cc(64) => "Sustain".into(),
            CtrlKind::Cc(74) => "Brightness".into(),
            CtrlKind::Cc(n) => format!("CC {n}"),
            CtrlKind::Bend => "Pitch bend".into(),
            CtrlKind::Pressure => "Touch".into(),
        }
    }

    /// The value when nothing has moved it.
    pub fn rest(self) -> i16 {
        match self {
            CtrlKind::Cc(7) => 100,
            CtrlKind::Cc(11) => 127,
            CtrlKind::Cc(74) => 64,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ctrl {
    pub tick: u32,
    pub kind: CtrlKind,
    pub value: i16,
}

/// What plays a track. (One per track, so the patch isn't boxed.)
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source {
    Synth(Patch),
    /// A preset of a loaded SoundFont, by the font's file name. Bank 128 is the drum bank.
    SoundFont {
        font: String,
        bank: u16,
        program: u8,
        name: String,
    },
    Kit(KitKind),
}

impl Source {
    pub fn label(&self) -> String {
        match self {
            Source::Synth(p) => p.name.clone(),
            Source::SoundFont { name, .. } => name.clone(),
            Source::Kit(k) => k.label().into(),
        }
    }

    pub fn is_drums(&self) -> bool {
        matches!(self, Source::Kit(KitKind::Drums) | Source::SoundFont { bank: 128, .. })
    }
}

/// A track's mixer channel.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Strip {
    /// Fader in dB; SILENT_DB is off.
    pub gain_db: f32,
    /// -1 = left, 1 = right.
    pub pan: f32,
    /// Stereo width: 0 = mono, 1 = as played, 2 = wider.
    pub width: f32,
    /// Reverb send, 0..1.
    pub reverb: f32,
    /// Echo send, 0..1.
    pub echo: f32,
    /// Play through the string-machine ensemble chorus.
    pub ensemble: bool,
    pub mute: bool,
    pub solo: bool,
    /// Low cut (high-pass) in Hz, 12 dB/octave; `LOW_CUT_OFF` (20) is off.
    pub low_cut: f32,
    /// High cut (low-pass) in Hz, 12 dB/octave; `HIGH_CUT_OFF` (20 kHz) is off.
    pub high_cut: f32,
    /// The compressor, after the cuts and before the fader (D60).
    #[serde(skip_serializing_if = "Comp::is_unused")]
    pub comp: Comp,
}

/// A track's compressor settings (D60). Off until turned on; it then starts from its
/// role's settings ([`Comp::for_role`]). It never takes off more than
/// [`dd_dsp::effects::MAX_REDUCTION_DB`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Comp {
    pub on: bool,
    pub threshold_db: f32,
    /// n:1.
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
}

impl Default for Comp {
    fn default() -> Self {
        Comp { on: false, threshold_db: -18.0, ratio: 2.0, attack_ms: 20.0, release_ms: 150.0, makeup_db: 0.0 }
    }
}

impl Comp {
    pub const THRESHOLD: (f32, f32) = (-48.0, 0.0);
    pub const RATIO: (f32, f32) = (1.0, 10.0);
    pub const ATTACK: (f32, f32) = (1.0, 100.0);
    pub const RELEASE: (f32, f32) = (20.0, 1000.0);
    pub const MAKEUP: (f32, f32) = (0.0, 12.0);

    /// Where a track's compressor starts, by what it plays: the lead (the voice of the
    /// piece) 3:1, 15 ms, 100 ms; bass 4:1; drums 4:1 with a slow attack (25 ms) so
    /// the hits keep their front; everything else a gentle 2:1. Each aims at 3 to 6 dB
    /// off on the loudest notes at a track's usual level.
    pub fn for_role(role: Option<crate::palette::Role>, drums: bool) -> Comp {
        use crate::palette::Role;
        let c = Comp { on: true, ..Comp::default() };
        match role {
            _ if drums => Comp { threshold_db: -20.0, ratio: 4.0, attack_ms: 25.0, release_ms: 100.0, ..c },
            Some(Role::Drums) => Comp { threshold_db: -20.0, ratio: 4.0, attack_ms: 25.0, release_ms: 100.0, ..c },
            Some(Role::Bass) => Comp { threshold_db: -20.0, ratio: 4.0, attack_ms: 15.0, release_ms: 120.0, ..c },
            Some(Role::Lead | Role::Answer) => Comp { threshold_db: -20.0, ratio: 3.0, attack_ms: 15.0, release_ms: 100.0, ..c },
            _ => c,
        }
    }

    /// Off and never changed: not worth writing in a file.
    pub fn is_unused(&self) -> bool {
        *self == Comp::default()
    }
}

impl Default for Strip {
    fn default() -> Self {
        Strip {
            gain_db: 0.0,
            pan: 0.0,
            width: 1.0,
            reverb: 0.35,
            echo: 0.0,
            ensemble: false,
            mute: false,
            solo: false,
            low_cut: LOW_CUT_OFF,
            high_cut: HIGH_CUT_OFF,
            comp: Comp::default(),
        }
    }
}

impl Strip {
    pub fn gain(&self) -> f32 {
        db_gain(self.gain_db)
    }
}

pub fn db_gain(db: f32) -> f32 {
    if db <= SILENT_DB { 0.0 } else { 10f32.powf(db / 20.0) }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Track {
    pub name: String,
    pub color: [u8; 3],
    pub source: Source,
    pub notes: Vec<Note>,
    pub ctrls: Vec<Ctrl>,
    pub strip: Strip,
    /// The part it plays (brass, pad, bass…), which decides the alternatives offered.
    pub role: Option<crate::palette::Role>,
    /// Its volume set bar by bar, on top of the fader (see `Level`).
    pub levels: Vec<Level>,
    /// Added from the track list rather than written with the piece: a new piece
    /// writes it again for its role, beside the piece's own.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub added: bool,
    /// How many of its notes it plays, 0..1: fewer below 0.5, more above (D31,
    /// `shape`). Its notes stay as written.
    #[serde(default = "crate::shape::neutral", skip_serializing_if = "crate::shape::is_neutral")]
    pub density: f32,
    /// How many notes of each chord and arpeggio it plays, 0..1: fewer below 0.5,
    /// octaves added above.
    #[serde(default = "crate::shape::neutral", skip_serializing_if = "crate::shape::is_neutral")]
    pub complexity: f32,
    /// How much its notes themselves change, 0..1: as written at 0, more and more of
    /// them other notes, ornamented, re-voiced or broken into figures above (D66,
    /// `variety`). Its notes stay as written.
    #[serde(default, skip_serializing_if = "crate::variety::is_none")]
    pub variety: f32,
    /// Which variations its variety plays: another number varies it another way.
    #[serde(default, skip_serializing_if = "crate::variety::is_zero")]
    pub variant: u32,
    /// The Pachinko unit and side its notes go through, which decides which play (D32).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<crate::pachinko::Route>,
    /// A bed of background ambience (D36, `ambience`): one field sound under the music,
    /// shown apart from the tracks with a switch and a level, not as a part.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ambience: bool,
}

/// A track's volume from the start of a bar (from 0): 100 is as the fader has it, 0 is
/// silent, 127 about 4 dB louder. Between two bars that have one, the volume ramps from
/// one to the next; before the first it is the first, after the last it stays the last.
/// So a bar that has none, a new one included, follows the bars either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub bar: u32,
    pub value: u8,
}

/// The value 100 means "as the fader has it".
pub const LEVEL_UNITY: u8 = 100;

/// The gain of a level value: (value / 100)², like a MIDI volume controller.
pub fn level_gain(value: f32) -> f32 {
    let x = value.max(0.0) / LEVEL_UNITY as f32;
    x * x
}

/// The level value at a position in bars (fractional), from points sorted by bar.
pub fn level_at(levels: &[Level], bar: f64) -> f32 {
    let Some(first) = levels.first() else { return LEVEL_UNITY as f32 };
    if bar <= first.bar as f64 {
        return first.value as f32;
    }
    for w in levels.windows(2) {
        let (a, b) = (w[0], w[1]);
        if bar < b.bar as f64 {
            let t = (bar - a.bar as f64) / (b.bar - a.bar).max(1) as f64;
            return a.value as f32 + (b.value as f32 - a.value as f32) * t as f32;
        }
    }
    levels.last().map_or(LEVEL_UNITY as f32, |l| l.value as f32)
}

/// Set a bar's level, keeping the points sorted and one per bar.
pub fn set_level(levels: &mut Vec<Level>, bar: u32, value: u8) {
    match levels.binary_search_by_key(&bar, |l| l.bar) {
        Ok(i) => levels[i].value = value,
        Err(i) => levels.insert(i, Level { bar, value }),
    }
}

impl Default for Track {
    fn default() -> Self {
        Track {
            name: "Track".into(),
            color: NEON[0],
            source: Source::Synth(Patch::default()),
            notes: Vec::new(),
            ctrls: Vec::new(),
            strip: Strip::default(),
            role: None,
            levels: Vec::new(),
            added: false,
            density: crate::shape::NEUTRAL,
            complexity: crate::shape::NEUTRAL,
            variety: 0.0,
            variant: 0,
            route: None,
            ambience: false,
        }
    }
}

/// Track colours: neon signs in the rain.
pub const NEON: [[u8; 3]; 8] = [
    [255, 64, 160],  // magenta
    [0, 220, 255],   // cyan
    [255, 170, 40],  // sodium amber
    [150, 90, 255],  // violet
    [60, 255, 170],  // jade
    [255, 80, 70],   // tail-light red
    [90, 150, 255],  // police blue
    [230, 230, 120], // pale yellow
];

impl Track {
    pub fn new(name: &str, source: Source, index: usize) -> Self {
        Track { name: name.into(), color: NEON[index % NEON.len()], source, ..Track::default() }
    }

    pub fn sort(&mut self) {
        self.notes.sort_by_key(|n| (n.start, n.key));
        self.ctrls.sort_by_key(|c| c.tick);
    }

    /// Put `src`'s notes and controllers from `a` to `b` in place of this track's
    /// (none: leave it empty there). A note held into the span from before is cut where
    /// it begins, unless it is held right through it and `src` holds one right through it
    /// too (the rain, a drone held from the start); the new notes end with the span. A
    /// note of `src`'s held into the span from before it sounds from the span's start
    /// (a chord held eight bars by a slow style may begin before the span and be all it
    /// plays there), unless this track keeps one of that key held right through.
    pub fn replace_span(&mut self, a: u32, b: u32, src: Option<&Track>) {
        // a note struck in the span and held on past its end (a drone from the intro)
        // keeps sounding after it: what follows the span is left as it was
        let tails: Vec<Note> = self
            .notes
            .iter()
            .filter(|n| n.start >= a && n.start < b && n.end() > b)
            .map(|n| Note { start: b, len: n.end() - b, ..*n })
            .collect();
        self.notes.retain(|n| n.start < a || n.start >= b);
        let through = src.is_some_and(|s| s.notes.iter().any(|m| m.start < a && m.end() >= b));
        for n in self.notes.iter_mut().filter(|n| n.start < a && n.end() > a) {
            if !(through && n.end() >= b) {
                n.len = a - n.start;
            }
        }
        self.ctrls.retain(|c| c.tick < a || c.tick >= b);
        if let Some(src) = src {
            let held: Vec<u8> = self.notes.iter().filter(|n| n.start < a && n.end() >= b).map(|n| n.key).collect();
            let mut new: Vec<Note> = src
                .notes
                .iter()
                .filter(|n| n.start < b && n.end() > a)
                .filter(|n| n.start >= a || !held.contains(&n.key))
                .map(|n| {
                    let start = n.start.max(a);
                    Note { start, len: n.end().min(b) - start, ..*n }
                })
                .collect();
            // (two held in on one key both start the span: the longer stays)
            new.sort_by_key(|n| (n.start, n.key, std::cmp::Reverse(n.len)));
            new.dedup_by(|x, y| x.start == y.start && x.key == y.key && (x.start == a || y.start == a));
            self.notes.extend(new);
            self.ctrls.extend(src.ctrls.iter().filter(|c| c.tick >= a && c.tick < b).copied());
        }
        // a tail joins a new note of its key still sounding at the span's end, so the
        // drone isn't struck again there
        for tail in tails {
            match self.notes.iter_mut().find(|n| n.key == tail.key && n.start >= a && n.start < b && n.end() == b) {
                Some(n) => n.len = tail.end() - n.start,
                None => self.notes.push(tail),
            }
        }
        self.sort();
    }

    pub fn end(&self) -> u32 {
        let n = self.notes.iter().map(|n| n.end()).max().unwrap_or(0);
        let c = self.ctrls.iter().map(|c| c.tick).max().unwrap_or(0);
        n.max(c)
    }
}

/// The kinds of section the composer writes: rain and a pad alone, the brass and bass
/// coming in, everything with the lead on top, and the answer as it all recedes. A
/// piece can use them in any order, as often as it likes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Part {
    /// Before the piece proper: the drone, a thin pad and the theme's first notes alone.
    Intro,
    Neon,
    Swell,
    NightShift,
    Fade,
}

impl Part {
    pub const ALL: [Part; 5] = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];

    pub fn label(self) -> &'static str {
        match self {
            Part::Intro => "Intro",
            Part::Neon => "Neon",
            Part::Swell => "Swell",
            Part::NightShift => "Night shift",
            Part::Fade => "Fade",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Part::Intro => "An opening: the drone and a thin pad, and the theme's first notes heard alone",
            Part::Neon => "Rain, the pad and the drone, with bells",
            Part::Swell => "The brass and bass come in, and a heartbeat",
            Part::NightShift => "Everything, with the lead melody, plucks and drums",
            Part::Fade => "The brass and bass drop out; the answer plays as it recedes",
        }
    }

    /// The part a section name stands for (also the names older pieces used, and a
    /// part numbered as the sections show it: "Intro 2").
    pub fn from_name(name: &str) -> Option<Part> {
        let n = name.trim().to_lowercase();
        let n = n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end();
        match n {
            "intro" | "opening" | "prelude" => Some(Part::Intro),
            "neon" | "rain" | "streets" | "drizzle" => Some(Part::Neon),
            "swell" | "brass" | "pulse" | "overpass" => Some(Part::Swell),
            "night shift" | "lone lead" | "ascent" | "skyline" => Some(Part::NightShift),
            "fade" | "recede" | "afterglow" | "dawn" => Some(Part::Fade),
            _ => None,
        }
    }
}

/// A named section of the score, starting on a bar (from 0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub bar: u32,
    pub name: String,
    /// What the composer writes in it; none for a plain marker (from a MIDI file).
    #[serde(default)]
    pub part: Option<Part>,
    /// The seed its notes were last written with, when not the piece's (New notes for
    /// this section): written again to a new length, it is written with this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

impl Section {
    pub fn new(bar: u32, part: Part) -> Section {
        Section { bar, name: part.label().into(), part: Some(part), seed: None }
    }

    /// A marker read from a file: a part if its name is one.
    pub fn marker(bar: u32, name: String) -> Section {
        Section { bar, part: Part::from_name(&name), name, seed: None }
    }
}

/// One entry of an arrangement: a section and how many bars it lasts.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub name: String,
    pub part: Option<Part>,
    pub bars: u32,
    /// As [`Section::seed`].
    pub seed: Option<u64>,
}

impl Block {
    /// A new section of a part, with its part's name.
    pub fn new(part: Part, bars: u32) -> Block {
        Block { name: part.label().into(), part: Some(part), bars, seed: None }
    }

    /// The name it was given, if it isn't its part's own (plain or numbered).
    pub fn own_name(&self) -> Option<&str> {
        let n = self.name.trim();
        match self.part {
            _ if n.is_empty() => None,
            Some(p) if Part::from_name(n) == Some(p) && n.to_lowercase().starts_with(&p.label().to_lowercase()) => None,
            _ => Some(n),
        }
    }
}

/// What the sections are called, in order: the name a section was given, else its part
/// and its number among that part's sections (Intro 1, Intro 2), or "(lead-in)" for the
/// unnamed bars before the first.
pub fn block_labels(blocks: &[Block]) -> Vec<String> {
    let mut seen: Vec<(Part, u32)> = Vec::new();
    blocks
        .iter()
        .map(|b| match (b.own_name(), b.part) {
            (Some(n), _) => n.to_string(),
            (None, Some(p)) => {
                let k = match seen.iter_mut().find(|(q, _)| *q == p) {
                    Some((_, k)) => {
                        *k += 1;
                        *k
                    }
                    None => {
                        seen.push((p, 1));
                        1
                    }
                };
                format!("{} {k}", p.label())
            }
            (None, None) => "(lead-in)".into(),
        })
        .collect()
}

/// Share `bars` among sections now `lens` long, in proportion to their lengths, keeping
/// each at least a bar and summing to `bars` exactly (when there are no more sections
/// than bars). Whole sums rarely divide evenly, so it keeps phrases where it can: when
/// every section is a multiple of 4 (or 2) bars it hands out whole 4- (or 2-) bar
/// phrases by largest remainder, and the bars over (fewer than a phrase) go to the last
/// section, to hold the ending longer.
pub fn share_bars(lens: &[u32], bars: u32) -> Vec<u32> {
    let n = lens.len() as u32;
    if n == 0 {
        return Vec::new();
    }
    if bars <= n {
        return (0..n).map(|i| u32::from(i < bars)).collect();
    }
    let lens: Vec<u32> = lens.iter().map(|l| (*l).max(1)).collect();
    let total: u32 = lens.iter().sum();
    let unit = [4u32, 2].into_iter().find(|u| lens.iter().all(|l| l % u == 0) && bars >= u * n).unwrap_or(1);
    let units = bars / unit;
    let quota: Vec<f64> = lens.iter().map(|l| *l as f64 * units as f64 / total as f64).collect();
    let mut got: Vec<u32> = quota.iter().map(|q| (q.floor() as u32).max(1)).collect();
    // the largest remainders (the longer section on a tie) get the units left; when the
    // floor of one at a bar made too many, the smallest remainders give one back
    let rest = |i: usize, got: &[u32]| quota[i] - got[i] as f64;
    while got.iter().sum::<u32>() < units {
        let i = (0..got.len())
            .max_by(|&a, &b| rest(a, &got).total_cmp(&rest(b, &got)).then(lens[a].cmp(&lens[b])).then(b.cmp(&a)))
            .unwrap_or(0);
        got[i] += 1;
    }
    while got.iter().sum::<u32>() > units {
        let Some(i) = (0..got.len()).filter(|&i| got[i] > 1).min_by(|&a, &b| rest(a, &got).total_cmp(&rest(b, &got))) else {
            break;
        };
        got[i] -= 1;
    }
    let mut out: Vec<u32> = got.iter().map(|g| g * unit).collect();
    if let Some(last) = out.last_mut() {
        *last += bars - units * unit;
    }
    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub version: u32,
    pub title: String,
    pub bpm: f64,
    /// Beats per bar, and the beat's note value.
    pub meter: (u32, u32),
    /// The shortest the piece is, in bars; it grows to hold every note.
    pub length_bars: u32,
    pub tracks: Vec<Track>,
    pub sections: Vec<Section>,
    pub fx: Fx,
    pub master_db: f32,
    /// Loop playback between these bars (from 0, end exclusive).
    pub loop_bars: Option<(u32, u32)>,
    /// The composer's recipe, when the piece was composed.
    pub recipe: Option<crate::compose::Recipe>,
    /// The fingerprint of the notes as composed: while it still matches, the piece is
    /// written again to fit a new tempo or length.
    pub composed: u64,
    /// The Pachinko note gates tracks can be routed through (D32).
    #[serde(skip_serializing_if = "crate::pachinko::all_default")]
    pub pachinko: [crate::pachinko::Pachinko; crate::pachinko::UNITS],
}

impl Default for Project {
    fn default() -> Self {
        Project {
            version: 1,
            title: "Untitled".into(),
            bpm: 72.0,
            meter: (4, 4),
            length_bars: 16,
            tracks: Vec::new(),
            sections: Vec::new(),
            fx: noir_fx(),
            master_db: 0.0,
            loop_bars: None,
            recipe: None,
            composed: 0,
            pachinko: Default::default(),
        }
    }
}

/// The house sound: the vast, dark Noir hall, a slow tape echo and a touch of ensemble.
pub fn noir_fx() -> Fx {
    use dd_dsp::fx::{Echo, EchoTime, Space};
    Fx {
        space: Space::Noir,
        size: 0.6,
        tone: 0.45,
        motion: 0.6,
        predelay: 0.15,
        low_cut: 0.55,
        width: 0.75,
        ensemble: 0.45,
        // a little tape wow; more pulls the repeats audibly out of tune
        echo: Echo { time: EchoTime::DottedQuarter, feedback: 0.5, tone: 0.3, ping_pong: true, to_reverb: 0.6, wow: 0.08 },
        ..Fx::default()
    }
}

impl Project {
    pub fn beat_ticks(&self) -> u32 {
        PPQ * 4 / self.meter.1.max(1)
    }

    pub fn bar_ticks(&self) -> u32 {
        self.beat_ticks() * self.meter.0.max(1)
    }

    pub fn secs_per_tick(&self) -> f64 {
        60.0 / self.bpm.max(1.0) / PPQ as f64
    }

    pub fn tick_secs(&self, tick: u32) -> f64 {
        tick as f64 * self.secs_per_tick()
    }

    pub fn secs_tick(&self, secs: f64) -> u32 {
        (secs.max(0.0) / self.secs_per_tick()).round() as u32
    }

    pub fn bar_secs(&self) -> f64 {
        self.tick_secs(self.bar_ticks())
    }

    /// The piece's length in whole bars: at least `length_bars`, and enough to hold
    /// every note.
    pub fn bars(&self) -> u32 {
        let end = self.tracks.iter().map(|t| t.end()).max().unwrap_or(0);
        end.div_ceil(self.bar_ticks()).max(self.length_bars).max(1)
    }

    pub fn end_tick(&self) -> u32 {
        self.bars() * self.bar_ticks()
    }

    /// The music's length in seconds (whole bars), without the tail.
    pub fn music_secs(&self) -> f64 {
        self.tick_secs(self.end_tick())
    }

    /// "bar.beat.tick" (bar and beat from 1).
    pub fn position(&self, tick: u32) -> String {
        let bar = tick / self.bar_ticks();
        let beat = tick % self.bar_ticks() / self.beat_ticks();
        let rest = tick % self.beat_ticks();
        format!("{}.{}.{:03}", bar + 1, beat + 1, rest * 1000 / self.beat_ticks())
    }

    pub fn audible(&self, track: usize) -> bool {
        let any_solo = self.tracks.iter().any(|t| t.strip.solo);
        self.tracks.get(track).is_some_and(|t| !t.strip.mute && (!any_solo || t.strip.solo))
    }

    /// The bars where sections start.
    pub fn section_bars(&self) -> Vec<u32> {
        let mut b: Vec<u32> = self.sections.iter().map(|s| s.bar).collect();
        b.sort_unstable();
        b.dedup();
        b
    }

    /// The sections in order with their lengths: each lasts until the next, the last
    /// until the end. A piece whose first section starts later gets an unnamed
    /// lead-in.
    pub fn arrangement(&self) -> Vec<Block> {
        let mut secs = self.sections.clone();
        secs.sort_by_key(|s| s.bar);
        secs.dedup_by_key(|s| s.bar);
        let end = self.length_bars.max(secs.last().map_or(0, |s| s.bar + 1));
        let mut out = Vec::new();
        if let Some(first) = secs.first()
            && first.bar > 0
        {
            out.push(Block { name: String::new(), part: None, bars: first.bar, seed: None });
        }
        for (i, s) in secs.iter().enumerate() {
            let to = secs.get(i + 1).map_or(end, |n| n.bar);
            out.push(Block { name: s.name.clone(), part: s.part.or_else(|| Part::from_name(&s.name)), bars: to - s.bar, seed: s.seed });
        }
        out
    }

    /// Lay the sections out from an arrangement; the piece becomes as long as they are.
    pub fn set_arrangement(&mut self, blocks: &[Block]) {
        let mut bar = 0;
        self.sections.clear();
        for b in blocks {
            if !b.name.is_empty() || b.part.is_some() {
                self.sections.push(Section { bar, name: b.name.clone(), part: b.part, seed: b.seed });
            }
            bar += b.bars.max(1);
        }
        if bar > 0 {
            self.length_bars = bar;
        }
    }

    /// The arrangement the composer can write: every section a part, from bar 1.
    pub fn plan(&self) -> Option<Vec<(Part, u32)>> {
        if self.sections.is_empty() {
            return None;
        }
        self.arrangement().into_iter().map(|b| b.part.map(|p| (p, b.bars))).collect()
    }

    /// What the sections are called, in order (see [`block_labels`]).
    pub fn section_labels(&self) -> Vec<String> {
        block_labels(&self.arrangement())
    }

    /// Lay out a new arrangement whose blocks came from the old one (as [`rearrange`]),
    /// taking each block's notes and controllers with it as well as its bar levels. A
    /// block made longer plays its notes again from its start to fill the new bars; one
    /// made shorter loses those past its new end; a new one is empty. A note held over a
    /// block's end into the next is held as far into it as before (as long as before,
    /// when the block plays again), and one held to the piece's end is held to the new
    /// end. A note held on out of a block taken out, or out of the bars cut off a block,
    /// isn't lost with it: it sounds from the next block kept (a drone struck in the
    /// intro runs on when the intro is trimmed or taken out).
    ///
    /// [`rearrange`]: Project::rearrange
    pub fn rearrange_with_notes(&mut self, blocks: &[Block], origin: &[Option<usize>]) {
        let old = self.block_ticks();
        if old.is_empty() {
            self.set_arrangement(blocks);
            return;
        }
        let bar_t = self.bar_ticks();
        let old_blocks_end = old.last().map_or(0, |b| b.1);
        let old_end = self.end_tick();
        let mut starts = Vec::with_capacity(blocks.len());
        let mut at = 0;
        for b in blocks {
            starts.push(at * bar_t);
            at += b.bars.max(1);
        }
        let new_blocks_end = at * bar_t;
        // anything past the sections (the piece held on after them) moves with the end
        let new_end = new_blocks_end + old_end.saturating_sub(old_blocks_end);
        // the old blocks the new arrangement keeps, and which one a tick was in
        let kept: Vec<bool> = (0..old.len()).map(|j| origin.contains(&Some(j))).collect();
        let block_of = |tick: u32| old.iter().position(|&(a, b)| tick >= a && tick < b);
        for t in self.tracks.iter_mut() {
            let mut notes = Vec::new();
            let mut ctrls = Vec::new();
            for (i, from) in origin.iter().enumerate() {
                let Some(j) = *from else { continue };
                let Some(&(oa, ob)) = old.get(j) else { continue };
                let (old_len, new_len, na) = (ob - oa, blocks[i].bars.max(1) * bar_t, starts[i]);
                // where a note held over the block's end now ends: to the new end if it
                // was held to the end; the same distance into what follows if the
                // block is no longer than it was; else (the block plays again) as long
                // as before
                let held = |n: &Note, off: u32| -> u32 {
                    if n.end() >= old_end {
                        new_end - (na + off)
                    } else if new_len <= old_len {
                        (new_len - off + (n.end() - ob)).min(new_end - (na + off))
                    } else {
                        n.len.min(new_end - (na + off))
                    }
                };
                // a note struck in a block taken out, or cut off the end of a shortened
                // one, held on into this block, keeps sounding from this block's start
                // (the drone of an intro taken out); only the first block kept after it
                // takes it
                for n in t.notes.iter().filter(|n| n.start < oa && n.end() > oa) {
                    let Some(k) = block_of(n.start) else { continue };
                    let cut_off = k + 1 == j && kept[k] && {
                        let ki = origin.iter().position(|o| *o == Some(k)).unwrap_or(0);
                        n.start - old[k].0 >= blocks[ki].bars.max(1) * bar_t
                    };
                    if (!kept[k] && (k + 1..j).all(|m| !kept[m])) || cut_off {
                        let len = if n.end() <= ob { (n.end() - oa).min(new_len) } else { held(n, 0) };
                        notes.push(Note { start: na, len: len.max(1), ..*n });
                    }
                }
                let mut shift = 0;
                while shift < new_len {
                    for n in t.notes.iter().filter(|n| n.start >= oa && n.start < ob) {
                        let off = n.start - oa + shift;
                        if off >= new_len {
                            continue;
                        }
                        let len = if shift > 0 || (n.end() <= ob && n.end() < old_end) { n.len.min(new_len - off) } else { held(n, off) };
                        notes.push(Note { start: na + off, len: len.max(1), ..*n });
                    }
                    for c in t.ctrls.iter().filter(|c| c.tick >= oa && c.tick < ob) {
                        let off = c.tick - oa + shift;
                        if off < new_len {
                            ctrls.push(Ctrl { tick: na + off, ..*c });
                        }
                    }
                    shift += old_len.max(1);
                }
            }
            let past = |x: u32| x - old_blocks_end + new_blocks_end;
            notes.extend(t.notes.iter().filter(|n| n.start >= old_blocks_end).map(|n| Note { start: past(n.start), ..*n }));
            ctrls.extend(t.ctrls.iter().filter(|c| c.tick >= old_blocks_end).map(|c| Ctrl { tick: past(c.tick), ..*c }));
            t.notes = notes;
            t.ctrls = ctrls;
            t.sort();
        }
        self.rearrange(blocks, origin);
        if let Some((x, y)) = self.loop_bars
            && y > self.length_bars
        {
            self.loop_bars = (x < self.length_bars).then_some((x, self.length_bars));
        }
    }

    /// Lay out a new arrangement whose blocks came from the old one (`origin[i]` is the
    /// old block new block `i` was, or none for a new one), moving each track's bar
    /// levels with their sections. A block that got shorter keeps its last level at its
    /// new end; a new block has none, so it follows its neighbours.
    pub fn rearrange(&mut self, blocks: &[Block], origin: &[Option<usize>]) {
        let old = self.arrangement();
        if old.is_empty() {
            self.set_arrangement(blocks);
            return;
        }
        let starts = |bs: &[Block]| -> Vec<u32> {
            let mut at = 0;
            bs.iter()
                .map(|b| {
                    let s = at;
                    at += b.bars.max(1);
                    s
                })
                .collect()
        };
        let (old_starts, new_starts) = (starts(&old), starts(blocks));
        let old_end = old_starts.last().zip(old.last()).map_or(0, |(s, b)| s + b.bars.max(1));
        for t in self.tracks.iter_mut() {
            if t.levels.is_empty() {
                continue;
            }
            let mut moved: Vec<Level> = Vec::new();
            for (i, from) in origin.iter().enumerate() {
                let Some(j) = *from else { continue };
                let (Some(&os), Some(ob)) = (old_starts.get(j), old.get(j)) else { continue };
                let new_len = blocks[i].bars.max(1);
                // the points in the old block, the last one standing for any cut off
                let mut inside: Vec<Level> = t.levels.iter().filter(|l| l.bar >= os && l.bar < os + ob.bars.max(1)).copied().collect();
                inside.sort_by_key(|l| l.bar);
                for l in inside {
                    let off = (l.bar - os).min(new_len - 1);
                    set_level(&mut moved, new_starts[i] + off, l.value);
                }
            }
            // points past the old arrangement's end (set beyond the sections) stay put
            for l in t.levels.iter().filter(|l| l.bar >= old_end) {
                let bar = l.bar - old_end + new_starts.last().zip(blocks.last()).map_or(0, |(s, b)| s + b.bars.max(1));
                if moved.binary_search_by_key(&bar, |m| m.bar).is_err() {
                    set_level(&mut moved, bar, l.value);
                }
            }
            t.levels = moved;
        }
        self.set_arrangement(blocks);
    }

    /// Change the length, sharing the change among the sections in proportion to their
    /// lengths, as [`share_bars`] does (each keeps at least a bar).
    pub fn stretch_to(&mut self, bars: u32) {
        let blocks = self.arrangement();
        if blocks.is_empty() || bars < blocks.len() as u32 {
            self.length_bars = bars;
            return;
        }
        let lens: Vec<u32> = blocks.iter().map(|b| b.bars).collect();
        let fresh = share_bars(&lens, bars);
        let blocks: Vec<Block> = blocks.into_iter().zip(fresh).map(|(b, n)| Block { bars: n, ..b }).collect();
        let origin: Vec<Option<usize>> = (0..blocks.len()).map(Some).collect();
        self.rearrange(&blocks, &origin);
    }

    /// Where each block of the arrangement starts and ends, in ticks.
    pub fn block_ticks(&self) -> Vec<(u32, u32)> {
        let bar_t = self.bar_ticks();
        let mut at = 0;
        self.arrangement()
            .iter()
            .map(|b| {
                let a = at;
                at += b.bars.max(1);
                (a * bar_t, at * bar_t)
            })
            .collect()
    }

    /// Copy section `i` with its notes, its controllers and its tracks' bar levels,
    /// putting the copy straight before or after it; what follows moves up to make room.
    /// A note held across where the copy goes is cut there and sounds on again after the
    /// copy, unless it is held to the end (the rain): that is held to the new end. A
    /// note held into the section from before it is in the copy from its start (a slow
    /// style's chord held across sections).
    pub fn copy_section(&mut self, i: usize, after: bool) {
        let blocks = self.arrangement();
        let end = self.end_tick();
        let Some(&(a, b)) = self.block_ticks().get(i) else { return };
        let len = b - a;
        let at = if after { b } else { a };
        for t in self.tracks.iter_mut() {
            // (one held to the end before the copy is held over it anyway)
            let seg: Vec<Note> = t
                .notes
                .iter()
                .filter(|n| n.start < b && n.end() > a)
                .filter(|n| n.start >= at || n.end() < end)
                .map(|n| {
                    let from = n.start.max(a);
                    Note { start: from - a + at, len: n.end().min(b) - from, ..*n }
                })
                .collect();
            // what a note held across where the copy goes had still to play, after it
            let tails: Vec<Note> = t
                .notes
                .iter()
                .filter(|n| n.start < at && n.end() > at && n.end() < end)
                .map(|n| Note { start: at + len, len: n.end() - at, ..*n })
                .collect();
            let seg_c: Vec<Ctrl> =
                t.ctrls.iter().filter(|c| c.tick >= a && c.tick < b).map(|c| Ctrl { tick: c.tick - a + at, ..*c }).collect();
            for n in t.notes.iter_mut() {
                if n.start >= at {
                    n.start += len;
                } else if n.end() >= end {
                    n.len += len;
                } else if n.end() > at {
                    n.len = at - n.start;
                }
            }
            for c in t.ctrls.iter_mut().filter(|c| c.tick >= at) {
                c.tick += len;
            }
            // (two held into the section on one key both start the copy: the longer stays)
            let mut seg = seg;
            seg.sort_by_key(|n| (n.start, n.key, std::cmp::Reverse(n.len)));
            seg.dedup_by(|x, y| x.start == y.start && x.key == y.key && x.start == at);
            t.notes.extend(seg);
            t.notes.extend(tails);
            t.notes.sort_by_key(|n| (n.start, n.key));
            t.ctrls.extend(seg_c);
            t.ctrls.sort_by_key(|c| c.tick);
        }
        let mut fresh = blocks.clone();
        let mut origin: Vec<Option<usize>> = (0..blocks.len()).map(Some).collect();
        let k = if after { i + 1 } else { i };
        fresh.insert(k, blocks[i].clone());
        origin.insert(k, Some(i));
        self.rearrange(&fresh, &origin);
    }

    /// Take section `i` out with its notes, controllers and bar levels; what follows
    /// moves back to close the gap. A note held into it from before is cut where it
    /// began, unless it is held past it (the rain): that is held as much less. The last
    /// section left can't be taken out.
    pub fn delete_section(&mut self, i: usize) {
        let blocks = self.arrangement();
        if blocks.len() < 2 {
            return;
        }
        let Some(&(a, b)) = self.block_ticks().get(i) else { return };
        let len = b - a;
        for t in self.tracks.iter_mut() {
            // a note struck in the section and held on past it (a drone from the intro)
            // keeps the part after it, from where the section was
            for n in t.notes.iter_mut().filter(|n| n.start >= a && n.start < b && n.end() > b) {
                (n.start, n.len) = (b, n.end() - b);
            }
            t.notes.retain(|n| n.start < a || n.start >= b);
            for n in t.notes.iter_mut() {
                if n.start >= b {
                    n.start -= len;
                } else if n.end() > b {
                    n.len -= len;
                } else if n.end() > a {
                    n.len = a - n.start;
                }
            }
            t.ctrls.retain(|c| c.tick < a || c.tick >= b);
            for c in t.ctrls.iter_mut().filter(|c| c.tick >= b) {
                c.tick -= len;
            }
        }
        let mut fresh = blocks;
        let mut origin: Vec<Option<usize>> = (0..fresh.len()).map(Some).collect();
        fresh.remove(i);
        origin.remove(i);
        self.rearrange(&fresh, &origin);
        if let Some((x, y)) = self.loop_bars
            && y > self.length_bars
        {
            self.loop_bars = (x < self.length_bars).then_some((x, self.length_bars));
        }
    }

    /// Put `from`'s notes and controllers in section `i` in place of this piece's,
    /// track by track (matched by name, else by place). `from` has the same
    /// arrangement. A note held into the section from before is cut where it begins,
    /// and the new notes end with it.
    pub fn replace_section(&mut self, i: usize, from: &Project) {
        let Some(&(a, b)) = self.block_ticks().get(i) else { return };
        let same_count = self.tracks.len() == from.tracks.len();
        for (j, t) in self.tracks.iter_mut().enumerate() {
            let src = from.tracks.iter().find(|f| f.name == t.name).or_else(|| same_count.then(|| &from.tracks[j]));
            t.replace_span(a, b, src);
        }
    }

    /// Composed, and not edited by hand since.
    pub fn untouched(&self) -> bool {
        self.recipe.is_some() && crate::compose::fingerprint(self) == self.composed
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Result<Project, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod share_tests {
    use super::share_bars;

    #[test]
    fn sections_share_a_new_length_in_proportion() {
        // 17 phrases of 4 shared 8:16:8:16:8 (the first Intro-length one gets the odd one), the 2 bars over held at the end
        assert_eq!(share_bars(&[8, 16, 8, 16, 8], 70), vec![12, 20, 8, 20, 8 + 2]);
        assert_eq!(share_bars(&[8, 16, 8, 16, 8], 112), vec![16, 32, 16, 32, 16]);
        assert_eq!(share_bars(&[4, 4], 3), vec![2, 1]);
        assert_eq!(share_bars(&[3, 5], 1), vec![1, 0]);
        assert!(share_bars(&[], 8).is_empty());
        for lens in [vec![8, 16, 8, 16, 8], vec![3, 5, 7], vec![2, 6, 4, 2], vec![1, 40], vec![12, 12, 12]] {
            for bars in 5..200 {
                let s = share_bars(&lens, bars);
                assert_eq!(s.iter().sum::<u32>(), bars, "{lens:?} → {bars}");
                assert!(s.iter().all(|b| *b >= 1));
                let total: u32 = lens.iter().sum();
                // none strays from its share by more than a phrase and the bars over
                for (l, b) in lens.iter().zip(&s) {
                    let share = *l as f64 * bars as f64 / total as f64;
                    assert!((*b as f64 - share).abs() < 8.0, "{lens:?} → {bars}: {s:?}");
                }
            }
        }
    }
}

#[cfg(test)]
mod held_tests {
    use super::*;

    const BAR: u32 = 960 * 4;

    /// Intro 4 bars, Neon 8, Fade 4; a drone struck at the start and held to the end,
    /// another struck in the intro's last bar and held into the Fade, and short notes.
    fn piece() -> Project {
        let mut p = Project { length_bars: 16, meter: (4, 4), ..Project::default() };
        p.sections = [(0, Part::Intro), (4, Part::Neon), (12, Part::Fade)]
            .map(|(bar, part)| Section { bar, name: part.label().into(), part: Some(part), seed: None })
            .to_vec();
        let n = |start: u32, len: u32, key: u8| Note { start, len, key, vel: 80 };
        let track = Track {
            notes: vec![n(0, 16 * BAR, 38), n(3 * BAR, 10 * BAR, 45), n(BAR, BAR / 2, 70), n(5 * BAR, BAR / 2, 72)],
            ..Track::default()
        };
        p.tracks = vec![track];
        p
    }

    fn sounding(p: &Project, key: u8, tick: u32) -> bool {
        p.tracks[0].notes.iter().any(|n| n.key == key && n.start <= tick && n.end() > tick)
    }

    /// Taking the intro out keeps the drones it struck: the rest of the score is as it was.
    #[test]
    fn deleting_the_intro_keeps_its_drones() {
        let mut p = piece();
        p.delete_section(0);
        assert_eq!(p.length_bars, 12);
        for bar in 0..12 {
            assert!(sounding(&p, 38, bar * BAR), "the drone at bar {bar}");
        }
        assert!(sounding(&p, 45, 0) && sounding(&p, 45, 8 * BAR) && !sounding(&p, 45, 9 * BAR));
        // the intro's own short note goes with it; the Neon's moves up
        assert!(!p.tracks[0].notes.iter().any(|n| n.key == 70));
        assert!(p.tracks[0].notes.iter().any(|n| n.key == 72 && n.start == BAR));
    }

    /// The same taken out in the arrangement (an edited piece), and the intro trimmed to
    /// two bars: the drones still run through what follows, ending where they did.
    #[test]
    fn trimming_or_removing_the_intro_keeps_its_drones() {
        let mut p = piece();
        let blocks = p.arrangement();
        p.rearrange_with_notes(&blocks[1..], &[Some(1), Some(2)]);
        assert_eq!(p.length_bars, 12);
        assert!((0..12).all(|bar| sounding(&p, 38, bar * BAR)));
        assert!(sounding(&p, 45, 0) && sounding(&p, 45, 8 * BAR) && !sounding(&p, 45, 9 * BAR));

        let mut p = piece();
        let mut blocks = p.arrangement();
        blocks[0].bars = 2;
        p.rearrange_with_notes(&blocks, &[Some(0), Some(1), Some(2)]);
        assert_eq!(p.length_bars, 14);
        assert!((0..14).all(|bar| sounding(&p, 38, bar * BAR)));
        // struck in the bar cut off: from the Neon's start (bar 2) to the Fade's first bar
        assert!(sounding(&p, 45, 2 * BAR) && sounding(&p, 45, 10 * BAR) && !sounding(&p, 45, 11 * BAR));
        assert!(p.tracks[0].notes.iter().any(|n| n.key == 70 && n.start == BAR));
    }

    /// Writing the intro again keeps its drones sounding after it, joined to the new
    /// intro's note of the same key rather than struck again.
    #[test]
    fn rewriting_the_intro_keeps_its_drones() {
        let mut p = piece();
        let src = Track { notes: vec![Note { start: 0, len: 4 * BAR, key: 38, vel: 60 }], ..Track::default() };
        p.tracks[0].replace_span(0, 4 * BAR, Some(&src));
        let drones: Vec<&Note> = p.tracks[0].notes.iter().filter(|n| n.key == 38).collect();
        assert_eq!(drones.len(), 1);
        assert_eq!((drones[0].start, drones[0].end()), (0, 16 * BAR));
        assert!(sounding(&p, 45, 4 * BAR) && !sounding(&p, 45, 3 * BAR));
    }
}
