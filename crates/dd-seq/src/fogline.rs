//! Fogline (D70): a foundation to build on rather than a finished score. A calm, wet,
//! foggy ambient drone for black-and-white landscape photographs: a deep, warm drone
//! with a soft sub hum beneath it, slow pads floating above like mist, soft-edged,
//! spacious and quiet, long reverb tails and a faint tape haze. No drums, no melody,
//! nothing struck; change over many seconds.
//!
//! What sets it apart is its controls (`Controls`, kept in the recipe): eleven dials in
//! four layers (the low end, the pads, space and weather, texture), each 0 to 10, and
//! the piece's evolution (how many sections, how much they differ, and the arc they
//! follow). A dial left at 0 leaves the base sound as it is; 1 to 10 run from its low
//! description to its high one, and a layer only joins when a dial asks for it (the sub
//! with depth, more pads with density, airy shimmer with brightness, bowed strings,
//! organ and choir with organic, crackle with grain, a drizzle with wetness). Turning a
//! dial writes the piece again on letting go, keeping the tracks' own dials, so the
//! usual tools (Variety, Remix, mashups, sections) build on top of it.
//!
//! The sections: each gets its own level of every dial around the setting, by the arc
//! and the contrast, never more than two levels from its neighbour's; between them the
//! levels glide from one section's middle to the next, so nothing breaks. The key, mode
//! and chords' roots come from the seed alone, so turning a dial reshapes the same
//! piece.

use std::f64::consts::{PI, TAU};

use dd_dsp::fx::{EchoTime, Interval, Space};
use dd_dsp::kit::fx;
use dd_dsp::patch::by_name;
use dd_dsp::rain::RainKind;
use dd_dsp::sampler::KitKind;
use serde::{Deserialize, Serialize};

use crate::canopy::AMBIENT_FONT;
use crate::compose::{Recipe, near};
use crate::demo::GM_FONT;
use crate::nebula::{Writer, ramp};
use crate::palette::Role;
use crate::project::{PPQ, Part, Project, Source, Strip, Track};
use crate::rng::Rng;

/// The length choosing it sets: ten chords, about seven minutes at its tempo.
pub(crate) const BARS: u32 = 80;
/// Bars a chord lasts (about 42 s at 46 bpm; a power of two, so images can change with
/// them).
pub(crate) const CHORD_BARS: u32 = 8;

/// One of the eleven dials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dial {
    Depth,
    Warmth,
    Drift,
    Density,
    Brightness,
    Tension,
    Space,
    Wetness,
    Width,
    Grain,
    Organic,
}

impl Dial {
    pub const ALL: [Dial; 11] = [
        Dial::Depth,
        Dial::Warmth,
        Dial::Drift,
        Dial::Density,
        Dial::Brightness,
        Dial::Tension,
        Dial::Space,
        Dial::Wetness,
        Dial::Width,
        Dial::Grain,
        Dial::Organic,
    ];

    /// The layers, in order, built up one on another: (name, what it is, its dials).
    pub const LAYERS: [(&'static str, &'static str, &'static [Dial]); 4] = [
        ("Low end", "The drone, and the sub beneath it", &[Dial::Depth, Dial::Warmth, Dial::Drift]),
        ("Pads", "The mist floating above the drone", &[Dial::Density, Dial::Brightness, Dial::Tension]),
        ("Space & weather", "The air it sounds in", &[Dial::Space, Dial::Wetness, Dial::Width]),
        ("Texture", "Its surface, and what it's played on", &[Dial::Grain, Dial::Organic]),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Dial::Depth => "Depth",
            Dial::Warmth => "Warmth",
            Dial::Drift => "Drift",
            Dial::Density => "Density",
            Dial::Brightness => "Bright",
            Dial::Tension => "Tension",
            Dial::Space => "Space",
            Dial::Wetness => "Wetness",
            Dial::Width => "Width",
            Dial::Grain => "Grain",
            Dial::Organic => "Organic",
        }
    }

    /// Low to high.
    pub fn help(self) -> &'static str {
        match self {
            Dial::Depth => "Low: thin and light, the drone an octave up, no sub. High: deep, slow sub swells felt more than heard",
            Dial::Warmth => "Low: cool, pale and glassy. High: thick, woolly and amber",
            Dial::Drift => "Low: static and still. High: the drone swelling slowly, every 20 to 30 seconds",
            Dial::Density => "Low: a single tone. Middle: two or three pads layered. High: a dense wall of slow harmonics",
            Dial::Brightness => "Low: dark and muffled. High: a soft, airy shimmer, never harsh",
            Dial::Tension => "Low: open, pure fifths. Middle: gentle added ninths. High: suspended, softly unresolved",
            Dial::Space => "Low: close and intimate. High: a vast cathedral, endless tails",
            Dial::Wetness => "Low: dry, clear air. Middle: a damp haze. High: rain-soaked fog with a very quiet drizzle",
            Dial::Width => "Low: centred. High: wide and surrounding, the pads slowly panning",
            Dial::Grain => "Low: clean and smooth. Middle: tape haze. High: granular dust, worn, weathered crackle",
            Dial::Organic => "Low: pure synthesis. Middle: a hint of bowed strings. High: bowed strings, organ and choir drones",
        }
    }

    /// Where the base sound sits, 1 to 10: a dial left at 0 plays at this.
    pub fn base(self) -> u8 {
        match self {
            Dial::Depth => 6,
            Dial::Warmth => 7,
            Dial::Drift => 3,
            Dial::Density => 5,
            Dial::Brightness => 3,
            Dial::Tension => 3,
            Dial::Space => 7,
            Dial::Wetness => 5,
            Dial::Width => 6,
            Dial::Grain => 4,
            Dial::Organic => 2,
        }
    }

    fn i(self) -> usize {
        self as usize
    }
}

/// The shape the sections follow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arc {
    /// Builds, then thins.
    #[default]
    Bloom,
    /// Flat.
    Tide,
    /// Light to dark.
    Descent,
    /// Dark to light.
    Dawn,
    /// Two swells.
    Breathing,
}

impl Arc {
    pub const ALL: [Arc; 5] = [Arc::Bloom, Arc::Tide, Arc::Descent, Arc::Dawn, Arc::Breathing];

    pub fn label(self) -> &'static str {
        match self {
            Arc::Bloom => "Slow bloom",
            Arc::Tide => "Steady tide",
            Arc::Descent => "Descent",
            Arc::Dawn => "Dawn lift",
            Arc::Breathing => "Breathing",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Arc::Bloom => "Builds, then thins: fullest in the middle",
            Arc::Tide => "Flat: the sections differ only by the contrast's small shifts",
            Arc::Descent => "Light to dark: brightness falling as the depth grows",
            Arc::Dawn => "Dark to light: brightness and fullness lifting as the depth eases",
            Arc::Breathing => "Two swells, in and out twice",
        }
    }

    /// How far a dial is moved, -1 to 1 times the contrast, `x` of the way through.
    fn offset(self, d: Dial, x: f64) -> f64 {
        let fuller = |s: f64| match d {
            Dial::Density => s,
            Dial::Brightness => 0.7 * s,
            Dial::Depth => 0.5 * s,
            Dial::Organic => 0.5 * s,
            Dial::Width => 0.3 * s,
            _ => 0.0,
        };
        match self {
            Arc::Bloom => fuller(2.0 * (PI * x).sin() - 1.0),
            Arc::Tide => 0.0,
            Arc::Breathing => fuller(-(2.0 * TAU * x).cos()),
            Arc::Descent | Arc::Dawn => {
                // (light to dark: bright to dark, shallow to deep; dawn the other way)
                let g = if self == Arc::Descent { 1.0 - 2.0 * x } else { 2.0 * x - 1.0 };
                match d {
                    Dial::Brightness => g,
                    Dial::Depth => -0.8 * g,
                    Dial::Warmth => -0.4 * g,
                    Dial::Density if self == Arc::Dawn => 0.5 * g,
                    Dial::Organic if self == Arc::Dawn => 0.3 * g,
                    _ => 0.0,
                }
            }
        }
    }
}

/// Fogline's controls: each dial 0 to 10 (0: left at the base sound), the sections,
/// the contrast between them and their arc.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Controls {
    /// In `Dial::ALL`'s order.
    pub dials: [u8; 11],
    /// Connected parts, 1 to 8 (0: the base, five).
    pub sections: u8,
    /// 0 to 10 (0: the base, three).
    pub contrast: u8,
    pub arc: Arc,
}

impl Controls {
    pub fn is_base(&self) -> bool {
        *self == Controls::default()
    }

    /// A dial as set (0: left at the base).
    pub fn get(&self, d: Dial) -> u8 {
        self.dials[d.i()]
    }

    pub fn set(&mut self, d: Dial, v: u8) {
        self.dials[d.i()] = v.min(10);
    }

    /// A dial's level, 1 to 10: as set, or the base where left at 0.
    pub fn level(&self, d: Dial) -> u8 {
        match self.dials[d.i()] {
            0 => d.base(),
            v => v.min(10),
        }
    }

    /// The sections it's written in.
    pub fn sections(&self) -> usize {
        match self.sections {
            0 => 5,
            n => n.min(8) as usize,
        }
    }

    pub fn contrast(&self) -> u8 {
        match self.contrast {
            0 => 3,
            n => n.min(10),
        }
    }

    /// Only the evolution changed (the sections, the contrast, the arc), or nothing.
    pub fn same_sound(&self, other: &Controls) -> bool {
        self.dials == other.dials
    }

    /// From `name=value` pairs separated by commas: a dial's name and 0 to 10,
    /// `sections` 1 to 8, `contrast` 0 to 10, `arc` bloom, tide, descent, dawn or
    /// breathing.
    pub fn parse(text: &str) -> Result<Controls, String> {
        let mut c = Controls::default();
        for pair in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (name, value) = pair.split_once('=').ok_or(format!("{pair}: give name=value"))?;
            let (name, value) = (name.trim().to_ascii_lowercase(), value.trim().to_ascii_lowercase());
            let num = |most: u8| value.parse::<u8>().ok().filter(|v| *v <= most).ok_or(format!("{name} takes 0 to {most}"));
            match name.as_str() {
                "sections" => c.sections = num(8)?,
                "contrast" => c.contrast = num(10)?,
                "arc" => {
                    c.arc = Arc::ALL
                        .into_iter()
                        .find(|a| a.label().to_ascii_lowercase().contains(&value))
                        .ok_or("arc takes bloom, tide, descent, dawn or breathing")?
                }
                _ => {
                    let d = Dial::ALL
                        .into_iter()
                        .find(|d| name == d.label().to_ascii_lowercase() || (name == "brightness" && *d == Dial::Brightness))
                        .ok_or(format!("{name}: not one of Fogline's controls"))?;
                    c.set(d, num(10)?);
                }
            }
        }
        Ok(c)
    }

    /// The controls set (those left at the base are left out).
    pub fn describe(&self) -> String {
        let mut parts: Vec<String> =
            Dial::ALL.iter().filter(|d| self.get(**d) > 0).map(|d| format!("{} {}", d.label().to_lowercase(), self.get(*d))).collect();
        parts.push(format!("{} sections", self.sections()));
        parts.push(format!("contrast {}", self.contrast()));
        parts.push(self.arc.label().to_lowercase());
        parts.join(", ")
    }
}

/// The parts for `n` connected sections: a quiet opening and a fade to end, building
/// and settling between.
fn parts(n: usize) -> &'static [Part] {
    use Part::*;
    match n {
        0 | 1 => &[Neon],
        2 => &[Intro, Fade],
        3 => &[Intro, Swell, Fade],
        4 => &[Intro, Neon, Swell, Fade],
        5 => &[Intro, Neon, Swell, NightShift, Fade],
        6 => &[Intro, Neon, Swell, NightShift, Swell, Fade],
        7 => &[Intro, Neon, Swell, NightShift, Neon, Swell, Fade],
        _ => &[Intro, Neon, Swell, NightShift, Neon, Swell, NightShift, Fade],
    }
}

/// The arrangement: as many sections as the controls ask, sharing the bars evenly.
pub(crate) fn plan(bars: u32, c: &Controls) -> Vec<(Part, u32)> {
    let parts = parts(c.sections());
    let lens = crate::project::share_bars(&vec![4; parts.len()], bars.max(2));
    parts.iter().copied().zip(lens).filter(|(_, n)| *n > 0).collect()
}

/// Every dial's level in each of `n` sections (0 to 10, in steps finer than whole
/// levels): the setting, moved by the arc and a little at random by the contrast, no
/// dial more than two levels from the section before. Space and grain hold for the
/// piece (the hall and the tape are the whole piece's); one section is the setting.
pub(crate) fn section_levels(c: &Controls, n: usize, seed: u64) -> Vec<[f64; 11]> {
    let mut rng = Rng::stream(seed, "fogline-contrast");
    let contrast = c.contrast() as f64 / 10.0;
    let mut out: Vec<[f64; 11]> = Vec::with_capacity(n);
    for i in 0..n.max(1) {
        let x = (i as f64 + 0.5) / n.max(1) as f64;
        let mut v = [0.0; 11];
        for d in Dial::ALL {
            let base = c.level(d) as f64;
            let jitter = rng.range_f(-1.0, 1.0) * contrast * 1.2;
            v[d.i()] = if n <= 1 || matches!(d, Dial::Space | Dial::Grain) {
                base
            } else {
                (base + 5.0 * contrast * c.arc.offset(d, x) + jitter).clamp(0.0, 10.0)
            };
        }
        out.push(v);
    }
    for i in 1..out.len() {
        let prev = out[i - 1];
        for (v, p) in out[i].iter_mut().zip(prev) {
            *v = p + (*v - p).clamp(-2.0, 2.0);
        }
    }
    out
}

/// The layers, each a track when the dials call for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    Drone,
    Sub,
    Fifth,
    Pad,
    Mist,
    Haze,
    Harmonics,
    Air,
    Bowed,
    Organ,
    Choir,
    Hiss,
    Crackle,
    Drizzle,
}

const LAYERS: [Layer; 14] = [
    Layer::Drone,
    Layer::Sub,
    Layer::Fifth,
    Layer::Pad,
    Layer::Mist,
    Layer::Haze,
    Layer::Harmonics,
    Layer::Air,
    Layer::Bowed,
    Layer::Organ,
    Layer::Choir,
    Layer::Hiss,
    Layer::Crackle,
    Layer::Drizzle,
];

impl Layer {
    /// How present it is at these dial levels (each 0 to 1).
    fn presence(self, l: &[f64; 11]) -> f64 {
        let v = |d: Dial| l[d.i()];
        match self {
            Layer::Drone | Layer::Fifth | Layer::Pad => 1.0,
            Layer::Sub => ramp(v(Dial::Depth), 0.3, 0.7),
            Layer::Mist => ramp(v(Dial::Density), 0.25, 0.45),
            Layer::Haze => ramp(v(Dial::Density), 0.5, 0.7),
            Layer::Harmonics => ramp(v(Dial::Density), 0.75, 0.95),
            Layer::Air => ramp(v(Dial::Brightness), 0.55, 0.85),
            Layer::Bowed => ramp(v(Dial::Organic), 0.3, 0.5),
            Layer::Organ => ramp(v(Dial::Organic), 0.6, 0.8),
            Layer::Choir => ramp(v(Dial::Organic), 0.7, 0.9),
            Layer::Hiss => ramp(v(Dial::Grain), 0.25, 0.5),
            Layer::Crackle => ramp(v(Dial::Grain), 0.65, 0.9),
            Layer::Drizzle => ramp(v(Dial::Wetness), 0.6, 0.9),
        }
    }

    fn is_bed(self) -> bool {
        matches!(self, Layer::Hiss | Layer::Crackle | Layer::Drizzle)
    }

    /// Whether its sound is one of the synthesiser's (which takes the brightness and
    /// pan controllers; the SoundFonts' presets mostly don't know brightness).
    fn synth(self) -> bool {
        !matches!(self, Layer::Air | Layer::Bowed | Layer::Hiss | Layer::Crackle | Layer::Drizzle)
    }

    fn pad_like(self) -> bool {
        matches!(self, Layer::Pad | Layer::Mist | Layer::Haze | Layer::Harmonics | Layer::Air | Layer::Choir | Layer::Bowed)
    }
}

/// Write Fogline into `p`: its instruments and mix from the controls, and its notes.
pub(crate) fn write(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], _density: f64) {
    let c = r.controls;
    p.tracks.clear();
    let bar = p.bar_ticks();
    let q = PPQ / 2;
    let end = secs.last().map_or(bar * 2, |s| s.2).max(bar);
    let secs_per_tick = 60.0 / p.bpm / PPQ as f64;
    let total = end as f64 * secs_per_tick;

    // the dials over time: each section's levels at its middle, gliding between
    let n = secs.len().max(1);
    let levels = section_levels(&c, n, r.seed);
    let centres: Vec<f64> = if secs.is_empty() { vec![end as f64 / 2.0] } else { secs.iter().map(|s| (s.1 + s.2) as f64 / 2.0).collect() };
    let at = |t: u32| -> [f64; 11] {
        let t = t as f64;
        let k = centres.iter().take_while(|c| **c <= t).count();
        let raw = if k == 0 {
            levels[0]
        } else if k >= centres.len() {
            levels[centres.len() - 1]
        } else {
            let (a, b) = (centres[k - 1], centres[k]);
            let x = ramp((t - a) / (b - a).max(1.0), 0.0, 1.0);
            std::array::from_fn(|i| levels[k - 1][i] + (levels[k][i] - levels[k - 1][i]) * x)
        };
        raw.map(|v| v / 10.0)
    };
    let nq = end.div_ceil(q) as usize;
    let lv: Vec<[f64; 11]> = (0..nq).map(|i| at(i as u32 * q)).collect();
    let lv_at = |t: u32| lv[((t / q) as usize).min(nq - 1)];
    // the whole piece's settings, for what's set once (the hall, the mix, the sounds)
    let set = |d: Dial| c.level(d) as f64 / 10.0;
    let present: Vec<bool> = LAYERS.iter().map(|l| lv.iter().any(|v| l.presence(v) > 0.02)).collect();

    // ---------------------------------------------------------------- the sounds
    let (warm, bright, width, space, wet, grain) =
        (set(Dial::Warmth), set(Dial::Brightness), set(Dial::Width), set(Dial::Space), set(Dial::Wetness), set(Dial::Grain));
    let rv = 0.25 + 0.65 * space;
    let pad_w = (0.7 + 1.2 * width) as f32;
    let drone_w = (1.0 + 0.3 * width) as f32;
    let pad_cut = (2500.0 + 4500.0 * bright) as f32;
    let drone_cut = (1800.0 + 2400.0 * (1.0 - warm)) as f32;
    let s = Strip::default();
    let synth = |name: &str| Source::Synth(by_name(name));
    let gm = |program: u8, name: &str| Source::SoundFont { font: GM_FONT.into(), bank: 0, program, name: name.into() };
    let drone_patch = if warm >= 0.6 {
        "Loam Drone"
    } else if warm >= 0.35 {
        "Still Drone"
    } else {
        "Glass Drone"
    };
    let warm_pad = warm >= 0.5;
    let mut tr: [Option<usize>; 14] = [None; 14];
    for (k, layer) in LAYERS.iter().enumerate() {
        if !present[k] {
            continue;
        }
        let f = |x: f64| x as f32;
        let (name, role, source, strip) = match layer {
            Layer::Drone => (
                "Drone",
                Role::Drone,
                synth(drone_patch),
                Strip { reverb: f(rv * 0.6), width: drone_w, gain_db: -3.0, high_cut: drone_cut, ..s },
            ),
            Layer::Sub => ("Sub", Role::Drone, synth("Pure Sub"), Strip { reverb: f(rv * 0.2), gain_db: -8.0, high_cut: 220.0, ..s }),
            Layer::Fifth => (
                "Fifth",
                Role::Drone,
                synth(if drone_patch == "Still Drone" { "Loam Drone" } else { "Still Drone" }),
                Strip { reverb: f(rv * 0.75), width: drone_w + 0.1, gain_db: -8.0, high_cut: drone_cut + 800.0, ..s },
            ),
            Layer::Pad => (
                "Pad",
                Role::Pad,
                synth(if warm_pad { "Amber Pad" } else { "Ashen Pad" }),
                Strip { reverb: f(rv), width: pad_w, gain_db: if warm_pad { -13.0 } else { -18.0 }, high_cut: pad_cut, ..s },
            ),
            Layer::Mist => (
                "Mist Pad",
                Role::Pad,
                synth(if warm_pad { "Ashen Pad" } else { "Amber Pad" }),
                Strip {
                    reverb: f(rv),
                    width: pad_w,
                    pan: -0.1,
                    gain_db: if warm_pad { -20.0 } else { -15.0 },
                    low_cut: 250.0,
                    high_cut: pad_cut,
                    ..s
                },
            ),
            Layer::Haze => (
                "Haze",
                Role::Pad,
                synth("Tape Flute Pad"),
                Strip {
                    reverb: f(rv * 1.1).min(0.95),
                    width: pad_w,
                    pan: 0.1,
                    gain_db: -12.0,
                    low_cut: 220.0,
                    high_cut: pad_cut.min(4000.0),
                    ..s
                },
            ),
            Layer::Harmonics => (
                "Harmonics",
                Role::Pad,
                synth("Overtone Drone"),
                Strip { reverb: f(rv), width: pad_w, gain_db: -16.0, low_cut: 150.0, high_cut: pad_cut, ..s },
            ),
            Layer::Air => (
                "Air",
                Role::Pad,
                Source::SoundFont { font: AMBIENT_FONT.into(), bank: 0, program: 91, name: "Airy Choir".into() },
                Strip { reverb: f(rv * 1.15).min(0.95), width: pad_w.max(1.4), gain_db: -10.0, low_cut: 600.0, high_cut: 6000.0, ..s },
            ),
            Layer::Bowed => (
                "Bowed",
                Role::Strings,
                gm(49, "Slow Strings"),
                Strip { reverb: f(rv), width: pad_w, pan: -0.15, gain_db: -4.0, low_cut: 140.0, high_cut: pad_cut.min(4000.0), ..s },
            ),
            Layer::Organ => (
                "Organ",
                Role::Keys,
                synth("Velour Organ"),
                Strip { reverb: f(rv), width: pad_w, pan: 0.15, gain_db: -16.0, high_cut: 2500.0, ..s },
            ),
            Layer::Choir => (
                "Choir",
                Role::Pad,
                synth("Breath Choir"),
                Strip { reverb: f(rv * 1.1).min(0.95), width: pad_w, gain_db: -12.0, low_cut: 180.0, high_cut: 3500.0, ..s },
            ),
            Layer::Hiss => {
                ("Tape Hiss", Role::City, Source::Kit(KitKind::CityFx), Strip { reverb: 0.0, gain_db: -6.0, high_cut: 6500.0, ..s })
            }
            Layer::Crackle => (
                "Crackle",
                Role::City,
                Source::Kit(KitKind::CityFx),
                Strip { reverb: 0.1, width: 1.4, gain_db: -14.0, high_cut: 6000.0, ..s },
            ),
            Layer::Drizzle => (
                "Drizzle",
                Role::City,
                Source::Kit(KitKind::CityFx),
                Strip { reverb: 0.3, width: 1.7, gain_db: -16.0, high_cut: f(3000.0 + 3000.0 * bright), ..s },
            ),
        };
        let i = p.tracks.len();
        p.tracks.push(Track { strip, role: Some(role), ..Track::new(name, source, i) });
        tr[k] = Some(i);
    }
    let track = |l: Layer| tr[LAYERS.iter().position(|x| *x == l).unwrap_or(0)];

    // the hall: close to a vast cathedral; damp air darkens it; tape worn by the grain
    p.fx.space = if space < 0.3 {
        Space::Room
    } else if space < 0.55 {
        Space::Hall
    } else {
        Space::Cathedral
    };
    p.fx.size = (0.35 + 0.65 * space) as f32;
    p.fx.tone = (0.45 - 0.25 * wet + 0.25 * (bright - 0.3)).clamp(0.1, 0.7) as f32;
    p.fx.motion = (0.3 + 0.3 * space) as f32;
    p.fx.predelay = (0.02 + 0.06 * space) as f32;
    p.fx.low_cut = 0.4;
    p.fx.width = (0.6 + 0.4 * width) as f32;
    p.fx.duck = 0.0;
    p.fx.shimmer = (0.04 + 0.22 * bright * space) as f32;
    p.fx.shimmer_detune = 0.15;
    p.fx.shimmer_interval = Interval::OctaveUp;
    p.fx.freeze = false;
    p.fx.ensemble = (0.1 + 0.25 * wet) as f32;
    p.fx.drift = 0.0;
    p.fx.detune = 0.0;
    p.fx.tape = if grain < 0.15 { 0.0 } else { (0.1 + 0.4 * grain) as f32 };
    p.fx.echo.time = EchoTime::Half;
    p.fx.echo.feedback = (0.2 + 0.25 * wet) as f32;
    p.fx.echo.tone = 0.2;
    p.fx.echo.ping_pong = true;
    p.fx.echo.to_reverb = 0.8;
    p.fx.echo.wow = (0.1 + 0.3 * grain) as f32;
    p.master_db = 9.0;

    // ---------------------------------------------------------------- the notes
    let mut w = Writer {
        notes: vec![Vec::new(); p.tracks.len()],
        ctrls: vec![Vec::new(); p.tracks.len()],
        end,
        touch: Rng::stream(r.seed, "fogline-touch"),
    };
    let root = r.root as i32;
    let steps = r.mode.steps();
    let in_scale = |rel: i32| steps.contains(&(rel.rem_euclid(12) as u8));
    let pitch = |rel: i32, target: i32| near((root + rel).rem_euclid(12) as u8, target) as i32;

    // the low end, held from first to last: thin (an octave up, no sub) where the depth
    // is low
    let drone_at = if set(Dial::Depth) < 0.3 { 50 } else { 40 };
    let drone_key = pitch(0, drone_at);
    if let Some(t) = track(Layer::Drone) {
        w.note(t, 0, end, drone_key, 86.0);
    }
    if let Some(t) = track(Layer::Fifth) {
        w.note(t, 0, end, drone_key + 7, 72.0);
    }
    if let Some(t) = track(Layer::Sub) {
        w.note(t, 0, end, pitch(0, 28), 80.0);
    }
    if let Some(t) = track(Layer::Hiss) {
        w.note(t, 0, end, fx::TAPE_HISS as i32, 44.0);
    }
    if let Some(t) = track(Layer::Crackle) {
        w.note(t, 0, end, fx::CRACKLE as i32, 50.0);
    }
    if let Some(t) = track(Layer::Drizzle) {
        w.note(t, 0, end, RainKind::Light.key() as i32, 40.0);
    }

    // the chords' roots, from the seed alone (so a dial turned keeps them): the tonic
    // first and last, between them the degrees whose fifth is pure, the subdominant and
    // submediant most
    let mut hr = Rng::stream(r.seed, "fogline-harmony");
    let degrees: Vec<(i32, f64)> = [(0usize, 3.0), (3, 3.0), (5, 3.0), (2, 1.5), (4, 1.0), (1, 1.0)]
        .into_iter()
        .map(|(d, w)| (steps[d] as i32, w))
        .filter(|(rel, _)| in_scale(rel + 7))
        .collect();
    let chord_ticks = CHORD_BARS * bar;
    let n_chords = end.div_ceil(chord_ticks);
    let mut roots: Vec<i32> = Vec::with_capacity(n_chords as usize);
    for k in 0..n_chords {
        let rel = if k == 0 || k + 1 == n_chords {
            0
        } else {
            let prev = roots.last().copied().unwrap_or(0);
            let opts: Vec<&(i32, f64)> = degrees.iter().filter(|(d, _)| *d != prev).collect();
            let w: Vec<f64> = opts.iter().map(|o| o.1).collect();
            if opts.is_empty() { 0 } else { opts[hr.weighted(&w)].0 }
        };
        roots.push(rel);
    }
    let picks: Vec<f64> = (0..n_chords).map(|_| hr.range_f(0.0, 1.0)).collect();
    let mut nr = Rng::stream(r.seed, "fogline-notes");
    let overlap = bar * 3 / 2;
    for k in 0..n_chords {
        let a = k * chord_ticks;
        let len = (chord_ticks + overlap).min(end - a);
        let mid = (a + chord_ticks / 2).min(end - 1);
        let l = lv_at(mid);
        let rr = roots[k as usize];
        // the voicing by the tension: open fifths; ninths added; suspended
        let tension = (l[Dial::Tension.i()] + (picks[k as usize] - 0.5) * 0.15).clamp(0.0, 1.0);
        let ivs: Vec<i32> = if tension < 0.35 || k == 0 || (k + 1 == n_chords && tension < 0.7) {
            vec![0, 7, 12]
        } else if tension < 0.7 {
            if in_scale(rr + 2) { vec![0, 7, 14] } else { vec![0, 7, 12] }
        } else {
            let mut sus: Vec<Vec<i32>> = Vec::new();
            if in_scale(rr + 5) {
                sus.push(vec![0, 5, 7]);
            }
            if in_scale(rr + 2) {
                sus.push(vec![0, 2, 7]);
            }
            if in_scale(rr + 5) && in_scale(rr + 10) {
                sus.push(vec![0, 5, 10]);
            }
            if sus.is_empty() { vec![0, 7, 14] } else { sus[(picks[k as usize] * sus.len() as f64) as usize % sus.len()].clone() }
        };
        let density = l[Dial::Density.i()];
        let live = |layer: Layer| track(layer).filter(|_| (0..=4).any(|j| layer.presence(&lv_at((a + len * j / 4).min(end - 1))) > 0.02));
        // the pad: a single tone where the density is lowest, else the chord, open
        if let Some(t) = live(Layer::Pad) {
            let base = pitch(rr, 52);
            if density < 0.15 {
                w.note(t, a, len, base, 60.0);
            } else {
                for iv in &ivs {
                    w.note(t, a, len, base + iv, 60.0);
                }
            }
        }
        // the mist pad above, a bar or two late
        if let Some(t) = live(Layer::Mist) {
            let base = pitch(rr, 62);
            let late = nr.range(1, 2) as u32 * bar;
            for iv in ivs.iter().take(if density > 0.4 { 3 } else { 2 }) {
                w.note(t, a + late, len.saturating_sub(late), base + iv, 54.0);
            }
        }
        // the haze: one or two of the chord's tones drifting in high, long
        if let Some(t) = live(Layer::Haze) {
            let at = a + nr.range(0, (bar * 2) as i32) as u32;
            for iv in ivs.iter().rev().take(nr.range(1, 2) as usize) {
                let l = (nr.range(4, 6) as u32 * bar).min(end.saturating_sub(at));
                w.note(t, at, l, pitch(rr + iv, 70), 52.0);
            }
        }
        // the wall of harmonics: the root's octaves and fifths, entering one by one
        if let Some(t) = live(Layer::Harmonics) {
            let base = pitch(rr, 40);
            for (j, h) in [12, 19, 24, 31, 36].into_iter().enumerate() {
                let late = j as u32 * bar / 2;
                if base + h <= 88 {
                    w.note(t, a + late, len.saturating_sub(late), base + h, 50.0);
                }
            }
        }
        // the shimmer of air: root and fifth high above
        if let Some(t) = live(Layer::Air) {
            w.note(t, a, len, pitch(rr, 76), 50.0);
            w.note(t, a, len, pitch(rr + 7, 83), 46.0);
        }
        // the bowing: two long notes on the chord's tones, one after the other
        if let Some(t) = live(Layer::Bowed) {
            let mut at = a + nr.range(0, bar as i32) as u32;
            for _ in 0..2 {
                if at >= end {
                    break;
                }
                let l = (nr.range(3, 5) as u32 * bar).min(end - at);
                let iv = *nr.pick(&ivs);
                w.note(t, at, l, pitch(rr + iv, *nr.pick(&[55, 59, 62, 64])), 52.0);
                at += nr.range(2, 3) as u32 * bar + nr.range(0, PPQ as i32) as u32;
            }
        }
        // the organ: the root and fifth, low and held
        if let Some(t) = live(Layer::Organ) {
            let base = pitch(rr, 48);
            w.note(t, a, len, base, 56.0);
            w.note(t, a, len, base + 7, 52.0);
        }
        // the choir: the chord, open, in the middle
        if let Some(t) = live(Layer::Choir) {
            let base = pitch(rr, 57);
            for iv in &ivs {
                w.note(t, a + bar, len.saturating_sub(bar), base + iv, 54.0);
            }
        }
    }

    // ---------------------------------------------------------------- the movement
    // expression a quaver at a time: each layer's presence, the drift's swells, a soft
    // start and a settling end; the synthesisers' brightness from the warmth and
    // brightness; the pads panning slowly where the width is wide. Nothing moves faster
    // than 3 (expression) or 2 (brightness, pan) a quaver.
    let wave = |t: u32, period: f64, phase: f64| ((t as f64 * secs_per_tick / period + phase) * TAU).sin();
    let edge = |t: u32| {
        let x = t as f64 * secs_per_tick;
        let start = 0.35 + 0.65 * ramp(x, 0.0, (total / 6.0).min(15.0));
        let fin = 1.0 - 0.5 * ramp(x, total - (total / 5.0).min(25.0), total);
        start * fin
    };
    let pan_amp = 40.0 * ramp(width, 0.5, 1.0);
    for (k, layer) in LAYERS.iter().enumerate() {
        let Some(t) = tr[k] else { continue };
        let phase = k as f64 * 0.37;
        let (mut e, mut b, mut pn) = (-1.0, -1.0, -1.0);
        let mut tick = 0;
        while tick < end {
            let l = lv_at(tick);
            let (depth, drift, warmth, brightness) = (l[Dial::Depth.i()], l[Dial::Drift.i()], l[Dial::Warmth.i()], l[Dial::Brightness.i()]);
            let swell = match layer {
                // the drone swelling every 20 to 30 seconds with the drift
                Layer::Drone | Layer::Fifth => 1.0 - 0.45 * drift * (0.5 - 0.5 * wave(tick, 22.0 + 8.0 * (1.0 - drift), phase)),
                // the sub's slow swells, felt more than heard, deeper with the depth
                Layer::Sub => 1.0 - 0.5 * depth * (0.5 - 0.5 * wave(tick, 34.0, 0.0)),
                l if l.pad_like() => 1.0 - 0.2 * drift * (0.5 - 0.5 * wave(tick, 47.0, phase)),
                _ => 1.0,
            };
            let level = match layer {
                Layer::Drone => 0.75 + 0.25 * depth,
                Layer::Fifth => 0.7,
                _ => 1.0,
            };
            let bed_edge = if layer.is_bed() { 1.0 } else { edge(tick) };
            let v = 127.0 * layer.presence(&l) * swell * level * bed_edge;
            let v = if e < 0.0 { v.round() } else { (e + (v - e).clamp(-3.0, 3.0)).round() };
            if v != e {
                w.cc(t, tick, 11, v);
                e = v;
            }
            if layer.synth() {
                let target = match layer {
                    Layer::Drone | Layer::Fifth | Layer::Sub => 64.0 + (0.5 - warmth) * 40.0 + (brightness - 0.5) * 12.0,
                    _ => 64.0 + (brightness - 0.5) * 50.0 + (0.5 - warmth) * 10.0,
                };
                let target = target.clamp(10.0, 118.0);
                let nb = if b < 0.0 { target.round() } else { (b + (target - b).clamp(-2.0, 2.0)).round() };
                if nb != b {
                    w.cc(t, tick, 74, nb);
                    b = nb;
                }
            }
            if pan_amp > 0.0 && layer.pad_like() {
                let target = 64.0 + pan_amp * wave(tick, 50.0 + 6.0 * k as f64, phase);
                let np = if pn < 0.0 { target.round() } else { (pn + (target - pn).clamp(-2.0, 2.0)).round() };
                if np != pn {
                    w.cc(t, tick, 10, np);
                    pn = np;
                }
            }
            tick += q;
        }
    }
    for (i, t) in p.tracks.iter_mut().enumerate() {
        t.notes.append(&mut w.notes[i]);
        t.notes.sort_by_key(|n| (n.start, n.key));
        t.ctrls.append(&mut w.ctrls[i]);
        t.ctrls.sort_by_key(|c| c.tick);
        t.ctrls.retain(|c| c.tick < end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compose::{Style, compose, compose_plan};
    use crate::project::CtrlKind;

    fn piece(seed: u64, c: Controls) -> Project {
        let r = Recipe { style: Style::Fogline, controls: c, ..Recipe::random(seed) };
        compose(&r, Style::Fogline.tempo(), (4, 4), BARS)
    }

    fn names(p: &Project) -> Vec<&str> {
        p.tracks.iter().map(|t| t.name.as_str()).collect()
    }

    fn with(pairs: &[(Dial, u8)]) -> Controls {
        let mut c = Controls::default();
        for (d, v) in pairs {
            c.set(*d, *v);
        }
        c
    }

    /// The base sound: a drone, its fifth and a sub, a pad and the mist above it, tape
    /// hiss; no drums, nothing struck, every note long, soft and in the key; five
    /// sections, about seven minutes.
    #[test]
    fn the_base_sound() {
        for seed in 0..6 {
            let p = piece(seed, Controls::default());
            let secs = p.tick_secs(p.end_tick());
            assert!((360.0..=480.0).contains(&secs), "{secs}");
            assert_eq!(p.sections.len(), 5);
            let have = names(&p);
            for want in ["Drone", "Fifth", "Sub", "Pad", "Mist Pad", "Tape Hiss"] {
                assert!(have.contains(&want), "seed {seed}: {want} in {have:?}");
            }
            for absent in ["Harmonics", "Organ", "Choir", "Crackle", "Drizzle"] {
                assert!(!have.contains(&absent), "seed {seed}: {absent}");
            }
            let r = p.recipe.expect("composed");
            let steps = r.mode.steps();
            let (bar, end) = (p.bar_ticks(), p.end_tick());
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                assert!(t.role != Some(Role::Drums) && !t.source.is_drums());
                for n in &t.notes {
                    assert!(n.len >= 2 * bar || n.end() >= end, "seed {seed} {}: {} ticks", t.name, n.len);
                    assert!(n.vel <= 100);
                    assert!(steps.contains(&((n.key as i32 - r.root as i32).rem_euclid(12) as u8)), "seed {seed} {}: {}", t.name, n.key);
                }
            }
        }
    }

    /// Layer by layer: a dial turned up brings in its layer, turned down takes it out.
    #[test]
    fn dials_build_the_layers() {
        let cases: [(Dial, u8, &str, bool); 9] = [
            (Dial::Depth, 1, "Sub", false),
            (Dial::Density, 1, "Mist Pad", false),
            (Dial::Density, 10, "Harmonics", true),
            (Dial::Brightness, 10, "Air", true),
            (Dial::Organic, 5, "Bowed", true),
            (Dial::Organic, 10, "Choir", true),
            (Dial::Grain, 1, "Tape Hiss", false),
            (Dial::Grain, 10, "Crackle", true),
            (Dial::Wetness, 10, "Drizzle", true),
        ];
        for (d, v, name, present) in cases {
            // (one section, so only the dial counts)
            let c = Controls { sections: 1, ..with(&[(d, v)]) };
            let p = piece(4, c);
            assert_eq!(names(&p).contains(&name), present, "{d:?} {v}: {name} in {:?}", names(&p));
        }
        // density 1: the pad a single tone at a time
        let p = piece(4, Controls { sections: 1, ..with(&[(Dial::Density, 1)]) });
        let pad = p.tracks.iter().find(|t| t.name == "Pad").expect("pad");
        let starts: std::collections::HashSet<u32> = pad.notes.iter().map(|n| n.start).collect();
        assert_eq!(starts.len(), pad.notes.len());
    }

    /// Tension: open fifths, then ninths, then suspensions (a fourth or a second).
    #[test]
    fn tension_colours_the_chords() {
        let ivs = |c: Controls| -> std::collections::HashSet<i32> {
            let p = piece(2, Controls { sections: 1, ..c });
            let pad = p.tracks.iter().find(|t| t.name == "Pad").expect("pad");
            let mut out = std::collections::HashSet::new();
            let mut by: std::collections::BTreeMap<u32, Vec<i32>> = Default::default();
            for n in &pad.notes {
                by.entry(n.start).or_default().push(n.key as i32);
            }
            for keys in by.values() {
                let lo = *keys.iter().min().unwrap_or(&0);
                out.extend(keys.iter().map(|k| k - lo));
            }
            out
        };
        let open = ivs(with(&[(Dial::Tension, 1)]));
        assert!(open.iter().all(|i| [0, 7, 12].contains(i)), "{open:?}");
        let ninths = ivs(with(&[(Dial::Tension, 5)]));
        assert!(ninths.contains(&14), "{ninths:?}");
        let sus = ivs(with(&[(Dial::Tension, 10)]));
        assert!(sus.contains(&5) || sus.contains(&2), "{sus:?}");
    }

    /// The sections: as many as asked; no dial more than two levels from the section
    /// before; a flat tide with no contrast the setting throughout; a bloom fuller in
    /// the middle than at the ends.
    #[test]
    fn sections_follow_the_rules() {
        for n in 1..=8u8 {
            let p = piece(1, Controls { sections: n, ..Controls::default() });
            assert_eq!(p.sections.len(), n as usize);
        }
        for arc in Arc::ALL {
            for contrast in [1, 5, 10] {
                for n in 1..=8 {
                    let c = Controls { sections: n as u8, contrast, arc, ..with(&[(Dial::Density, 9), (Dial::Brightness, 1)]) };
                    let l = section_levels(&c, n, 7);
                    assert_eq!(l.len(), n);
                    for w in l.windows(2) {
                        for (k, (b, a)) in w[1].iter().zip(&w[0]).enumerate() {
                            assert!((b - a).abs() <= 2.0 + 1e-9, "{arc:?} {contrast} {n}: {k}");
                        }
                    }
                    assert!(l.iter().flatten().all(|v| (0.0..=10.0).contains(v)));
                }
            }
        }
        let tide = section_levels(&Controls { contrast: 1, arc: Arc::Tide, ..Controls::default() }, 6, 3);
        for s in &tide {
            assert!((s[Dial::Density.i()] - 5.0).abs() <= 0.2);
        }
        let bloom = section_levels(&Controls { contrast: 8, arc: Arc::Bloom, ..Controls::default() }, 5, 3);
        let d = |i: usize| bloom[i][Dial::Density.i()];
        assert!(d(2) > d(0) + 1.0 && d(2) > d(4) + 1.0, "{bloom:?}");
        let descent = section_levels(&Controls { contrast: 8, arc: Arc::Descent, ..Controls::default() }, 6, 3);
        let b = |i: usize| descent[i][Dial::Brightness.i()];
        assert!(b(0) > b(5) + 2.0, "{descent:?}");
    }

    /// Gradual, with no break: expression moves at most 3 a quaver, brightness and pan
    /// 2, whatever the dials and the arrangement.
    #[test]
    fn nothing_jumps() {
        let mut all_up = Controls { sections: 8, contrast: 10, arc: Arc::Breathing, ..Controls::default() };
        for d in Dial::ALL {
            all_up.set(d, 10);
        }
        let cases = [Controls::default(), all_up, Controls { sections: 3, contrast: 10, arc: Arc::Descent, ..with(&[(Dial::Width, 10)]) }];
        for c in cases {
            for plan in [plan(BARS, &c), vec![(Part::Swell, 12), (Part::Intro, 20), (Part::Fade, 9)]] {
                let r = Recipe { style: Style::Fogline, controls: c, ..Recipe::random(5) };
                let p = compose_plan(&r, 46.0, (4, 4), &plan);
                for t in &p.tracks {
                    for (cc, most) in [(11u8, 3), (74, 2), (10, 2)] {
                        let v: Vec<i16> = t.ctrls.iter().filter(|x| x.kind == CtrlKind::Cc(cc)).map(|x| x.value).collect();
                        assert!(v.windows(2).all(|w| (w[1] - w[0]).abs() <= most), "{} cc{cc}", t.name);
                    }
                }
            }
        }
    }

    /// The same seed with a dial turned keeps its key and its chords' roots: the drone's
    /// note and the pad's lowest notes are where they were.
    #[test]
    fn a_dial_turned_keeps_the_piece() {
        let a = piece(9, Controls::default());
        let b = piece(9, with(&[(Dial::Warmth, 2), (Dial::Space, 10), (Dial::Grain, 9)]));
        let drone = |p: &Project| p.tracks.iter().find(|t| t.name == "Drone").map(|t| t.notes[0].key);
        assert_eq!(drone(&a), drone(&b));
        let roots = |p: &Project| {
            let pad = p.tracks.iter().find(|t| t.name == "Pad").expect("pad");
            let mut by: std::collections::BTreeMap<u32, u8> = Default::default();
            for n in &pad.notes {
                let e = by.entry(n.start).or_insert(n.key);
                *e = (*e).min(n.key);
            }
            by.into_values().map(|k| k % 12).collect::<Vec<_>>()
        };
        assert_eq!(roots(&a), roots(&b));
        assert_ne!(a.fx, b.fx);
    }

    #[test]
    fn controls_read_from_text() {
        let c = Controls::parse("depth=8, bright=2,organic=10,sections=6,contrast=7,arc=dawn").expect("parses");
        assert_eq!((c.get(Dial::Depth), c.get(Dial::Brightness), c.get(Dial::Organic)), (8, 2, 10));
        assert_eq!((c.sections(), c.contrast(), c.arc), (6, 7, Arc::Dawn));
        assert_eq!(Controls::parse("brightness=4").map(|c| c.get(Dial::Brightness)), Ok(4));
        assert!(Controls::parse("depth=11").is_err());
        assert!(Controls::parse("loudness=3").is_err());
        assert_eq!(Controls::parse(""), Ok(Controls::default()));
    }

    /// Any arrangement and metre: the length exactly, and sound in every section.
    #[test]
    fn any_arrangement() {
        for (meter, bars) in [((4, 4), 9), ((3, 4), 24), ((6, 8), 17), ((4, 4), 3), ((4, 4), 120)] {
            let p = compose(&Recipe { style: Style::Fogline, ..Recipe::random(7) }, 46.0, meter, bars);
            assert_eq!(p.bars(), bars.max(2));
            for (a, z) in p.block_ticks() {
                assert!(p.tracks.iter().any(|t| t.notes.iter().any(|n| n.start < z && n.end() > a)), "{meter:?} {bars}");
            }
        }
    }
}
