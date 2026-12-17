//! Mistlight (D61): a calm, comforting ambient drone for still, black-and-white
//! photographs of fog: standing in mist at dawn, wrapped in a warm blanket. No rhythm,
//! no percussion and no melody to follow (48 bpm, nothing on the beat), F major kept
//! soft with open tenths, added seconds and suspended chords, and change over many
//! seconds rather than bars: filter swells and layers fading in and out. Choosing it
//! sets 80 bars, six minutes and forty seconds.
//!
//! A deep, warm analogue drone on the root, its filter breathing over minutes, the fifth
//! fading in and out over it; a warm pad of detuned saws holding each chord for
//! forty seconds, dissolving into the next, its filter swelling into the middle of each; a
//! hollow, breathy haze above, coming and going; soft bowed strings, long overlapping
//! notes on the chord's tones, and a cello low beneath them in the middle of the piece;
//! faint, distant shimmer of an airy choir high up and a shimmering reverb; the hiss and
//! wow of old tape over it all. Nothing struck, nothing bright: every note fades in, and
//! they overlap.
//!
//! Loop-friendly: it starts and ends on the tonic with the same layers at the same
//! level (the drones and a little of the pad, quiet), every slow swell turning a whole
//! number of times across the piece, so the end flows back into the start.
//!
//! Haar (D63), its variation: the cold sea fog that rolls in off the coast at dawn. The
//! same slow, beatless way of moving, in E♭ Lydian at 44 bpm (seven minutes and a
//! quarter): a deep basalt drone and a choir drone on its fifth, an ashen grey pad, a
//! breath of voices, violas bowing low, a French horn far off across the water swelling
//! and fading in the middle, faint dark glass high above, and a sea breeze under the
//! tape's hiss.

use dd_dsp::fx::{EchoTime, Interval, Space};
use dd_dsp::kit::fx;
use dd_dsp::patch::by_name;
use dd_dsp::sampler::KitKind;

use crate::canopy::AMBIENT_FONT;
use crate::compose::{Recipe, near};
use crate::demo::GM_FONT;
use crate::nebula::{Writer, envelopes, ramp};
use crate::palette::Role;
use crate::project::{PPQ, Part, Project, Source, Strip, Track};
use crate::rng::Rng;
use crate::strata::Chord;

/// The length choosing it sets: ten chords, six minutes and forty seconds at its tempo.
pub(crate) const BARS: u32 = 80;

/// The usual arrangement, slow in every part: the drones and pad out of the quiet, the
/// haze and bowing, the fullest with the cello and shimmer, thinning, and back to the
/// drones and pad as they began.
pub(crate) fn plan(bars: u32) -> Vec<(Part, u32)> {
    let parts = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];
    let lens: [u32; 5] = if bars >= 40 { [8, 16, 24, 16, 16] } else { [2, 4, 4, 4, 4] };
    let lens = crate::project::share_bars(&lens, bars.max(2));
    parts.into_iter().zip(lens).filter(|(_, n)| *n > 0).collect()
}

/// Soft chords, nothing leaning anywhere: the tonic as an open tenth or with its second,
/// the subdominant open or with its major seventh, the relative minor and the
/// supertonic as minor tenths, the dominant only suspended.
const I10: Chord = Chord { root: 0, ivs: &[0, 7, 16] };
const I2: Chord = Chord { root: 0, ivs: &[0, 2, 7] };
const IV10: Chord = Chord { root: 5, ivs: &[0, 7, 16] };
const IV7: Chord = Chord { root: 5, ivs: &[0, 4, 11] };
const VI10: Chord = Chord { root: 9, ivs: &[0, 7, 15] };
const II10: Chord = Chord { root: 2, ivs: &[0, 7, 15] };
const V4: Chord = Chord { root: 7, ivs: &[0, 5, 7] };

/// Forty seconds a chord, the tonic never far.
const PROGS: [[Chord; 4]; 5] =
    [[IV10, I2, VI10, IV7], [VI10, IV10, I2, V4], [IV7, VI10, II10, I2], [I2, IV10, VI10, V4], [II10, IV7, I2, VI10]];

/// Haar's chords, in Lydian: the major supertonic (the raised fourth's pale light) as an
/// open tenth, the mediant, submediant and leading note as minor tenths, the dominant
/// with its second, nothing leaning anywhere.
const II_MAJ10: Chord = Chord { root: 2, ivs: &[0, 7, 16] };
const III10: Chord = Chord { root: 4, ivs: &[0, 7, 15] };
const V2: Chord = Chord { root: 7, ivs: &[0, 2, 7] };
const VII10: Chord = Chord { root: 11, ivs: &[0, 7, 15] };
const HAAR_PROGS: [[Chord; 4]; 5] = [
    [II_MAJ10, VI10, III10, I2],
    [VI10, II_MAJ10, V2, I2],
    [III10, VI10, II_MAJ10, V2],
    [I2, II_MAJ10, VII10, VI10],
    [II_MAJ10, III10, VI10, I2],
];

/// Haar's sea breeze, a bed beside the tape's hiss.
const BREEZE: &str = "Sea Breeze";

/// One of the mist's variations: its chords, where each layer sits, its instruments
/// and its space.
pub(crate) struct Mist {
    /// Names its random streams.
    name: &'static str,
    progs: &'static [[Chord; 4]; 5],
    /// Near which keys each layer plays: the drone, the fifth, the pad's three tones,
    /// the haze, the bowing, the cello (or horn) and the shimmer's two.
    drone: i32,
    fifth: i32,
    pad: [i32; 3],
    haze: [i32; 3],
    bowed: [i32; 4],
    cello: i32,
    shimmer: [i32; 2],
    tracks: fn(&mut Project) -> [usize; 8],
    space: fn(&mut Project),
}

pub(crate) const MISTLIGHT: Mist = Mist {
    name: "mist",
    progs: &PROGS,
    drone: 41,
    fifth: 48,
    pad: [53, 60, 64],
    haze: [67, 69, 72],
    bowed: [57, 60, 62, 64],
    cello: 45,
    shimmer: [76, 83],
    tracks,
    space,
};

pub(crate) const HAAR: Mist = Mist {
    name: "haar",
    progs: &HAAR_PROGS,
    drone: 39,
    fifth: 46,
    pad: [51, 58, 62],
    haze: [63, 65, 67],
    bowed: [53, 55, 58, 60],
    cello: 51,
    shimmer: [79, 86],
    tracks: haar_tracks,
    space: haar_space,
};

/// Bars a chord lasts (40 s at 48 bpm; a power of two, so images can change with them).
const CHORD_BARS: u32 = 8;

/// The layers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Drone,
    Fifth,
    Pad,
    Haze,
    Bowed,
    Cello,
    Shimmer,
    Hiss,
}

const LAYERS: [Layer; 8] = [Layer::Drone, Layer::Fifth, Layer::Pad, Layer::Haze, Layer::Bowed, Layer::Cello, Layer::Shimmer, Layer::Hiss];

/// Where the drones and pad rest at the very start and end, so the end meets the start.
const REST: [f64; 3] = [0.4, 0.3, 0.35];

/// How present a layer is `u` of the way through a section of this part.
fn presence(layer: Layer, part: Part, u: f64) -> f64 {
    use Layer::*;
    match (part, layer) {
        (_, Hiss) => 1.0,
        (Part::Intro, Drone) => REST[0] + (1.0 - REST[0]) * ramp(u, 0.0, 0.5),
        (Part::Intro, Fifth) => REST[1] + (0.8 - REST[1]) * ramp(u, 0.2, 0.8),
        (Part::Intro, Pad) => REST[2] + (0.8 - REST[2]) * ramp(u, 0.2, 1.0),
        (Part::Intro, Haze) => 0.4 * ramp(u, 0.6, 1.0),
        (Part::Intro, _) => 0.0,
        (Part::Neon, Pad) => 0.8 + 0.2 * u,
        (Part::Neon, Haze) => 0.4 + 0.5 * ramp(u, 0.0, 0.6),
        (Part::Neon, Bowed) => 0.7 * ramp(u, 0.3, 1.0),
        (Part::Neon, Cello | Shimmer) => 0.0,
        (Part::Neon, _) => 1.0,
        (Part::Swell, Bowed) => 0.7 + 0.3 * u,
        (Part::Swell, Cello) => ramp(u, 0.2, 0.7),
        (Part::Swell, Shimmer) => 0.7 * ramp(u, 0.4, 1.0),
        (Part::Swell, Haze) => 0.9 - 0.3 * ramp(u, 0.5, 1.0),
        (Part::Swell, _) => 1.0,
        (Part::NightShift, Haze) => 0.6 + 0.3 * ramp(u, 0.4, 1.0),
        (Part::NightShift, Cello) => 1.0 - ramp(u, 0.6, 1.0),
        (Part::NightShift, Shimmer) => 0.7 * (1.0 - ramp(u, 0.5, 1.0)),
        (Part::NightShift, Bowed) => 1.0 - 0.4 * ramp(u, 0.5, 1.0),
        (Part::NightShift, _) => 1.0,
        (Part::Fade, Drone) => 1.0 - (1.0 - REST[0]) * ramp(u, 0.5, 1.0),
        (Part::Fade, Fifth) => 0.8 - (0.8 - REST[1]) * ramp(u, 0.2, 0.9),
        (Part::Fade, Pad) => 1.0 - (1.0 - REST[2]) * ramp(u, 0.3, 1.0),
        (Part::Fade, Haze) => 0.9 * (1.0 - ramp(u, 0.0, 0.5)),
        (Part::Fade, Bowed) => 0.6 * (1.0 - ramp(u, 0.0, 0.5)),
        (Part::Fade, _) => 0.0,
    }
}

/// How fully it plays: rising a little to the middle and settling back as it began.
fn intensity(part: Part, u: f64) -> f64 {
    match part {
        Part::Intro => 0.3 + 0.05 * u,
        Part::Neon => 0.35 + 0.15 * u,
        Part::Swell => 0.5 + 0.15 * u,
        Part::NightShift => 0.65 - 0.15 * u,
        Part::Fade => 0.5 - 0.2 * u,
    }
}

/// Mistlight's instruments: the drones centred, the pad and haze wide, the strings and
/// cello warm and dulled, the shimmer high, faint and wide, deep in the reverb; the
/// tape's hiss (a bed of ambience) under everything.
fn tracks(p: &mut Project) -> [usize; 8] {
    let s = Strip::default();
    let mut add = |name: &str, role: Role, source: Source, strip: Strip| {
        let i = p.tracks.len();
        p.tracks.push(Track { strip, role: Some(role), ..Track::new(name, source, i) });
        i
    };
    let synth = |name: &str| Source::Synth(by_name(name));
    let gm = |program: u8, name: &str| Source::SoundFont { font: GM_FONT.into(), bank: 0, program, name: name.into() };
    [
        add("Drone", Role::Drone, synth("Loam Drone"), Strip { reverb: 0.35, width: 1.2, gain_db: -3.0, high_cut: 2500.0, ..s }),
        add("Fifth", Role::Drone, synth("Still Drone"), Strip { reverb: 0.45, width: 1.3, gain_db: -7.0, ..s }),
        add("Warm Pad", Role::Pad, synth("Amber Pad"), Strip { reverb: 0.6, width: 1.7, gain_db: -13.0, high_cut: 4500.0, ..s }),
        add(
            "Haze",
            Role::Pad,
            synth("Tape Flute Pad"),
            Strip { reverb: 0.7, width: 1.8, pan: 0.1, gain_db: -10.0, low_cut: 200.0, high_cut: 3500.0, ..s },
        ),
        add(
            "Bowed",
            Role::Strings,
            gm(49, "Slow Strings"),
            Strip { reverb: 0.65, width: 1.6, pan: -0.15, gain_db: -3.0, low_cut: 150.0, high_cut: 3500.0, ..s },
        ),
        add("Cello", Role::Strings, gm(42, "Cello"), Strip { reverb: 0.55, pan: 0.2, gain_db: -5.0, high_cut: 2500.0, ..s }),
        add(
            "Shimmer",
            Role::Pad,
            Source::SoundFont { font: AMBIENT_FONT.into(), bank: 0, program: 91, name: "Airy Choir".into() },
            Strip { reverb: 0.85, width: 1.9, gain_db: -8.0, low_cut: 600.0, high_cut: 5000.0, ..s },
        ),
        add("Tape Hiss", Role::City, Source::Kit(KitKind::CityFx), Strip { reverb: 0.0, gain_db: -4.0, high_cut: 7000.0, ..s }),
    ]
}

/// Haar's instruments: a deep drone and a choir on its fifth, a grey pad wide, a breath
/// of voices, violas low and dulled, a horn far off (dark, and deep in the reverb),
/// faint dark glass high and wide; the tape's hiss and a sea breeze (beds of ambience)
/// under everything. The layers keep Mistlight's names where they do the same work.
fn haar_tracks(p: &mut Project) -> [usize; 8] {
    let s = Strip::default();
    let mut add = |name: &str, role: Role, source: Source, strip: Strip| {
        let i = p.tracks.len();
        p.tracks.push(Track { strip, role: Some(role), ..Track::new(name, source, i) });
        i
    };
    let synth = |name: &str| Source::Synth(by_name(name));
    let gm = |program: u8, name: &str| Source::SoundFont { font: GM_FONT.into(), bank: 0, program, name: name.into() };
    let tr = [
        add("Drone", Role::Drone, synth("Basalt Drone"), Strip { reverb: 0.4, width: 1.2, gain_db: -4.0, high_cut: 2200.0, ..s }),
        add("Fifth", Role::Drone, synth("Choir Drone"), Strip { reverb: 0.5, width: 1.4, gain_db: -9.0, high_cut: 3500.0, ..s }),
        add("Grey Pad", Role::Pad, synth("Ashen Pad"), Strip { reverb: 0.6, width: 1.8, gain_db: -18.0, high_cut: 4000.0, ..s }),
        add(
            "Voices",
            Role::Pad,
            synth("Breath Choir"),
            Strip { reverb: 0.75, width: 1.8, pan: -0.1, gain_db: -10.0, low_cut: 180.0, high_cut: 3500.0, ..s },
        ),
        add(
            "Violas",
            Role::Strings,
            gm(49, "Slow Strings"),
            Strip { reverb: 0.65, width: 1.5, pan: 0.15, gain_db: 3.0, low_cut: 120.0, high_cut: 3000.0, ..s },
        ),
        add(
            "Far Horn",
            Role::Brass,
            gm(60, "French Horn"),
            Strip { reverb: 0.9, width: 1.3, pan: -0.25, gain_db: -2.0, low_cut: 120.0, high_cut: 1600.0, ..s },
        ),
        add(
            "Glass",
            Role::Pad,
            synth("Dark Glass Pad"),
            Strip { reverb: 0.85, width: 1.9, gain_db: -19.0, low_cut: 700.0, high_cut: 5500.0, ..s },
        ),
        add("Tape Hiss", Role::City, Source::Kit(KitKind::CityFx), Strip { reverb: 0.0, gain_db: -6.0, high_cut: 6000.0, ..s }),
    ];
    // (its note is written with the hiss's)
    add(BREEZE, Role::City, Source::Kit(KitKind::CityFx), Strip { reverb: 0.25, width: 1.6, gain_db: -10.0, high_cut: 5000.0, ..s });
    tr
}

/// Mistlight's space: a long, warm, dark cathedral with a faint shimmer high in it;
/// worn tape over all.
fn space(p: &mut Project) {
    p.fx.space = Space::Cathedral;
    p.fx.size = 0.9;
    p.fx.tone = 0.3;
    p.fx.motion = 0.4;
    p.fx.predelay = 0.06;
    p.fx.low_cut = 0.4;
    p.fx.width = 1.0;
    p.fx.duck = 0.0;
    p.fx.shimmer = 0.18;
    p.fx.shimmer_detune = 0.15;
    p.fx.shimmer_interval = Interval::OctaveUp;
    p.fx.freeze = false;
    p.fx.ensemble = 0.15;
    p.fx.drift = 0.0;
    p.fx.detune = 0.0;
    p.fx.tape = 0.3;
    p.fx.echo.time = EchoTime::Half;
    p.fx.echo.feedback = 0.3;
    p.fx.echo.tone = 0.2;
    p.fx.echo.ping_pong = true;
    p.fx.echo.to_reverb = 0.8;
    p.fx.echo.wow = 0.2;
    p.master_db = 9.0;
}

/// Haar's: Mistlight's cathedral larger and darker, the shimmer fainter and a fifth up,
/// the tape a little less worn.
fn haar_space(p: &mut Project) {
    space(p);
    p.fx.size = 1.0;
    p.fx.tone = 0.22;
    p.fx.motion = 0.5;
    p.fx.predelay = 0.08;
    p.fx.shimmer = 0.12;
    p.fx.shimmer_interval = Interval::FifthUp;
    p.fx.ensemble = 0.2;
    p.fx.tape = 0.22;
    p.master_db = 12.0;
}

/// Write Mistlight into `p`: its instruments, its mix and its notes.
pub(crate) fn write(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], density: f64) {
    write_mist(&MISTLIGHT, p, r, secs, density);
}

/// Write Haar into `p`.
pub(crate) fn write_haar(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], density: f64) {
    write_mist(&HAAR, p, r, secs, density);
}

fn write_mist(m: &Mist, p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], _density: f64) {
    p.tracks.clear();
    let tr = (m.tracks)(p);
    (m.space)(p);

    let bar = p.bar_ticks();
    let q = PPQ / 2;
    let end = secs.last().map_or(bar, |s| s.2);
    let secs_per_tick = 60.0 / p.bpm / PPQ as f64;
    let stream = |what: &str| Rng::stream(r.seed, &format!("{}-{what}", m.name));
    let mut hr = stream("harmony");
    let prog = *hr.pick(m.progs);
    let mut br = stream("bowing");
    let mut zr = stream("haze");
    let mut w = Writer { notes: vec![Vec::new(); p.tracks.len()], ctrls: vec![Vec::new(); p.tracks.len()], end, touch: stream("touch") };
    let root = r.root as i32;
    let pitch = |rel_pc: i32, target: i32| near(((root + rel_pc).rem_euclid(12)) as u8, target) as i32;
    let [drone, fifth, pad, haze, bowed, cello, shimmer, hiss] = tr;

    let (env, force) = envelopes::<8>(secs, end, q, |l, part, u| presence(LAYERS[l], part, u), intensity);
    let nq = env.len();
    let at = |t: u32| ((t / q) as usize).min(nq.saturating_sub(1));
    let pres = |layer: Layer, t: u32| env[at(t)][LAYERS.iter().position(|l| *l == layer).unwrap_or(0)];
    let inten = |t: u32| force[at(t)];
    let vel = |base: f64, t: u32| base * (0.85 + 0.15 * inten(t));

    // the drone, its fifth and the tape's hiss: held from first to last, one note each
    w.note(drone, 0, end, pitch(0, m.drone), 88.0);
    w.note(fifth, 0, end, pitch(7, m.fifth), 76.0);
    w.note(hiss, 0, end, fx::TAPE_HISS as i32, 40.0);
    if let Some(breeze) = p.tracks.iter().position(|t| t.name == BREEZE) {
        w.note(breeze, 0, end, fx::BREEZE as i32, 44.0);
    }

    // the chords, forty seconds each, counted through the piece, the tonic first and
    // last; each held a bar and a half into the next so they dissolve into one another
    let chord_ticks = CHORD_BARS * bar;
    let n_chords = end.div_ceil(chord_ticks);
    let chord_at = |k: u32| if k == 0 || k + 1 == n_chords { I10 } else { prog[(k as usize - 1) % 4] };
    let overlap = bar * 3 / 2;
    for k in 0..n_chords {
        let a = k * chord_ticks;
        let chord = chord_at(k);
        let pcs = chord.pcs();
        let len = (chord_ticks + overlap).min(end - a);
        // the warm pad: always there, if only a little
        for (j, &pc) in pcs.iter().enumerate() {
            w.note(pad, a, len, pitch(pc, m.pad[j.min(2)]), vel(62.0, a));
        }
        // the haze: one or two of the chord's tones above, drifting in after the chord
        if pres(Layer::Haze, a + bar) > 0.05 {
            let t = a + zr.range(0, (bar * 2) as i32) as u32;
            let n = zr.range(1, 2) as usize;
            for &pc in pcs.iter().rev().take(n) {
                let l = (zr.range(4, 6) as u32 * bar).min(end.saturating_sub(t));
                w.note(haze, t, l, pitch(pc, *zr.pick(&m.haze)), vel(56.0, t));
            }
        }
        // the bowing: two long notes on the chord's tones, one after the other, overlapping
        if pres(Layer::Bowed, a + bar) > 0.05 {
            let mut t = a + br.range(0, bar as i32) as u32;
            for _ in 0..2 {
                if t >= end {
                    break;
                }
                let l = (br.range(3, 5) as u32 * bar).min(end - t);
                let pc = *br.pick(&pcs);
                w.note(bowed, t, l, pitch(pc, *br.pick(&m.bowed)), vel(52.0, t));
                t += br.range(2, 3) as u32 * bar + br.range(0, PPQ as i32) as u32;
            }
        }
        // the cello: the root or fifth, low, the length of the chord
        if pres(Layer::Cello, a + bar) > 0.05 {
            let pc = if br.chance(0.7) { chord.root } else { chord.root + 7 };
            w.note(cello, a + bar / 2, len.saturating_sub(bar / 2), pitch(pc, m.cello), vel(50.0, a));
        }
        // the shimmer: root and fifth high above, while it is there
        if pres(Layer::Shimmer, a + 2 * bar) > 0.05 {
            w.note(shimmer, a, len, pitch(chord.root, m.shimmer[0]), vel(52.0, a));
            w.note(shimmer, a, len, pitch(chord.root + 7, m.shimmer[1]), vel(48.0, a));
        }
    }

    // expression and filters a quaver at a time. Every slow wave turns a whole number of
    // times over the piece, so the end is where the start was: the fifth fading in and
    // out; the drone's filter breathing; the pad's filter swelling into the middle of
    // each chord and rising with the piece; the haze's colour wandering
    let frac = |t: u32| t as f64 / end.max(1) as f64;
    let wave = |t: u32, turns: f64, phase: f64| ((frac(t) * turns + phase) * std::f64::consts::TAU).sin();
    let turns_for = |period_secs: f64| (end as f64 * secs_per_tick / period_secs).round().max(1.0);
    // whatever the sections, the first and last half minute or so settle every layer to
    // where the piece rests at both ends (evenly, and done a few seconds before the end,
    // so the smoothing keeps up), so it loops in any arrangement
    let total = end as f64 * secs_per_tick;
    let edge_secs = (total / 4.0).min(40.0);
    let settle = (total / 20.0).min(4.0);
    let lin = |x: f64, a: f64, b: f64| ((x - a) / (b - a)).clamp(0.0, 1.0);
    let edge = |t: u32| {
        let x = t as f64 * secs_per_tick;
        lin(x, 0.0, edge_secs) * (1.0 - lin(x, total - edge_secs - settle, total - settle))
    };
    let at_rest = |layer: Layer, v: f64, t: u32| match layer {
        Layer::Drone => REST[0] + (v - REST[0]) * edge(t),
        Layer::Fifth => REST[1] + (v - REST[1]) * edge(t),
        Layer::Pad => REST[2] + (v - REST[2]) * edge(t),
        _ => v * edge(t),
    };
    let (t_fifth, t_drone, t_haze, t_bow) = (turns_for(110.0), turns_for(75.0), turns_for(60.0), turns_for(45.0));
    for (ti, layer) in LAYERS.iter().enumerate() {
        let track = tr[ti];
        if *layer == Layer::Hiss {
            continue;
        }
        let (mut l11, mut l74) = (-1.0, -1.0);
        let mut t = 0;
        while t < end {
            let base = at_rest(*layer, pres(*layer, t), t);
            let v = match layer {
                // the fifth in and out (never quite gone), at rest where it began
                Layer::Fifth => 127.0 * base * (0.55 + 0.45 * (0.5 - 0.5 * wave(t, t_fifth, 0.0))),
                Layer::Bowed => 127.0 * base * (0.8 + 0.2 * wave(t, t_bow, 0.25)),
                _ => 127.0 * base * (0.85 + 0.15 * inten(t)),
            };
            let v = if l11 < 0.0 { v.round() } else { (l11 + (v - l11).clamp(-3.0, 3.0)).round() };
            if v != l11 {
                w.cc(track, t, 11, v);
                l11 = v;
            }
            let chord_u = (t % chord_ticks) as f64 / chord_ticks as f64;
            let b = match layer {
                Layer::Drone => Some(55.0 + 5.0 * wave(t, t_drone, 0.0) + 6.0 * inten(t)),
                Layer::Pad => Some(36.0 + 18.0 * inten(t) + 10.0 * (chord_u * std::f64::consts::PI).sin()),
                Layer::Haze => Some(48.0 + 8.0 * wave(t, t_haze, 0.4)),
                _ => None,
            };
            if let Some(b) = b {
                let b = if l74 < 0.0 { b.round() } else { (l74 + (b - l74).clamp(-2.0, 2.0)).round() }.clamp(0.0, 127.0);
                if b != l74 {
                    w.cc(track, t, 74, b);
                    l74 = b;
                }
            }
            t += q;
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
    use crate::compose::{Mode, Style, compose};
    use crate::project::CtrlKind;

    fn piece(seed: u64, bars: u32) -> Project {
        let mut r = Recipe { style: Style::Mistlight, ..Recipe::random(seed) };
        Style::Mistlight.settle(&mut r);
        compose(&r, Style::Mistlight.tempo(), (4, 4), bars)
    }

    fn track<'a>(p: &'a Project, name: &str) -> &'a Track {
        p.tracks.iter().find(|t| t.name == name).unwrap_or_else(|| panic!("{name}"))
    }

    /// Five to eight minutes in F major; no drums, nothing struck; the drones one note
    /// each from first to last; the tape's hiss a bed; the chords forty seconds apart.
    #[test]
    fn over_six_minutes_of_mist() {
        for seed in 0..6 {
            let p = piece(seed, BARS);
            let secs = p.tick_secs(p.end_tick());
            assert!((300.0..=480.0).contains(&secs), "{secs}");
            assert_eq!(p.recipe.map(|r| (r.root, r.mode)), Some((5, Mode::Major)));
            assert!(p.tracks.iter().all(|t| t.role != Some(Role::Drums) && !t.source.is_drums()));
            for name in ["Drone", "Fifth"] {
                let t = track(&p, name);
                assert_eq!(t.notes.len(), 1, "{name}");
                assert_eq!((t.notes[0].start, t.notes[0].end()), (0, p.end_tick()), "{name}");
            }
            assert!(p.tracks.iter().any(|t| t.ambience && t.name == "Tape Hiss"));
            let bar = p.bar_ticks();
            assert!(track(&p, "Warm Pad").notes.iter().all(|n| n.start % (CHORD_BARS * bar) == 0));
        }
    }

    /// No melody to follow and nothing sudden: every note at least two bars (ten
    /// seconds) long except where the piece ends, and soft.
    #[test]
    fn long_soft_notes_only() {
        for seed in 0..10 {
            let p = piece(seed, BARS);
            let (bar, end) = (p.bar_ticks(), p.end_tick());
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                for n in &t.notes {
                    assert!(n.len >= 2 * bar || n.end() >= end, "seed {seed} {}: a note of {} ticks", t.name, n.len);
                    assert!(n.vel <= 100, "seed {seed} {}: velocity {}", t.name, n.vel);
                }
            }
        }
    }

    /// Every tuned note in F major.
    #[test]
    fn in_the_key() {
        for seed in 0..10 {
            let p = piece(seed, BARS);
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                for n in &t.notes {
                    let pc = (n.key as i32 - 5).rem_euclid(12);
                    assert!([0, 2, 4, 5, 7, 9, 11].contains(&pc), "seed {seed} {}: {}", t.name, n.key);
                }
            }
        }
    }

    /// Loop-friendly: the tonic at both ends, and each track's expression and filter at
    /// the end within a little of where they started.
    #[test]
    fn the_end_meets_the_start() {
        for seed in 0..6 {
            let p = piece(seed, BARS);
            let end = p.end_tick();
            let pad = track(&p, "Warm Pad");
            let first: Vec<u8> = pad.notes.iter().filter(|n| n.start == 0).map(|n| n.key % 12).collect();
            let last_start = pad.notes.iter().map(|n| n.start).max().unwrap_or(0);
            let last: Vec<u8> = pad.notes.iter().filter(|n| n.start == last_start).map(|n| n.key % 12).collect();
            assert_eq!(first, last, "seed {seed}");
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                for cc in [11, 74] {
                    let vals: Vec<&crate::project::Ctrl> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(cc)).collect();
                    if let (Some(a), Some(z)) = (vals.first(), vals.last()) {
                        assert!(a.tick == 0 && z.tick < end);
                        assert!((a.value - z.value).abs() <= 10, "seed {seed} {} cc{cc}: {} to {}", t.name, a.value, z.value);
                    }
                }
            }
        }
    }

    /// Loop-friendly in any arrangement (choosing a style keeps the piece's sections):
    /// expression and filters end within a little of where they start.
    #[test]
    fn loops_in_any_arrangement() {
        use crate::compose::compose_plan;
        let plans: Vec<Vec<(Part, u32)>> = vec![
            vec![(Part::Neon, 4), (Part::Swell, 8), (Part::NightShift, 8), (Part::Fade, 60)],
            vec![(Part::Swell, 40), (Part::NightShift, 40)],
            vec![(Part::Intro, 8), (Part::Neon, 8)],
        ];
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::Mistlight, ..Recipe::random(i as u64) }, 48.0, (4, 4), plan);
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                for cc in [11, 74] {
                    let v: Vec<i16> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(cc)).map(|c| c.value).collect();
                    if let (Some(a), Some(z)) = (v.first(), v.last()) {
                        assert!((a - z).abs() <= 10, "{plan:?} {} cc{cc}: {a} to {z}", t.name);
                    }
                }
            }
        }
    }

    /// Nothing changes suddenly: expression moves at most 3 a quaver, in any order.
    #[test]
    fn no_sudden_changes_in_any_order() {
        use crate::compose::{compose_plan, random_plan};
        let mut plans: Vec<Vec<(Part, u32)>> = vec![
            [Part::Intro, Part::NightShift, Part::Neon, Part::Fade].iter().map(|p| (*p, 16)).collect(),
            [Part::Swell, Part::Fade, Part::Intro, Part::NightShift].iter().map(|p| (*p, 12)).collect(),
        ];
        for seed in 0..6 {
            let r = Recipe { style: Style::Mistlight, ..Recipe::random(seed) };
            plans.push(random_plan(&r, 48.0, (4, 4), BARS));
        }
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::Mistlight, ..Recipe::random(i as u64) }, 48.0, (4, 4), plan);
            for t in &p.tracks {
                for cc in [11, 74] {
                    let v: Vec<i16> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(cc)).map(|c| c.value).collect();
                    assert!(v.windows(2).all(|w| (w[1] - w[0]).abs() <= 3), "{plan:?} {} cc{cc}", t.name);
                }
            }
        }
    }

    /// Any arrangement and metre: the length exactly, and sound in every section.
    #[test]
    fn any_arrangement() {
        for (meter, bars) in [((4, 4), 9), ((3, 4), 24), ((6, 8), 17), ((5, 4), 33), ((4, 4), 3), ((15, 8), 20), ((4, 4), 120)] {
            let p = compose(&Recipe { style: Style::Mistlight, ..Recipe::random(7) }, 48.0, meter, bars);
            assert_eq!(p.bars(), bars.max(2));
            for (a, z) in p.block_ticks() {
                assert!(p.tracks.iter().any(|t| t.notes.iter().any(|n| n.start < z && n.end() > a)), "{meter:?} {bars}");
            }
        }
    }

    fn haar(seed: u64, bars: u32) -> Project {
        let mut r = Recipe { style: Style::Haar, ..Recipe::random(seed) };
        Style::Haar.settle(&mut r);
        compose(&r, Style::Haar.tempo(), (4, 4), bars)
    }

    /// Haar: five to eight minutes in E♭ Lydian, every note in it, long and soft; the
    /// drones held throughout; the hiss and sea breeze beds; the horn only in the middle.
    #[test]
    fn haar_is_sea_fog() {
        for seed in 0..8 {
            let p = haar(seed, BARS);
            let (bar, end) = (p.bar_ticks(), p.end_tick());
            let secs = p.tick_secs(end);
            assert!((300.0..=480.0).contains(&secs), "{secs}");
            assert_eq!(p.recipe.map(|r| (r.root, r.mode)), Some((3, Mode::Lydian)));
            assert!(p.tracks.iter().all(|t| t.role != Some(Role::Drums) && !t.source.is_drums()));
            for name in ["Drone", "Fifth"] {
                let t = track(&p, name);
                assert_eq!((t.notes.len(), t.notes[0].start, t.notes[0].end()), (1, 0, end), "{name}");
            }
            for bed in ["Tape Hiss", BREEZE] {
                assert!(p.tracks.iter().any(|t| t.ambience && t.name == bed), "{bed}");
            }
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                for n in &t.notes {
                    let pc = (n.key as i32 - 3).rem_euclid(12);
                    assert!([0, 2, 4, 6, 7, 9, 11].contains(&pc), "seed {seed} {}: {}", t.name, n.key);
                    assert!(n.len >= 2 * bar || n.end() >= end, "seed {seed} {}: {} ticks", t.name, n.len);
                    assert!(n.vel <= 100);
                }
            }
            let horn = track(&p, "Far Horn");
            assert!(horn.notes.iter().all(|n| n.start > end / 5 && n.start < end * 4 / 5), "seed {seed}");
        }
    }

    /// Haar loops too, in any arrangement, and nothing in it changes suddenly.
    #[test]
    fn haar_loops_and_never_jumps() {
        use crate::compose::{compose_plan, random_plan};
        let mut plans: Vec<Vec<(Part, u32)>> = vec![plan(BARS), vec![(Part::Swell, 40), (Part::NightShift, 40)]];
        plans.push(random_plan(&Recipe { style: Style::Haar, ..Recipe::random(3) }, 44.0, (4, 4), BARS));
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::Haar, ..Recipe::random(i as u64) }, 44.0, (4, 4), plan);
            let pad = track(&p, "Grey Pad");
            let last = pad.notes.iter().map(|n| n.start).max().unwrap_or(0);
            let keys = |at: u32| pad.notes.iter().filter(|n| n.start == at).map(|n| n.key % 12).collect::<Vec<_>>();
            assert_eq!(keys(0), keys(last));
            for t in p.tracks.iter().filter(|t| !t.ambience) {
                for cc in [11, 74] {
                    let v: Vec<i16> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(cc)).map(|c| c.value).collect();
                    assert!(v.windows(2).all(|w| (w[1] - w[0]).abs() <= 3), "{plan:?} {} cc{cc}", t.name);
                    if let (Some(a), Some(z)) = (v.first(), v.last()) {
                        assert!((a - z).abs() <= 10, "{plan:?} {} cc{cc}: {a} to {z}", t.name);
                    }
                }
            }
        }
    }
}
