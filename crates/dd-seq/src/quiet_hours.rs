//! Quiet Hours (D44): soft piano over a drone, intimate and reflective, a lamp-lit room
//! late at night or a long, slow fade-out at the end of a film; a gentle melancholy,
//! tender and a little wistful. Beatless, free and breathing at about 52 bpm, in D minor.
//!
//! A deep, warm analogue drone on the root, a low-passed saw drifting slowly in pitch, a
//! little more present than a drone usually is: it carries the weight. A breathy tape-flute
//! pad, a little uneven in pitch, entering almost unnoticed under the piano, dark, nothing
//! bright. And a solo felt piano, very close, playing slow, simple intervals and a lone
//! line in the middle register with a lot of space between, tender and a little hesitant:
//! soft attacks, long decays, a few notes landing late, phrases trailing off rather than
//! ending; worn tape wobbling it and warming it. Once or twice, a low cello swell. Nothing
//! else: no percussion, no field recordings.

use dd_dsp::fx::{EchoTime, Space};
use dd_dsp::patch::by_name;

use crate::canopy::{Step, phrases, realise, wobble};
use crate::compose::{Recipe, near};
use crate::demo::GM_FONT;
use crate::nebula::{Writer, envelopes, ramp};
use crate::palette::Role;
use crate::project::{PPQ, Part, Project, Source, Strip, Track};
use crate::rng::Rng;
use crate::strata::Chord;

/// The usual arrangement: the drone alone, the flutes under it, the piano's first notes,
/// the cello's swell, and the piano trailing away over the drone.
pub(crate) fn plan(bars: u32) -> Vec<(Part, u32)> {
    let parts = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];
    let lens: [u32; 5] = if bars >= 24 { [4, 12, 8, 8, 12] } else { [2, 4, 4, 4, 4] };
    let lens = crate::project::share_bars(&lens, bars.max(2));
    parts.into_iter().zip(lens).filter(|(_, n)| *n > 0).collect()
}

/// The natural minor scale.
pub(crate) const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];

/// The minor chords: the tonic with its ninth, the sixth with its major seventh, the
/// relative major, the flat seventh, the fourth with its seventh and the minor fifth.
const I: Chord = Chord { root: 0, ivs: &[0, 3, 7, 14] };
const VI: Chord = Chord { root: 8, ivs: &[0, 4, 7, 11] };
const III: Chord = Chord { root: 3, ivs: &[0, 4, 7] };
const VII: Chord = Chord { root: 10, ivs: &[0, 4, 7] };
const IV: Chord = Chord { root: 5, ivs: &[0, 3, 7, 10] };
const V: Chord = Chord { root: 7, ivs: &[0, 3, 7] };

/// Four bars a chord, sixteen round, falling gently and home.
const PROGS: [[Chord; 4]; 5] = [[I, VI, III, VII], [I, IV, VI, V], [I, VII, VI, IV], [I, VI, IV, I], [I, III, IV, V]];

/// The layers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Drone,
    Flutes,
    Piano,
    Cello,
}

const LAYERS: [Layer; 4] = [Layer::Drone, Layer::Flutes, Layer::Piano, Layer::Cello];

/// How present a layer is `u` of the way through a section of this part.
fn presence(layer: Layer, part: Part, u: f64) -> f64 {
    use Layer::*;
    let end = if part == Part::Fade { 1.0 - ramp(u, 0.8, 1.0) } else { 1.0 };
    let v = match (part, layer) {
        (Part::Intro, Drone) => ramp(u, -0.1, 0.35),
        (Part::Intro, Flutes) => 0.5 * ramp(u, 0.4, 1.0),
        (Part::Intro, _) => 0.0,
        (Part::Neon, Flutes) => 0.5 + 0.5 * ramp(u, 0.0, 0.5),
        (Part::Neon, Piano) => ramp(u, -0.05, 0.25),
        (Part::Neon, Cello) => 0.0,
        (Part::Neon, _) => 1.0,
        (Part::Swell | Part::NightShift, _) => 1.0,
        (Part::Fade, Drone) => 1.0,
        (Part::Fade, Flutes) => 1.0 - 0.6 * ramp(u, 0.3, 0.8),
        (Part::Fade, Piano) => 1.0 - ramp(u, 0.45, 0.75),
        (Part::Fade, Cello) => 0.0,
    };
    v * end
}

/// How fully it plays: a little more through the middle, sinking at the end.
fn intensity(part: Part, u: f64) -> f64 {
    match part {
        Part::Intro => 0.25,
        Part::Neon => 0.3 + 0.1 * u,
        Part::Swell => 0.4 + 0.2 * u,
        Part::NightShift => 0.6 + 0.15 * (u / 0.6).min(1.0),
        Part::Fade => 0.65 - 0.45 * u,
    }
}

/// Quiet Hours' instruments: the drone deep, centred and present, the flutes wide and
/// dark, the piano very close (little reverb) and dulled, the cello low and far.
fn tracks(p: &mut Project) -> [usize; 4] {
    let s = Strip::default();
    let mut add = |name: &str, role: Role, source: Source, strip: Strip| {
        let i = p.tracks.len();
        p.tracks.push(Track { strip, role: Some(role), ..Track::new(name, source, i) });
        i
    };
    let synth = |name: &str| Source::Synth(by_name(name));
    let gm = |program: u8, name: &str| Source::SoundFont { font: GM_FONT.into(), bank: 0, program, name: name.into() };
    [
        add("Drone", Role::Drone, synth("Loam Drone"), Strip { reverb: 0.25, width: 1.2, gain_db: -4.0, ..s }),
        add("Tape Flutes", Role::Pad, synth("Tape Flute Pad"), Strip { reverb: 0.5, width: 1.7, gain_db: -15.0, high_cut: 1800.0, ..s }),
        add("Felt Piano", Role::Keys, gm(0, "Grand Piano"), Strip { reverb: 0.3, pan: 0.05, gain_db: 11.0, high_cut: 1700.0, ..s }),
        add("Cello", Role::Strings, gm(42, "Cello"), Strip { reverb: 0.55, pan: -0.25, gain_db: -6.0, high_cut: 3000.0, ..s }),
    ]
}

/// Write Quiet Hours into `p`: its instruments, its mix and its notes.
pub(crate) fn write(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], _density: f64) {
    p.tracks.clear();
    let tr = tracks(p);
    // a dark, close room; worn tape over everything, for its wobble and warmth
    p.fx.space = Space::Hall;
    p.fx.size = 0.55;
    p.fx.tone = 0.25;
    p.fx.motion = 0.3;
    p.fx.predelay = 0.04;
    p.fx.low_cut = 0.4;
    p.fx.width = 0.9;
    p.fx.duck = 0.1;
    p.fx.shimmer = 0.0;
    p.fx.freeze = false;
    p.fx.ensemble = 0.0;
    p.fx.drift = 0.0;
    p.fx.detune = 0.0;
    p.fx.tape = 0.5;
    p.fx.echo.time = EchoTime::Half;
    p.fx.echo.feedback = 0.2;
    p.fx.echo.tone = 0.3;
    p.fx.echo.ping_pong = false;
    p.fx.echo.to_reverb = 0.5;
    p.fx.echo.wow = 0.3;
    p.master_db = 8.0;

    let bar = p.bar_ticks();
    let beat = PPQ;
    let q = PPQ / 2;
    let end = secs.last().map_or(bar, |s| s.2);
    let mut hr = Rng::stream(r.seed, "quiet-harmony");
    let prog = *hr.pick(&PROGS);
    let motifs = phrases(r.seed, "quiet-piano");
    let mut pr = Rng::stream(r.seed, "quiet-piano-play");
    let mut cr = Rng::stream(r.seed, "quiet-cello");
    let mut w = Writer {
        notes: vec![Vec::new(); p.tracks.len()],
        ctrls: vec![Vec::new(); p.tracks.len()],
        end,
        touch: Rng::stream(r.seed, "quiet-touch"),
    };
    let root = r.root as i32;
    let pitch = |rel_pc: i32, target: i32| near(((root + rel_pc).rem_euclid(12)) as u8, target) as i32;
    let [drone, flutes, piano, cello] = tr;
    let tonic = pitch(0, 62);

    let (env, force) = envelopes::<4>(secs, end, q, |l, part, u| presence(LAYERS[l], part, u), intensity);
    let nq = env.len();
    let at = |t: u32| ((t / q) as usize).min(nq.saturating_sub(1));
    let pres = |layer: Layer, t: u32| env[at(t)][LAYERS.iter().position(|l| *l == layer).unwrap_or(0)];
    let inten = |t: u32| force[at(t)];
    let vel = |base: f64, t: u32| base * (0.75 + 0.25 * inten(t));
    let beats = |b: f64| (b * PPQ as f64).round() as u32;
    // a little hesitant: a note now and then landing late
    let late = |rng: &mut Rng| if rng.chance(0.25) { rng.range(PPQ as i32 / 8, PPQ as i32 / 3) as u32 } else { 0 };
    let mut next_piano = 0;
    let mut piano_starts = Vec::new();
    let mut swells: Vec<(u32, u32)> = Vec::new();
    let swells_wanted = cr.range(1, 2) as usize;

    for (si, &(part, a, z)) in secs.iter().enumerate() {
        let nb = (z - a).div_ceil(bar);
        let last = si + 1 == secs.len();
        let zz = if last { end } else { z };
        let chord_at =
            |k: u32| -> Chord { if part == Part::Intro || (last && k + 4 >= nb && nb >= 6) { I } else { prog[(k / 4) as usize % 4] } };
        // the drone: the root, deep, through the section and into the next
        w.note(drone, a, (zz - a) + bar, pitch(0, 38), 86.0);
        for k in 0..nb {
            let t_bar = a + k * bar;
            if t_bar >= zz {
                break;
            }
            let chord = chord_at(k);
            let pcs = chord.pcs();
            let new_chord = k == 0 || chord_at(k) != chord_at(k - 1) || k % 4 == 0;
            let span = (4 - k % 4).min(nb - k) * bar;
            let len = span.min(zz.saturating_sub(t_bar) + bar / 2);
            // the flutes: the chord's third, fifth and root, low and close
            if new_chord && pres(Layer::Flutes, t_bar + bar) > 0.03 {
                for (j, pc) in [pcs[0], pcs[2], pcs[1]].iter().enumerate() {
                    w.note(flutes, t_bar, len, pitch(*pc, [55, 60, 64][j]), vel(64.0, t_bar));
                }
            }
            // the piano: an interval or a short line, then a long silence
            let pp = pres(Layer::Piano, t_bar);
            if t_bar >= next_piano && pp > 0.15 && pr.chance(0.45 + 0.4 * pp) {
                let from = t_bar + beats(*pr.pick(&[0.0, 0.5, 1.0, 2.0]));
                let target = *pr.pick(&[60, 62, 64, 65, 67]);
                if pr.chance(0.35) {
                    // a simple interval: a third or a fifth over the root, broken or together
                    let low = pitch(pcs[0], target - 5);
                    let up = *pr.pick(&[pitch(pcs[1], low + 4), pitch(pcs[2], low + 7)]);
                    let up = if up <= low { up + 12 } else { up };
                    let gap = if pr.chance(0.6) { beats(*pr.pick(&[0.5, 1.0, 1.5])) } else { 0 };
                    let t = from + late(&mut pr);
                    w.note(piano, t, beats(6.0), low, vel(42.0, t));
                    w.note(piano, t + gap, beats(6.0) - gap, up, vel(38.0, t));
                    piano_starts.extend([t, t + gap]);
                } else {
                    let mut motif: Vec<Step> = if pr.chance(0.7) { motifs[0].clone() } else { motifs[1 + pr.range(0, 1) as usize].clone() };
                    if motif.len() > 2 && pr.chance(0.3) {
                        let i = pr.range(1, motif.len() as i32 - 1) as usize;
                        motif[i].step += *pr.pick(&[-1, 1]);
                    }
                    let notes = realise(&motif, chord, &MINOR, target - tonic, (-7, 12));
                    // trailing off: often the last note left unplayed, or played softest
                    let keep = if notes.len() > 2 && pr.chance(0.35) { notes.len() - 1 } else { notes.len() };
                    for (j, &(s, l, rel)) in notes.iter().take(keep).enumerate() {
                        let t = from + beats(s) + late(&mut pr);
                        if t < zz && pres(Layer::Piano, t) > 0.1 {
                            let tail = j + 1 == keep;
                            let v = if j == 0 {
                                46.0
                            } else if tail {
                                34.0
                            } else {
                                40.0
                            };
                            w.note(piano, t, beats(l + if tail { 5.0 } else { 2.0 }), tonic + rel, vel(v, t));
                            piano_starts.push(t);
                        }
                    }
                }
                next_piano = t_bar + bar * pr.range(2, 4) as u32;
            }
            // the cello: once or twice, a long low swell
            if matches!(part, Part::Swell | Part::NightShift)
                && k % 4 == 0
                && swells.len() < swells_wanted
                && k + 3 <= nb
                && pres(Layer::Cello, t_bar + bar) > 0.5
                && swells.last().is_none_or(|s| t_bar >= s.0 + s.1 + 4 * bar)
                && (swells.is_empty() && part == Part::NightShift || cr.chance(0.5))
            {
                let len = 3 * bar;
                w.note(cello, t_bar + beat, len, pitch(*cr.pick(&[pcs[0], pcs[0], pcs[2]]), 43), 80.0);
                swells.push((t_bar + beat, len));
            }
        }
    }
    let secs_per_tick = 60.0 / p.bpm / PPQ as f64;
    wobble(&mut w.ctrls[piano], &piano_starts, 7 * beat, end, beat, secs_per_tick, 9.0);

    // expression a quaver at a time; the drone's filter moving slowly, the flutes kept
    // dark; the cello swelling in and out
    let wave = |t: u32| (t as f64 * secs_per_tick / 52.0 * std::f64::consts::TAU).sin();
    for (ti, layer) in LAYERS.iter().enumerate() {
        let track = tr[ti];
        let (mut l11, mut l74) = (-1.0, -1.0);
        let mut t = 0;
        while t < end {
            let v = match layer {
                Layer::Piano => 127.0 * (0.6 + 0.4 * pres(*layer, t)),
                Layer::Cello => {
                    let s = swells
                        .iter()
                        .map(|&(a, l)| if t >= a && t < a + l { ((t - a) as f64 / l as f64 * std::f64::consts::PI).sin() } else { 0.0 })
                        .fold(0.0, f64::max);
                    127.0 * s
                }
                _ => 127.0 * pres(*layer, t) * (0.8 + 0.2 * inten(t)),
            };
            let v = if l11 < 0.0 { v.round() } else { (l11 + (v - l11).clamp(-8.0, 8.0)).round() };
            if v != l11 {
                w.cc(track, t, 11, v);
                l11 = v;
            }
            let b = match layer {
                Layer::Drone => Some(54.0 + 10.0 * inten(t) + 6.0 * wave(t)),
                Layer::Flutes => Some(44.0 + 10.0 * inten(t)),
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
    use crate::project::CtrlKind;

    fn piece(seed: u64, bars: u32) -> Project {
        let mut r = Recipe { style: Style::QuietHours, ..Recipe::random(seed) };
        Style::QuietHours.settle(&mut r);
        compose(&r, Style::QuietHours.tempo(), (4, 4), bars)
    }

    fn starts(p: &Project, name: &str, (a, b): (u32, u32)) -> usize {
        p.tracks.iter().filter(|t| t.name == name).flat_map(|t| &t.notes).filter(|n| n.start >= a && n.start < b).count()
    }

    /// Only the drone, the flutes, the piano and the cello: no drums, no field sounds, no
    /// beds; D minor; the drone first, the piano after, the cello once or twice in the
    /// middle, and the piano trailing away before the end.
    #[test]
    fn piano_and_drone_alone() {
        for seed in 0..12 {
            let p = piece(seed, 44);
            assert_eq!(p.recipe.map(|r| (r.root, r.mode)), Some((2, Mode::Aeolian)));
            let names: Vec<&str> = p.tracks.iter().map(|t| t.name.as_str()).collect();
            assert_eq!(names, ["Drone", "Tape Flutes", "Felt Piano", "Cello"], "seed {seed}");
            let b = p.block_ticks();
            assert_eq!(b.len(), 5);
            assert!(starts(&p, "Drone", b[0]) >= 1, "seed {seed}");
            assert_eq!(starts(&p, "Felt Piano", b[0]), 0, "seed {seed}");
            assert!(starts(&p, "Felt Piano", b[1]) + starts(&p, "Felt Piano", b[2]) >= 3, "seed {seed}");
            let cello = p.tracks.iter().find(|t| t.name == "Cello").unwrap();
            assert!((1..=2).contains(&cello.notes.len()), "seed {seed}: {} cello notes", cello.notes.len());
            assert!(cello.notes.iter().all(|n| n.start >= b[2].0 && n.start < b[3].1), "seed {seed}");
            let tail = b[4].0 + (b[4].1 - b[4].0) * 3 / 4;
            assert_eq!(starts(&p, "Felt Piano", (tail, p.end_tick())), 0, "seed {seed}");
        }
    }

    /// The piano is sparse, soft and in the middle register, wobbling; every tuned note
    /// is in the key.
    #[test]
    fn sparse_soft_and_minor() {
        for seed in 0..20 {
            let p = piece(seed, 44);
            let bars = p.bars() as usize;
            let piano = p.tracks.iter().find(|t| t.name == "Felt Piano").unwrap();
            assert!(piano.notes.len() <= bars * 3 / 2, "seed {seed}: {} piano notes in {bars} bars", piano.notes.len());
            assert!(piano.notes.iter().all(|n| n.vel <= 52 && (48..=79).contains(&n.key)), "seed {seed}");
            assert!(piano.ctrls.iter().any(|c| c.kind == CtrlKind::Bend), "seed {seed}");
            for t in &p.tracks {
                for n in &t.notes {
                    let pc = (n.key as i32 - 2).rem_euclid(12);
                    assert!(MINOR.contains(&pc), "seed {seed} {}: {}", t.name, n.key);
                }
            }
        }
    }

    /// Some notes land late: not every piano note starts on a quaver.
    #[test]
    fn a_little_hesitant() {
        let off: usize = (0..6)
            .map(|seed| {
                let p = piece(seed, 44);
                p.tracks.iter().find(|t| t.name == "Felt Piano").unwrap().notes.iter().filter(|n| n.start % (PPQ / 2) != 0).count()
            })
            .sum();
        assert!(off >= 6, "{off}");
    }

    /// In any arrangement no layer jumps.
    #[test]
    fn no_sudden_changes_in_any_order() {
        use crate::compose::{compose_plan, random_plan};
        let mut plans: Vec<Vec<(Part, u32)>> = vec![
            [Part::Intro, Part::NightShift, Part::Neon, Part::Fade].iter().map(|p| (*p, 8)).collect(),
            [Part::Swell, Part::Fade, Part::Intro, Part::NightShift].iter().map(|p| (*p, 6)).collect(),
        ];
        for seed in 0..8 {
            let r = Recipe { style: Style::QuietHours, ..Recipe::random(seed) };
            plans.push(random_plan(&r, 52.0, (4, 4), 40));
        }
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::QuietHours, ..Recipe::random(i as u64) }, 52.0, (4, 4), plan);
            for t in &p.tracks {
                let cc: Vec<i16> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(11)).map(|c| c.value).collect();
                assert!(cc.windows(2).all(|w| (w[1] - w[0]).abs() <= 8), "{plan:?} {}: {cc:?}", t.name);
            }
        }
    }

    /// Any arrangement and metre: the length exactly, and sound in every section.
    #[test]
    fn any_arrangement() {
        for (meter, bars) in [((4, 4), 9), ((3, 4), 24), ((6, 8), 17), ((5, 4), 33), ((4, 4), 3), ((15, 8), 20), ((7, 8), 40)] {
            let p = compose(&Recipe { style: Style::QuietHours, ..Recipe::random(7) }, 52.0, meter, bars);
            assert_eq!(p.bars(), bars.max(2));
            for (a, z) in p.block_ticks() {
                assert!(p.tracks.iter().any(|t| t.notes.iter().any(|n| n.start >= a && n.start < z)), "{meter:?} {bars}");
            }
        }
    }
}
