//! Glassmere (D44): soft piano over a drone, calm, spacious and quietly cinematic, a
//! slow aerial shot over still water at first light; gentle and hopeful, a little
//! distant. Beatless, about 58 bpm, F Lydian (the raised fourth lifts it, open rather
//! than sweet).
//!
//! A pure low drone of sine and triangle on the root, the fifth now and then, felt more
//! than heard, its filter breathing over some forty seconds; one soft, warm string-machine
//! pad slow to swell, low behind everything as a haze; and a solo felt piano, close and
//! soft, playing slow lines of two or three notes that come back a little changed, now and
//! then an open fifth or octave, with long silences between, the notes ringing and
//! overlapping a little, floating rather than counting time, drifting rather than
//! resolving. A heavy, airy reverb with a long pre-delay, so each note's touch stays clear
//! before it blooms. Once or twice at the height, a far-off high note of bowed glass.
//! Nothing else: no percussion, no field recordings.

use dd_dsp::fx::{EchoTime, Space};
use dd_dsp::patch::by_name;

use crate::canopy::{LYDIAN, Step, phrases, realise};
use crate::compose::{Recipe, near};
use crate::demo::GM_FONT;
use crate::nebula::{Writer, envelopes, ladder, ramp};
use crate::palette::Role;
use crate::project::{PPQ, Part, Project, Source, Strip, Track};
use crate::rng::Rng;
use crate::strata::Chord;

/// The usual arrangement: the drone and the haze, the piano arriving, its lines, the
/// glass far off at the height, and the piano gone before the drone.
pub(crate) fn plan(bars: u32) -> Vec<(Part, u32)> {
    let parts = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];
    let lens: [u32; 5] = if bars >= 24 { [4, 12, 12, 8, 8] } else { [2, 4, 4, 4, 4] };
    let lens = crate::project::share_bars(&lens, bars.max(2));
    parts.into_iter().zip(lens).filter(|(_, n)| *n > 0).collect()
}

/// The Lydian chords: the tonic with its ninth or major seventh, the major second (the
/// raised fourth is its third), the minor sixth and third, and the fifth with its ninth.
const I: Chord = Chord { root: 0, ivs: &[0, 4, 7, 14] };
const I7: Chord = Chord { root: 0, ivs: &[0, 4, 7, 11] };
const II: Chord = Chord { root: 2, ivs: &[0, 4, 7] };
const VI: Chord = Chord { root: 9, ivs: &[0, 3, 7, 10] };
const III: Chord = Chord { root: 4, ivs: &[0, 3, 7, 10] };
const V: Chord = Chord { root: 7, ivs: &[0, 4, 7, 14] };

/// Four bars a chord, sixteen round, never far from home.
const PROGS: [[Chord; 4]; 5] = [[I, II, I, V], [I, VI, II, I7], [I, II, VI, V], [I7, II, III, I], [I, III, II, I7]];

/// The layers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Drone,
    Haze,
    Piano,
    Glass,
}

const LAYERS: [Layer; 4] = [Layer::Drone, Layer::Haze, Layer::Piano, Layer::Glass];

/// How present a layer is `u` of the way through a section of this part.
fn presence(layer: Layer, part: Part, u: f64) -> f64 {
    use Layer::*;
    let end = if part == Part::Fade { 1.0 - ramp(u, 0.8, 1.0) } else { 1.0 };
    let v = match (part, layer) {
        (Part::Intro, Drone) => ramp(u, -0.1, 0.4),
        (Part::Intro, Haze) => 0.7 * ramp(u, 0.25, 1.0),
        (Part::Intro, _) => 0.0,
        (Part::Neon, Haze) => 0.7 + 0.3 * ramp(u, 0.0, 0.4),
        (Part::Neon, Piano) => ramp(u, -0.05, 0.25),
        (Part::Neon, Glass) => 0.0,
        (Part::Neon, _) => 1.0,
        (Part::Swell, Glass) => 0.0,
        (Part::Swell, _) => 1.0,
        (Part::NightShift, _) => 1.0,
        (Part::Fade, Drone) => 1.0,
        (Part::Fade, Haze) => 1.0 - 0.7 * ramp(u, 0.3, 0.85),
        (Part::Fade, Piano) => 1.0 - ramp(u, 0.4, 0.7),
        (Part::Fade, Glass) => 0.0,
    };
    v * end
}

/// How warmly it plays: rising a little towards the height, falling away.
fn intensity(part: Part, u: f64) -> f64 {
    match part {
        Part::Intro => 0.2,
        Part::Neon => 0.3 + 0.1 * u,
        Part::Swell => 0.4 + 0.2 * u,
        Part::NightShift => 0.6 + 0.2 * (u / 0.6).min(1.0),
        Part::Fade => 0.7 - 0.5 * u,
    }
}

/// Glassmere's instruments: the drone deep and centred, the haze wide and low and dulled
/// (no shimmer over it), the piano close and soft into a big hall, the glass far off.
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
        add("Drone", Role::Drone, synth("Still Drone"), Strip { reverb: 0.3, width: 1.2, gain_db: -14.0, ..s }),
        add(
            "Haze",
            Role::Strings,
            synth("Dawn Strings"),
            Strip { reverb: 0.55, width: 1.8, ensemble: true, gain_db: -16.0, high_cut: 2800.0, ..s },
        ),
        add(
            "Felt Piano",
            Role::Keys,
            gm(0, "Grand Piano"),
            Strip { reverb: 0.7, echo: 0.06, pan: -0.05, gain_db: 4.0, high_cut: 2400.0, ..s },
        ),
        add("Glass", Role::Drone, gm(92, "Bowed Glass"), Strip { reverb: 0.85, width: 1.6, pan: 0.3, gain_db: 0.0, low_cut: 400.0, ..s }),
    ]
}

/// Write Glassmere into `p`: its instruments, its mix and its notes.
pub(crate) fn write(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], _density: f64) {
    p.tracks.clear();
    let tr = tracks(p);
    // a heavy, airy hall with a long pre-delay; barely any echo; the lightest tape
    p.fx.space = Space::Cloud;
    p.fx.size = 0.9;
    p.fx.tone = 0.55;
    p.fx.motion = 0.35;
    p.fx.predelay = 0.45;
    p.fx.low_cut = 0.5;
    p.fx.width = 1.0;
    p.fx.duck = 0.15;
    p.fx.shimmer = 0.0;
    p.fx.freeze = false;
    p.fx.ensemble = 0.15;
    p.fx.drift = 0.0;
    p.fx.detune = 0.0;
    p.fx.tape = 0.12;
    p.fx.echo.time = EchoTime::Half;
    p.fx.echo.feedback = 0.25;
    p.fx.echo.tone = 0.35;
    p.fx.echo.ping_pong = true;
    p.fx.echo.to_reverb = 0.7;
    p.fx.echo.wow = 0.1;
    p.master_db = 11.5;

    let bar = p.bar_ticks();
    let q = PPQ / 2;
    let end = secs.last().map_or(bar, |s| s.2);
    let mut hr = Rng::stream(r.seed, "glassmere-harmony");
    let prog = *hr.pick(&PROGS);
    // the piano's lines: the seed's few, one most of all, each time a little changed
    let motifs = phrases(r.seed, "glassmere-piano");
    let mut pr = Rng::stream(r.seed, "glassmere-piano-play");
    let mut dr = Rng::stream(r.seed, "glassmere-drone");
    let mut gr = Rng::stream(r.seed, "glassmere-glass");
    let mut w = Writer {
        notes: vec![Vec::new(); p.tracks.len()],
        ctrls: vec![Vec::new(); p.tracks.len()],
        end,
        touch: Rng::stream(r.seed, "glassmere-touch"),
    };
    let root = r.root as i32;
    let pitch = |rel_pc: i32, target: i32| near(((root + rel_pc).rem_euclid(12)) as u8, target) as i32;
    let [drone, haze, piano, glass] = tr;
    let tonic = pitch(0, 62);
    let scale = ladder(&LYDIAN, -12, 24);

    let (env, force) = envelopes::<4>(secs, end, q, |l, part, u| presence(LAYERS[l], part, u), intensity);
    let nq = env.len();
    let at = |t: u32| ((t / q) as usize).min(nq.saturating_sub(1));
    let pres = |layer: Layer, t: u32| env[at(t)][LAYERS.iter().position(|l| *l == layer).unwrap_or(0)];
    let inten = |t: u32| force[at(t)];
    let vel = |base: f64, t: u32| base * (0.75 + 0.25 * inten(t));
    let beats = |b: f64| (b * PPQ as f64).round() as u32;
    // (the piano's lines leave long silences: the bar it may next play from)
    let mut next_piano = 0;
    let mut glass_notes: Vec<(u32, u32)> = Vec::new();
    let glass_wanted = gr.range(1, 2) as usize;

    for (si, &(part, a, z)) in secs.iter().enumerate() {
        let nb = (z - a).div_ceil(bar);
        let last = si + 1 == secs.len();
        let zz = if last { end } else { z };
        let chord_at =
            |k: u32| -> Chord { if part == Part::Intro || (last && k + 4 >= nb && nb >= 6) { I } else { prog[(k / 4) as usize % 4] } };
        // the drone: the root, deep, through the section and into the next
        w.note(drone, a, (zz - a) + bar, pitch(0, 41), 80.0);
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
            // the fifth under the drone now and then, while the tonic holds
            if new_chord && matches!(chord.root, 0) && part != Part::Intro && dr.chance(0.4) {
                w.note(drone, t_bar + beats(1.0), len.saturating_sub(beats(1.0)), pitch(7, 48), 58.0);
            }
            // the haze: root, fifth and third, low and close, one layer
            if new_chord && pres(Layer::Haze, t_bar + bar) > 0.03 {
                for (j, pc) in [pcs[0], pcs[2], pcs[1]].iter().enumerate() {
                    w.note(haze, t_bar, len, pitch(*pc, [48, 55, 60][j]), vel(62.0, t_bar));
                }
            }
            // the piano: a short line, then a long silence
            let pp = pres(Layer::Piano, t_bar);
            if t_bar >= next_piano && pp > 0.15 && pr.chance(0.45 + 0.4 * pp) {
                let mut motif: Vec<Step> = if pr.chance(0.7) { motifs[0].clone() } else { motifs[1 + pr.range(0, 1) as usize].clone() };
                // a little changed each time: a note a step away, or the last left off
                if motif.len() > 2 && pr.chance(0.35) {
                    let i = pr.range(1, motif.len() as i32 - 1) as usize;
                    motif[i].step += *pr.pick(&[-1, 1]);
                }
                if motif.len() > 2 && pr.chance(0.25) {
                    motif.pop();
                }
                let from = t_bar + beats(*pr.pick(&[0.0, 0.5, 1.0, 2.0]));
                let target = *pr.pick(&[65, 67, 69, 72, 74]);
                let mut notes = realise(&motif, chord, &LYDIAN, target - tonic, (-5, 17));
                // drifting rather than resolving: often the last note a step off the chord
                if pr.chance(0.45)
                    && let Some(lastn) = notes.last_mut()
                    && let Some(i) = scale.iter().position(|&x| x == lastn.2)
                {
                    lastn.2 = scale[(i + 1).min(scale.len() - 1)];
                }
                let n = notes.len();
                for (j, (s, l, rel)) in notes.into_iter().enumerate() {
                    // floating, not counting: each note a little early or late
                    let t = (from + beats(s)).saturating_add_signed(pr.range(-(PPQ as i32) / 8, PPQ as i32 / 6));
                    if t < zz && pres(Layer::Piano, t) > 0.1 {
                        let ring = beats(l + if j + 1 == n { 4.0 } else { 1.5 });
                        let v = vel(if j == 0 { 44.0 } else { 38.0 }, t);
                        w.note(piano, t, ring, tonic + rel, v);
                        // now and then an open fifth or octave under the first note
                        if j == 0 && pr.chance(0.25) {
                            let fifth = rel - 7;
                            let under = if LYDIAN.contains(&fifth.rem_euclid(12)) && pr.chance(0.6) { fifth } else { rel - 12 };
                            w.note(piano, t, ring, tonic + under, v * 0.8);
                        }
                    }
                }
                // and then silence: two to four bars
                next_piano = t_bar + bar * pr.range(2, 4) as u32;
            }
            // the glass: once or twice at the height, one high note far off
            let in_chord = k % 4;
            if part == Part::NightShift
                && in_chord == 0
                && glass_notes.len() < glass_wanted
                && k + 3 <= nb
                && pres(Layer::Glass, t_bar + bar) > 0.5
                && (glass_notes.is_empty() || gr.chance(0.6))
            {
                let len = 3 * bar;
                w.note(glass, t_bar + beats(1.0), len, pitch(*gr.pick(&[pcs[0], pcs[2]]), 79), 100.0);
                glass_notes.push((t_bar + beats(1.0), len));
            }
        }
    }

    // expression a quaver at a time; the drone's filter breathing over forty seconds,
    // the haze's warming with the light; the glass swelling in and out
    let secs_per_tick = 60.0 / p.bpm / PPQ as f64;
    let breath = |t: u32| (t as f64 * secs_per_tick / 40.0 * std::f64::consts::TAU).sin();
    for (ti, layer) in LAYERS.iter().enumerate() {
        let track = tr[ti];
        let (mut l11, mut l74) = (-1.0, -1.0);
        let mut t = 0;
        while t < end {
            let v = match layer {
                Layer::Piano => 127.0 * (0.6 + 0.4 * pres(*layer, t)),
                Layer::Glass => {
                    let s = glass_notes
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
                Layer::Drone => Some(58.0 + 12.0 * breath(t)),
                Layer::Haze => Some(46.0 + 18.0 * inten(t)),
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
        t.ctrls.retain(|c| c.tick < end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compose::{Mode, Style, compose};
    use crate::project::CtrlKind;

    fn piece(seed: u64, bars: u32) -> Project {
        let mut r = Recipe { style: Style::Glassmere, ..Recipe::random(seed) };
        Style::Glassmere.settle(&mut r);
        compose(&r, Style::Glassmere.tempo(), (4, 4), bars)
    }

    fn starts(p: &Project, name: &str, (a, b): (u32, u32)) -> usize {
        p.tracks.iter().filter(|t| t.name == name).flat_map(|t| &t.notes).filter(|n| n.start >= a && n.start < b).count()
    }

    /// Only the drone, the haze, the piano and the glass: no drums, no field sounds, no
    /// beds; F Lydian; the drone first, the piano after, the glass only at the height,
    /// once or twice, and the piano gone before the end.
    #[test]
    fn piano_and_drone_alone() {
        for seed in 0..12 {
            let p = piece(seed, 44);
            assert_eq!(p.recipe.map(|r| (r.root, r.mode)), Some((5, Mode::Lydian)));
            let names: Vec<&str> = p.tracks.iter().map(|t| t.name.as_str()).collect();
            assert_eq!(names, ["Drone", "Haze", "Felt Piano", "Glass"], "seed {seed}");
            let b = p.block_ticks();
            assert_eq!(b.len(), 5);
            assert!(starts(&p, "Drone", b[0]) >= 1, "seed {seed}");
            assert_eq!(starts(&p, "Felt Piano", b[0]), 0, "seed {seed}");
            assert!(starts(&p, "Felt Piano", b[1]) + starts(&p, "Felt Piano", b[2]) >= 3, "seed {seed}");
            let glass = p.tracks.iter().find(|t| t.name == "Glass").unwrap();
            assert!((1..=2).contains(&glass.notes.len()), "seed {seed}: {} glass notes", glass.notes.len());
            assert!(glass.notes.iter().all(|n| n.start >= b[3].0 && n.start < b[3].1), "seed {seed}");
            let tail = b[4].0 + (b[4].1 - b[4].0) * 3 / 4;
            assert_eq!(starts(&p, "Felt Piano", (tail, p.end_tick())), 0, "seed {seed}");
        }
    }

    /// The piano is sparse and soft, and every tuned note is in the mode.
    #[test]
    fn sparse_soft_and_lydian() {
        for seed in 0..20 {
            let p = piece(seed, 44);
            let bars = p.bars() as usize;
            let piano = p.tracks.iter().find(|t| t.name == "Felt Piano").unwrap();
            assert!(piano.notes.len() <= bars * 3 / 2, "seed {seed}: {} piano notes in {bars} bars", piano.notes.len());
            assert!(piano.notes.iter().all(|n| n.vel <= 60), "seed {seed}");
            for t in &p.tracks {
                for n in &t.notes {
                    let pc = (n.key as i32 - 5).rem_euclid(12);
                    assert!(LYDIAN.contains(&pc), "seed {seed} {}: {}", t.name, n.key);
                }
            }
        }
    }

    /// The drone's filter breathes slowly: a cycle of about forty seconds.
    #[test]
    fn the_drone_breathes() {
        let p = piece(3, 44);
        let drone = p.tracks.iter().find(|t| t.name == "Drone").unwrap();
        let cc: Vec<(u32, i16)> = drone.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(74)).map(|c| (c.tick, c.value)).collect();
        let (lo, hi) = (cc.iter().map(|c| c.1).min().unwrap(), cc.iter().map(|c| c.1).max().unwrap());
        assert!(hi - lo >= 20, "{lo}..{hi}");
        let lowest = cc.iter().find(|c| c.1 == lo).unwrap().0;
        let highest = cc.iter().find(|c| c.1 == hi).unwrap().0;
        let half = p.tick_secs(lowest.abs_diff(highest));
        assert!((15.0..25.0).contains(&half), "half a breath {half} s");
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
            let r = Recipe { style: Style::Glassmere, ..Recipe::random(seed) };
            plans.push(random_plan(&r, 58.0, (4, 4), 40));
        }
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::Glassmere, ..Recipe::random(i as u64) }, 58.0, (4, 4), plan);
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
            let p = compose(&Recipe { style: Style::Glassmere, ..Recipe::random(7) }, 58.0, meter, bars);
            assert_eq!(p.bars(), bars.max(2));
            for (a, z) in p.block_ticks() {
                assert!(p.tracks.iter().any(|t| t.notes.iter().any(|n| n.start >= a && n.start < z)), "{meter:?} {bars}");
            }
        }
    }
}
