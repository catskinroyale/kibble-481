//! Deep Field (D46): a space drone score, floating in the dark between stars, quiet and
//! weightless, something vast just out of view; soothing, not menacing. No perceptible
//! tempo (40 bpm, and nothing on the beat), D minor kept on the root and fifth with
//! suspended chords that never resolve, and change over minutes rather than bars: long
//! enough for sleep, focus or the background (choosing it sets 100 bars, ten minutes).
//!
//! A deep sub-bass drone on the root, a sine under a softly filtered triangle, its filter
//! swept over more than a minute, the fifth fading in and out beneath it now and then;
//! a breathy hum far down, its colour wandering; a dark, glassy pad of detuned saws behind
//! a closed filter swelling in over eight seconds and dissolving; very low, high above, an
//! airy choir like distant starlight; faint signals, single notes or a fifth from a soft
//! sine, with long gaps and no pattern; a smooth dust of glass grains deep in a wide,
//! slowly shimmering reverb; and once every few minutes a far transmission, a tone gliding
//! slowly up or down. Nothing struck: every note fades in, and they overlap.

use dd_dsp::fx::{EchoTime, Interval, Space};
use dd_dsp::kit::fx;
use dd_dsp::patch::by_name;
use dd_dsp::sampler::KitKind;

use crate::canopy::AMBIENT_FONT;
use crate::compose::{Recipe, near};
use crate::nebula::{Writer, envelopes, ramp};
use crate::palette::Role;
use crate::project::{Ctrl, CtrlKind, PPQ, Part, Project, Source, Strip, Track};
use crate::rng::Rng;
use crate::strata::Chord;

/// The sounds added to the palette for Deep Field: the other styles leave them out of
/// their choosing, so every recipe they had still sounds as it did.
pub(crate) const DEEP_FIELD_SOUNDS: [&str; 4] = ["Void Drone", "Dark Glass Pad", "Far Signal", "Deep Hum"];

/// The length choosing it sets: ten minutes at its tempo.
pub(crate) const BARS: u32 = 100;

/// The usual arrangement, slow in every part: the drone alone out of silence, the pad and
/// the first signals, the starlight and dust, the widest, and back to the drone.
pub(crate) fn plan(bars: u32) -> Vec<(Part, u32)> {
    let parts = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];
    let lens: [u32; 5] = if bars >= 48 { [12, 24, 24, 24, 16] } else { [2, 4, 4, 4, 4] };
    let lens = crate::project::share_bars(&lens, bars.max(2));
    parts.into_iter().zip(lens).filter(|(_, n)| *n > 0).collect()
}

/// Open, suspended chords, never resolving: the bare fifth, the tonic with its second or
/// fourth in place of the third, the flat seventh suspended, the sixth, the bare fourth.
const I5: Chord = Chord { root: 0, ivs: &[0, 7, 12] };
const I2: Chord = Chord { root: 0, ivs: &[0, 2, 7] };
const I4: Chord = Chord { root: 0, ivs: &[0, 5, 7] };
const VII2: Chord = Chord { root: 10, ivs: &[0, 2, 7] };
const VI: Chord = Chord { root: 8, ivs: &[0, 7, 16] };
const IV5: Chord = Chord { root: 5, ivs: &[0, 7, 12] };

/// Eight bars (48 s) a chord, four minutes round, the tonic never far.
const PROGS: [[Chord; 4]; 5] = [[I5, I2, VII2, I4], [I5, VI, I2, I5], [I2, IV5, I5, VII2], [I4, I5, VI, I2], [I5, VII2, I2, IV5]];

/// Bars a chord lasts.
const CHORD_BARS: u32 = 8;

/// The layers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Drone,
    Depth,
    Hum,
    Pad,
    Starlight,
    Signals,
    Dust,
    Transmission,
}

const LAYERS: [Layer; 8] =
    [Layer::Drone, Layer::Depth, Layer::Hum, Layer::Pad, Layer::Starlight, Layer::Signals, Layer::Dust, Layer::Transmission];

/// How present a layer is `u` of the way through a section of this part.
fn presence(layer: Layer, part: Part, u: f64) -> f64 {
    use Layer::*;
    let end = if part == Part::Fade { 1.0 - ramp(u, 0.75, 1.0) } else { 1.0 };
    let v = match (part, layer) {
        (_, Transmission) => 1.0,
        (Part::Intro, Drone) => ramp(u, -0.1, 0.5),
        (Part::Intro, Hum) => 0.6 * ramp(u, 0.3, 1.0),
        (Part::Intro, Pad) => 0.6 * ramp(u, 0.5, 1.0),
        (Part::Intro, _) => 0.0,
        (Part::Neon, Hum) => 0.6 + 0.2 * u,
        (Part::Neon, Pad) => 0.6 + 0.4 * ramp(u, 0.0, 0.5),
        (Part::Neon, Starlight) => 0.7 * ramp(u, 0.3, 0.9),
        (Part::Neon, Signals) => 0.7 * ramp(u, 0.2, 0.5),
        (Part::Neon, Dust) => 0.6 * ramp(u, 0.4, 1.0),
        (Part::Neon, _) => 1.0,
        (Part::Swell, Starlight) => 0.7 + 0.3 * u,
        (Part::Swell, Dust) => 0.6 + 0.4 * u,
        (Part::Swell, Hum) => 0.8,
        (Part::Swell, _) => 1.0,
        (Part::NightShift, Hum) => 0.8,
        (Part::NightShift, _) => 1.0,
        (Part::Fade, Drone | Depth) => 1.0,
        (Part::Fade, Hum) => 0.8 - 0.2 * u,
        (Part::Fade, Pad) => 1.0 - 0.7 * ramp(u, 0.2, 0.8),
        (Part::Fade, Starlight) => 1.0 - ramp(u, 0.0, 0.5),
        (Part::Fade, Signals) => 1.0 - ramp(u, 0.2, 0.5),
        (Part::Fade, Dust) => 1.0 - ramp(u, 0.1, 0.6),
    };
    v * end
}

/// How fully it plays: barely rising to the widest part, sinking away.
fn intensity(part: Part, u: f64) -> f64 {
    match part {
        Part::Intro => 0.3,
        Part::Neon => 0.35 + 0.1 * u,
        Part::Swell => 0.45 + 0.15 * u,
        Part::NightShift => 0.6 + 0.1 * (u / 0.6).min(1.0),
        Part::Fade => 0.7 - 0.4 * u,
    }
}

/// Deep Field's instruments: the drones and hum centred and dry-ish, the pad wide, the
/// starlight high and wide and very low, the signals and transmission far off in the
/// reverb, the dust dulled and drowned.
fn tracks(p: &mut Project) -> [usize; 8] {
    let s = Strip::default();
    let mut add = |name: &str, role: Role, source: Source, strip: Strip| {
        let i = p.tracks.len();
        p.tracks.push(Track { strip, role: Some(role), ..Track::new(name, source, i) });
        i
    };
    let synth = |name: &str| Source::Synth(by_name(name));
    [
        add("Drone", Role::Drone, synth("Void Drone"), Strip { reverb: 0.3, width: 1.0, gain_db: -2.0, ..s }),
        add("Depth", Role::Drone, synth("Void Drone"), Strip { reverb: 0.4, width: 1.2, gain_db: -8.0, ..s }),
        add("Hum", Role::Drone, synth("Deep Hum"), Strip { reverb: 0.5, width: 1.6, gain_db: -4.0, ..s }),
        add("Glass Pad", Role::Pad, synth("Dark Glass Pad"), Strip { reverb: 0.65, width: 1.8, gain_db: -17.0, ..s }),
        add(
            "Starlight",
            Role::Pad,
            Source::SoundFont { font: AMBIENT_FONT.into(), bank: 0, program: 91, name: "Airy Choir".into() },
            Strip { reverb: 0.8, width: 1.9, gain_db: -15.0, low_cut: 500.0, high_cut: 6000.0, ..s },
        ),
        add(
            "Signals",
            Role::Bells,
            synth("Far Signal"),
            Strip { reverb: 0.8, echo: 0.25, pan: 0.2, gain_db: -10.0, high_cut: 5000.0, ..s },
        ),
        add(
            "Dust",
            Role::City,
            Source::Kit(KitKind::CityFx),
            Strip { reverb: 0.95, width: 1.9, gain_db: -4.0, low_cut: 300.0, high_cut: 3000.0, ..s },
        ),
        add(
            "Transmission",
            Role::Bells,
            synth("Far Signal"),
            Strip { reverb: 0.85, echo: 0.3, pan: -0.3, gain_db: -9.0, high_cut: 4000.0, ..s },
        ),
    ]
}

/// Write Deep Field into `p`: its instruments, its mix and its notes.
pub(crate) fn write(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], _density: f64) {
    p.tracks.clear();
    let tr = tracks(p);
    // a vast, dark space with a slow, smooth shimmer; a little echo; no tape
    p.fx.space = Space::BlackHole;
    p.fx.size = 0.95;
    p.fx.tone = 0.35;
    p.fx.motion = 0.6;
    p.fx.predelay = 0.1;
    p.fx.low_cut = 0.55;
    p.fx.width = 1.0;
    p.fx.duck = 0.0;
    p.fx.shimmer = 0.3;
    p.fx.shimmer_detune = 0.1;
    p.fx.shimmer_interval = Interval::OctaveUp;
    p.fx.freeze = false;
    p.fx.ensemble = 0.1;
    p.fx.drift = 0.0;
    p.fx.detune = 0.0;
    p.fx.tape = 0.0;
    p.fx.echo.time = EchoTime::Half;
    p.fx.echo.feedback = 0.4;
    p.fx.echo.tone = 0.25;
    p.fx.echo.ping_pong = true;
    p.fx.echo.to_reverb = 0.8;
    p.fx.echo.wow = 0.2;
    p.master_db = 11.0;

    let bar = p.bar_ticks();
    let q = PPQ / 2;
    let end = secs.last().map_or(bar, |s| s.2);
    let secs_per_tick = 60.0 / p.bpm / PPQ as f64;
    let ticks = |s: f64| (s / secs_per_tick).round() as u32;
    let mut hr = Rng::stream(r.seed, "deep-harmony");
    let prog = *hr.pick(&PROGS);
    let mut sr = Rng::stream(r.seed, "deep-signals");
    let mut tr_rng = Rng::stream(r.seed, "deep-transmission");
    let mut dr = Rng::stream(r.seed, "deep-dust");
    let mut w = Writer {
        notes: vec![Vec::new(); p.tracks.len()],
        ctrls: vec![Vec::new(); p.tracks.len()],
        end,
        touch: Rng::stream(r.seed, "deep-touch"),
    };
    let root = r.root as i32;
    let pitch = |rel_pc: i32, target: i32| near(((root + rel_pc).rem_euclid(12)) as u8, target) as i32;
    let [drone, depth, hum, pad, starlight, signals, dust, transmission] = tr;

    let (env, force) = envelopes::<8>(secs, end, q, |l, part, u| presence(LAYERS[l], part, u), intensity);
    let nq = env.len();
    let at = |t: u32| ((t / q) as usize).min(nq.saturating_sub(1));
    let pres = |layer: Layer, t: u32| env[at(t)][LAYERS.iter().position(|l| *l == layer).unwrap_or(0)];
    let inten = |t: u32| force[at(t)];
    let vel = |base: f64, t: u32| base * (0.8 + 0.2 * inten(t));

    // the drone, the depth (its fifth) and the hum: held from first to last, as one note
    // each, so nothing in them ever starts again
    w.note(drone, 0, end, pitch(0, 38), 90.0);
    w.note(depth, 0, end, pitch(7, 45), 80.0);
    w.note(hum, 0, end, pitch(0, 50), 80.0);

    // the chords: eight bars each, counted through the piece (not the sections), each
    // held two bars into the next so they dissolve into one another
    let chord_ticks = CHORD_BARS * bar;
    let n_chords = end.div_ceil(chord_ticks);
    let tonic_at_end = |k: u32| k + 1 == n_chords;
    for k in 0..n_chords {
        let a = k * chord_ticks;
        let chord = if k == 0 || tonic_at_end(k) { I5 } else { prog[(k as usize - 1) % 4] };
        let pcs = chord.pcs();
        let len = (chord_ticks + 2 * bar).min(end - a);
        if pres(Layer::Pad, a + bar) > 0.03 {
            for (j, &pc) in pcs.iter().enumerate() {
                w.note(pad, a, len, pitch(pc, [50, 57, 62][j.min(2)]), vel(64.0, a));
            }
        }
        // the starlight: root and fifth high above, while it is there
        if pres(Layer::Starlight, a + 2 * bar) > 0.03 {
            w.note(starlight, a, len, pitch(chord.root, 74), vel(60.0, a));
            w.note(starlight, a, len, pitch(chord.root + 7, 81), vel(56.0, a));
        }
        // the dust: a cloud of glass grains or two in each chord, pitched to its root or
        // fifth, never on the beat
        if pres(Layer::Dust, a + bar) > 0.1 {
            for _ in 0..dr.range(1, 2) {
                let t = a + dr.range(0, (chord_ticks - bar) as i32) as u32;
                let pc = (root + *dr.pick(&[chord.root, chord.root + 7])).rem_euclid(12);
                if t < end {
                    w.note(dust, t, 2 * bar, (fx::GRAINS as i32) + pc, vel(50.0, t));
                }
            }
        }
    }

    // the signals: a single note or a fifth now and then, 20 to 70 seconds apart and
    // never on a grid, high and far off, each ringing long
    let mut t = ticks(sr.range_f(20.0, 40.0));
    while t < end {
        let ps = pres(Layer::Signals, t);
        if ps > 0.15 && sr.chance(0.4 + 0.5 * ps) {
            let k = t / chord_ticks;
            let chord = if k == 0 || tonic_at_end(k) { I5 } else { prog[(k as usize - 1) % 4] };
            let first = pitch(*sr.pick(&[chord.root, chord.root + 7, chord.root, chord.ivs[1] + chord.root]), *sr.pick(&[72, 76, 79, 84]));
            let len = ticks(sr.range_f(9.0, 16.0));
            w.note(signals, t, len, first, vel(54.0, t));
            if sr.chance(0.35) {
                // the second note of an interval: a fifth below, or the octave, a breath later
                let second = if sr.chance(0.6) { first - 7 } else { first - 12 };
                let t2 = t + ticks(sr.range_f(1.5, 5.0));
                w.note(signals, t2, len, second, vel(46.0, t2));
            }
        }
        t += ticks(sr.range_f(20.0, 70.0));
    }

    // the transmission: once every few minutes, a tone gliding two semitones into its
    // note (up or down) over half a minute, swelling in and out
    let mut glides: Vec<(u32, u32, i16)> = Vec::new();
    let mut t = ticks(tr_rng.range_f(150.0, 210.0));
    while t + ticks(30.0) < end {
        if pres(Layer::Signals, t) > 0.5 {
            let len = ticks(tr_rng.range_f(24.0, 32.0));
            let from: i16 = if tr_rng.chance(0.5) { -8191 } else { 8191 };
            w.note(transmission, t, len, pitch(*tr_rng.pick(&[0, 7]), *tr_rng.pick(&[69, 74, 81])), 70.0);
            glides.push((t, len, from));
        }
        t += ticks(tr_rng.range_f(180.0, 300.0));
    }
    for &(a, len, from) in &glides {
        let step = PPQ / 4;
        let mut t = a.saturating_sub(PPQ) / step * step;
        let mut last = i16::MIN;
        while t <= a + len && t < end {
            let u = if t < a { 0.0 } else { ((t - a) as f64 / len as f64).min(1.0) };
            let v = (from as f64 * (1.0 - u)).round() as i16;
            if v != last {
                w.ctrls[transmission].push(Ctrl { tick: t, kind: CtrlKind::Bend, value: v });
                last = v;
            }
            t += step;
        }
    }

    // expression and filters a quaver at a time: the depth fading in and out over a few
    // minutes; the drone's filter sweeping over about seventy seconds, the hum's colour
    // wandering; the transmission swelling with its glide
    let secs_at = |t: u32| t as f64 * secs_per_tick;
    let wave = |t: u32, period: f64, phase: f64| ((secs_at(t) / period + phase) * std::f64::consts::TAU).sin();
    let depth_phase = Rng::stream(r.seed, "deep-depth").range_f(0.0, 1.0);
    for (ti, layer) in LAYERS.iter().enumerate() {
        let track = tr[ti];
        let (mut l11, mut l74) = (-1.0, -1.0);
        let mut t = 0;
        while t < end {
            let v = match layer {
                Layer::Depth => {
                    // in for a minute or two, out for longer
                    let f = ((wave(t, 230.0, depth_phase) - 0.2) / 0.8).clamp(0.0, 1.0);
                    127.0 * pres(*layer, t) * f
                }
                Layer::Transmission => {
                    let s = glides
                        .iter()
                        .map(|&(a, l, _)| if t >= a && t < a + l { ((t - a) as f64 / l as f64 * std::f64::consts::PI).sin() } else { 0.0 })
                        .fold(0.0, f64::max);
                    127.0 * s
                }
                Layer::Signals => 127.0 * (0.6 + 0.4 * pres(*layer, t)),
                _ => 127.0 * pres(*layer, t) * (0.85 + 0.15 * inten(t)),
            };
            let v = if l11 < 0.0 { v.round() } else { (l11 + (v - l11).clamp(-4.0, 4.0)).round() };
            if v != l11 {
                w.cc(track, t, 11, v);
                l11 = v;
            }
            let b = match layer {
                Layer::Drone => Some(56.0 + 12.0 * wave(t, 70.0, 0.0)),
                Layer::Hum => Some(56.0 + 10.0 * wave(t, 97.0, 0.3) + 5.0 * wave(t, 41.0, 0.7)),
                Layer::Pad => Some(48.0 + 14.0 * inten(t) + 4.0 * wave(t, 83.0, 0.5)),
                _ => None,
            };
            if let Some(b) = b {
                let b = b.round().clamp(0.0, 127.0);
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
    use crate::quiet_hours::MINOR;

    fn piece(seed: u64, bars: u32) -> Project {
        let mut r = Recipe { style: Style::DeepField, ..Recipe::random(seed) };
        Style::DeepField.settle(&mut r);
        compose(&r, Style::DeepField.tempo(), (4, 4), bars)
    }

    fn track<'a>(p: &'a Project, name: &str) -> &'a Track {
        p.tracks.iter().find(|t| t.name == name).unwrap_or_else(|| panic!("{name}"))
    }

    /// Ten minutes, D minor, no drums and no beds; the drone, depth and hum one note
    /// each from start to end; the pad's chords eight bars apart.
    #[test]
    fn ten_minutes_of_stillness() {
        for seed in 0..6 {
            let p = piece(seed, BARS);
            assert!((590.0..=610.0).contains(&p.tick_secs(p.end_tick())), "{}", p.tick_secs(p.end_tick()));
            assert_eq!(p.recipe.map(|r| (r.root, r.mode)), Some((2, Mode::Aeolian)));
            assert!(p.tracks.iter().all(|t| t.role != Some(Role::Drums) && !t.ambience));
            for name in ["Drone", "Depth", "Hum"] {
                let t = track(&p, name);
                assert_eq!(t.notes.len(), 1, "{name}");
                assert_eq!((t.notes[0].start, t.notes[0].end()), (0, p.end_tick()), "{name}");
            }
            let bar = p.bar_ticks();
            assert!(track(&p, "Glass Pad").notes.iter().all(|n| n.start % (CHORD_BARS * bar) == 0));
        }
    }

    /// Sparse and without pattern: the signals far apart and off any grid, the
    /// transmission no more than once every few minutes.
    #[test]
    fn faint_signals_no_pattern() {
        for seed in 0..10 {
            let p = piece(seed, BARS);
            let sig = track(&p, "Signals");
            let firsts: Vec<u32> = sig.notes.iter().map(|n| n.start).collect();
            assert!((3..=40).contains(&firsts.len()), "seed {seed}: {} signal notes", firsts.len());
            let off_beat = firsts.iter().filter(|t| *t % PPQ != 0).count();
            assert!(off_beat * 4 >= firsts.len() * 3, "seed {seed}: {off_beat} of {}", firsts.len());
            let tx = track(&p, "Transmission");
            assert!((1..=3).contains(&tx.notes.len()), "seed {seed}: {} transmissions", tx.notes.len());
            for w in tx.notes.windows(2) {
                assert!(p.tick_secs(w[1].start - w[0].start) >= 150.0, "seed {seed}");
            }
            assert!(tx.ctrls.iter().any(|c| c.kind == CtrlKind::Bend && c.value.abs() > 4000));
        }
    }

    /// Every tuned note in D minor, and most of them on the root or fifth.
    #[test]
    fn root_and_fifth_in_the_mode() {
        for seed in 0..10 {
            let p = piece(seed, BARS);
            let (mut all, mut open) = (0, 0);
            for t in p.tracks.iter().filter(|t| t.role != Some(Role::City)) {
                for n in &t.notes {
                    let pc = (n.key as i32 - 2).rem_euclid(12);
                    assert!(MINOR.contains(&pc), "seed {seed} {}: {}", t.name, n.key);
                    all += 1;
                    open += [0, 7].contains(&pc) as usize;
                }
            }
            assert!(open * 2 > all, "seed {seed}: {open} of {all} on the root or fifth");
        }
    }

    /// Nothing changes suddenly: expression moves at most 4 a quaver, in any order.
    #[test]
    fn no_sudden_changes_in_any_order() {
        use crate::compose::{compose_plan, random_plan};
        let mut plans: Vec<Vec<(Part, u32)>> = vec![
            [Part::Intro, Part::NightShift, Part::Neon, Part::Fade].iter().map(|p| (*p, 16)).collect(),
            [Part::Swell, Part::Fade, Part::Intro, Part::NightShift].iter().map(|p| (*p, 12)).collect(),
        ];
        for seed in 0..6 {
            let r = Recipe { style: Style::DeepField, ..Recipe::random(seed) };
            plans.push(random_plan(&r, 40.0, (4, 4), 100));
        }
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::DeepField, ..Recipe::random(i as u64) }, 40.0, (4, 4), plan);
            for t in &p.tracks {
                let cc: Vec<i16> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(11)).map(|c| c.value).collect();
                assert!(cc.windows(2).all(|w| (w[1] - w[0]).abs() <= 4), "{plan:?} {}", t.name);
            }
        }
    }

    /// Any arrangement and metre: the length exactly, and sound in every section.
    #[test]
    fn any_arrangement() {
        for (meter, bars) in [((4, 4), 9), ((3, 4), 24), ((6, 8), 17), ((5, 4), 33), ((4, 4), 3), ((15, 8), 20), ((4, 4), 160)] {
            let p = compose(&Recipe { style: Style::DeepField, ..Recipe::random(7) }, 40.0, meter, bars);
            assert_eq!(p.bars(), bars.max(2));
            for (a, z) in p.block_ticks() {
                assert!(p.tracks.iter().any(|t| t.notes.iter().any(|n| n.start < z && n.end() > a)), "{meter:?} {bars}");
            }
        }
    }
}
