//! Sunreel (D50): bright, golden and uplifting, a late-summer morning drive or a slow,
//! sunlit montage; rich and layered but never crowded, hopeful and gently nostalgic, a
//! little worn. 86 bpm, a relaxed, lightly swung half-time groove, E♭ major in sevenths
//! and ninths, a chord a bar (two now and then).
//!
//! A warm tine electric piano leads, its chords voiced wide and left to ring and overlap,
//! rising into each phrase's last chord; a softer, glassier FM electric piano holds the
//! chords' inner tones under it, panned apart. A bright electric harp catches the light
//! now and then, short arpeggios and glissandos rising (sometimes falling) over the
//! chords. A string-machine pad under everything, faint air high above it; a round bass
//! on the root and fifth, walking now and then; a soft, dusty brush kit: the kick on one
//! and three, a muted rim or brush behind the beat, swung shaker and hats, no fills. The
//! keys, harp and pad warble like worn tape; vinyl dust, tape and a medium hall over it.

use dd_dsp::fx::{EchoTime, Space};
use dd_dsp::kit::fx;
use dd_dsp::patch::by_name;
use dd_dsp::sampler::KitKind;

use crate::canopy::{AMBIENT_FONT, wobble};
use crate::compose::{Recipe, near};
use crate::demo::GM_FONT;
use crate::nebula::{Writer, envelopes, ladder, ramp};
use crate::palette::Role;
use crate::project::{PPQ, Part, Project, Source, Strip, Track};
use crate::rng::Rng;
use crate::strata::Chord;

/// The sound added to the palette for Sunreel: the other styles leave it out of their
/// choosing, so every recipe they had still sounds as it did.
pub(crate) const SUNREEL_SOUNDS: [&str; 1] = ["Sun Harp"];

/// The usual arrangement: the pianos and pad alone, the beat and bass coming in, the
/// glass piano and the full groove, the brightest with the air, and the pianos alone
/// again, rising to the last chord.
pub(crate) fn plan(bars: u32) -> Vec<(Part, u32)> {
    let parts = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];
    let lens: [u32; 5] = if bars >= 24 { [4, 8, 8, 8, 4] } else { [2, 4, 4, 4, 2] };
    let lens = crate::project::share_bars(&lens, bars.max(2));
    parts.into_iter().zip(lens).filter(|(_, n)| *n > 0).collect()
}

/// The major scale.
pub(crate) const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// Lush major-key chords: the tonic and fourth with their major sevenths and ninths, the
/// sixth and second with their sevenths and ninths, the third with its seventh, the
/// fifth suspended (its eleventh and ninth) or with its ninth, and the tonic suspended.
const I9: Chord = Chord { root: 0, ivs: &[0, 4, 7, 11, 14] };
const IV9: Chord = Chord { root: 5, ivs: &[0, 4, 7, 11, 14] };
const VI9: Chord = Chord { root: 9, ivs: &[0, 3, 7, 10, 14] };
const II9: Chord = Chord { root: 2, ivs: &[0, 3, 7, 10, 14] };
const III7: Chord = Chord { root: 4, ivs: &[0, 3, 7, 10] };
const V9SUS: Chord = Chord { root: 7, ivs: &[0, 5, 7, 10, 14] };
const V9: Chord = Chord { root: 7, ivs: &[0, 4, 7, 14] };

/// A chord a bar, four bars round.
const PROGS: [[Chord; 4]; 5] = [[I9, IV9, VI9, V9SUS], [I9, III7, IV9, V9], [IV9, I9, II9, V9SUS], [I9, VI9, II9, IV9], [VI9, IV9, I9, V9]];

/// The layers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Dust,
    Beat,
    Bass,
    Tines,
    Glass,
    Harp,
    Strings,
    Air,
}

const LAYERS: [Layer; 8] = [Layer::Dust, Layer::Beat, Layer::Bass, Layer::Tines, Layer::Glass, Layer::Harp, Layer::Strings, Layer::Air];

/// How present a layer is `u` of the way through a section of this part.
fn presence(layer: Layer, part: Part, u: f64) -> f64 {
    use Layer::*;
    let end = if part == Part::Fade { 1.0 - ramp(u, 0.85, 1.0) } else { 1.0 };
    let v = match (part, layer) {
        (_, Dust) => 1.0,
        (Part::Intro, Tines) => ramp(u, -0.2, 0.15),
        (Part::Intro, Strings) => ramp(u, -0.1, 0.4),
        (Part::Intro, Harp) => 0.7,
        (Part::Intro, _) => 0.0,
        (Part::Neon, Beat | Bass) => ramp(u, -0.05, 0.15),
        (Part::Neon, Glass) => 0.7 * ramp(u, 0.4, 1.0),
        (Part::Neon, Harp) => 0.7,
        (Part::Neon, Air) => 0.0,
        (Part::Neon, _) => 1.0,
        (Part::Swell, Air) => 0.6 * ramp(u, 0.3, 1.0),
        (Part::Swell, _) => 1.0,
        (Part::NightShift, _) => 1.0,
        (Part::Fade, Beat) => 1.0 - ramp(u, 0.05, 0.35),
        (Part::Fade, Bass) => 1.0 - ramp(u, 0.15, 0.5),
        (Part::Fade, Glass) => 1.0 - ramp(u, 0.2, 0.6),
        (Part::Fade, Air) => 1.0 - ramp(u, 0.0, 0.5),
        (Part::Fade, Harp) => 0.8,
        (Part::Fade, Strings | Tines) => 1.0,
    };
    v * end
}

/// How brightly it plays: rising to the fullest, settling at the end.
fn intensity(part: Part, u: f64) -> f64 {
    match part {
        Part::Intro => 0.4,
        Part::Neon => 0.5 + 0.1 * u,
        Part::Swell => 0.6 + 0.15 * u,
        Part::NightShift => 0.75 + 0.2 * (u / 0.6).min(1.0),
        Part::Fade => 0.7 - 0.2 * u,
    }
}

/// Sunreel's instruments: the dust dry and dulled, the brush kit and bass soft and low,
/// the tine piano a little left and the glass piano a little right, the harp into the
/// echo and the chorus, the strings wide through the ensemble, the air faint and high.
fn tracks(p: &mut Project) -> [usize; 8] {
    let s = Strip::default();
    let mut add = |name: &str, role: Role, source: Source, strip: Strip| {
        let i = p.tracks.len();
        p.tracks.push(Track { strip, role: Some(role), ..Track::new(name, source, i) });
        i
    };
    let font = |file: &str, bank: u16, program: u8, name: &str| Source::SoundFont { font: file.into(), bank, program, name: name.into() };
    [
        add("Vinyl Dust", Role::City, Source::Kit(KitKind::CityFx), Strip { reverb: 0.0, gain_db: -10.0, high_cut: 8000.0, ..s }),
        add("Drums", Role::Drums, font(GM_FONT, 128, 40, "Brush"), Strip { reverb: 0.3, gain_db: 1.0, high_cut: 6000.0, ..s }),
        add("Bass", Role::Bass, font(GM_FONT, 0, 33, "Finger Bass"), Strip { reverb: 0.05, gain_db: -5.0, high_cut: 1000.0, ..s }),
        add(
            "Tines",
            Role::Keys,
            font(GM_FONT, 8, 4, "Chorused Tine EP"),
            Strip { reverb: 0.4, echo: 0.08, pan: -0.22, gain_db: 2.0, high_cut: 7000.0, ..s },
        ),
        add(
            "Glass EP",
            Role::Keys,
            font(GM_FONT, 0, 5, "FM Electric Piano"),
            Strip { reverb: 0.45, pan: 0.28, gain_db: 1.0, high_cut: 5000.0, ..s },
        ),
        add(
            "Sun Harp",
            Role::Pluck,
            Source::Synth(by_name("Sun Harp")),
            Strip { reverb: 0.5, echo: 0.35, pan: 0.15, width: 1.5, ensemble: true, gain_db: -10.0, high_cut: 8000.0, ..s },
        ),
        add(
            "Strings",
            Role::Strings,
            Source::Synth(by_name("Dawn Strings")),
            Strip { reverb: 0.5, width: 1.7, ensemble: true, gain_db: -12.0, high_cut: 4000.0, ..s },
        ),
        add(
            "Air",
            Role::Pad,
            font(AMBIENT_FONT, 0, 91, "Airy Choir"),
            Strip { reverb: 0.7, width: 1.8, gain_db: -13.0, low_cut: 600.0, high_cut: 7000.0, ..s },
        ),
    ]
}

/// A chord voiced wide for the tine piano: the root low, then its seventh, third, ninth
/// and fifth climbing at least a third apart, so the voicing is open and the top sings.
fn spread(chord: Chord, pitch: &impl Fn(i32, i32) -> i32) -> Vec<i32> {
    let mut out = vec![pitch(chord.root, 48)];
    let order = [10, 11, 3, 4, 14, 2, 5, 7];
    let mut last = 54;
    for iv in order.into_iter().filter(|iv| chord.ivs.contains(iv)) {
        let mut k = pitch(chord.root + iv, last + 4);
        while k < last + 3 {
            k += 12;
        }
        out.push(k);
        last = k;
    }
    out
}

/// Write Sunreel into `p`: its instruments, its mix and its notes.
pub(crate) fn write(p: &mut Project, r: &Recipe, secs: &[(Part, u32, u32)], _density: f64) {
    p.tracks.clear();
    let tr = tracks(p);
    // a warm, medium hall, a dotted echo for the harp, light chorus and soft tape
    p.fx.space = Space::Hall;
    p.fx.size = 0.55;
    p.fx.tone = 0.45;
    p.fx.motion = 0.4;
    p.fx.predelay = 0.05;
    p.fx.low_cut = 0.5;
    p.fx.width = 0.9;
    p.fx.duck = 0.15;
    p.fx.shimmer = 0.0;
    p.fx.freeze = false;
    p.fx.ensemble = 0.3;
    p.fx.drift = 0.0;
    p.fx.detune = 0.0;
    p.fx.tape = 0.4;
    p.fx.echo.time = EchoTime::DottedEighth;
    p.fx.echo.feedback = 0.3;
    p.fx.echo.tone = 0.35;
    p.fx.echo.ping_pong = true;
    p.fx.echo.to_reverb = 0.4;
    p.fx.echo.wow = 0.25;
    p.master_db = 7.5;

    let bar = p.bar_ticks();
    let beat = p.beat_ticks();
    let beats = (bar / beat).max(1);
    let q = PPQ / 2;
    let end = secs.last().map_or(bar, |s| s.2);
    let mut hr = Rng::stream(r.seed, "sunreel-harmony");
    let prog = *hr.pick(&PROGS);
    let mut kr = Rng::stream(r.seed, "sunreel-keys");
    let mut harp_r = Rng::stream(r.seed, "sunreel-harp");
    let mut br = Rng::stream(r.seed, "sunreel-bass");
    let mut dr = Rng::stream(r.seed, "sunreel-beat");
    let mut w = Writer {
        notes: vec![Vec::new(); p.tracks.len()],
        ctrls: vec![Vec::new(); p.tracks.len()],
        end,
        touch: Rng::stream(r.seed, "sunreel-touch"),
    };
    let root = r.root as i32;
    let pitch = |rel_pc: i32, target: i32| near(((root + rel_pc).rem_euclid(12)) as u8, target) as i32;
    let [dust, drums, bass, tines, glass, harp, strings, air] = tr;
    let scale: Vec<i32> = MAJOR.iter().map(|x| (x + root).rem_euclid(12)).collect();

    let (env, force) = envelopes::<8>(secs, end, q, |l, part, u| presence(LAYERS[l], part, u), intensity);
    let nq = env.len();
    let at = |t: u32| ((t / q) as usize).min(nq.saturating_sub(1));
    let pres = |layer: Layer, t: u32| env[at(t)][LAYERS.iter().position(|l| *l == layer).unwrap_or(0)];
    let inten = |t: u32| force[at(t)];
    let vel = |base: f64, t: u32| base * (0.75 + 0.25 * inten(t));
    // (a lazy feel: always a little behind, never ahead)
    let mut loose = Rng::stream(r.seed, "sunreel-loose");
    let mut behind = |t: u32, most: i32| t + loose.range(4, most) as u32;
    // swung quavers: the second of each pair late
    let swing = |b: u32, second: bool| b * beat + if second { beat * 3 / 5 } else { 0 };

    // the record's dust and a breath of tape, all the way through
    w.note(dust, 0, end, fx::CRACKLE as i32, 70.0);
    w.note(dust, 0, end, fx::TAPE_HISS as i32, 34.0);

    let mut keys_starts = Vec::new();
    let mut harp_starts = Vec::new();
    let mut next_harp = 0;
    let mut pad_held: Vec<(i32, usize)> = Vec::new();
    for (si, &(part, a, z)) in secs.iter().enumerate() {
        let nb = (z - a).div_ceil(bar);
        let last = si + 1 == secs.len();
        let zz = if last { end } else { z };
        let chord_at = |k: u32| -> Chord { if last && k + 2 >= nb { I9 } else { prog[k as usize % 4] } };
        for k in 0..nb {
            let t_bar = a + k * bar;
            if t_bar >= zz {
                break;
            }
            let chord = chord_at(k);
            let next = chord_at(k + 1);
            let in_four = k % 4;
            // two chords in a phrase's last bar now and then: the fifth lifting it home
            let lift = in_four == 3 && chord.root != 7 && beats >= 4 && !last && kr.chance(0.5);
            let halves: Vec<(u32, u32, Chord)> =
                if lift { vec![(t_bar, 2 * beat, chord), (t_bar + 2 * beat, bar - 2 * beat, V9)] } else { vec![(t_bar, bar, chord)] };

            // the tine piano: the chord wide, rolled a little, ringing over the next;
            // in the groove, struck again softly on the and of three
            if pres(Layer::Tines, t_bar) > 0.05 {
                for &(t0, len, c) in &halves {
                    let t = behind(t0, 30);
                    let v = vel(kr.range_f(58.0, 66.0), t0);
                    for (j, key) in spread(c, &pitch).into_iter().enumerate() {
                        w.note(tines, t + 14 * j as u32, len + beat, key, if j == 0 { v - 6.0 } else { v - j as f64 });
                    }
                    keys_starts.push(t);
                }
                if !lift && beats >= 4 && matches!(part, Part::Swell | Part::NightShift) && kr.chance(0.45) {
                    let t = behind(swing(2, true) + t_bar, 30);
                    for key in spread(chord, &pitch).into_iter().skip(1) {
                        w.note(tines, t, bar - swing(2, true) + beat / 2, key, vel(46.0, t_bar));
                    }
                }
                // a phrase's last bar rises into the next: three notes stepping up to the
                // next chord's top voice
                if in_four == 3 && beats >= 4 && pres(Layer::Tines, t_bar) > 0.5 && kr.chance(0.6 + 0.3 * inten(t_bar)) {
                    let top = *spread(next, &pitch).last().unwrap_or(&72);
                    let lad = ladder(&scale, top - 12, top);
                    let n = lad.len();
                    if n >= 4 {
                        for (j, &key) in lad[n - 4..n - 1].iter().enumerate() {
                            let t = behind(t_bar + swing(2, j == 1) + if j == 2 { beat } else { 0 }, 24);
                            w.note(tines, t, beat, key, vel(54.0 + 3.0 * j as f64, t_bar));
                        }
                    }
                }
            }
            // the glass piano: the chord's inner tones held softly, now and then a slow
            // step towards the next chord's third
            if pres(Layer::Glass, t_bar) > 0.05 {
                for &(t0, len, c) in &halves {
                    let inner: Vec<i32> = c.ivs.iter().filter(|&&iv| [3, 4, 10, 11, 14].contains(&iv)).map(|iv| c.root + iv).collect();
                    for (j, &pc) in inner.iter().take(3).enumerate() {
                        w.note(glass, behind(t0, 20), len.saturating_sub(beat / 4), pitch(pc, 64 + 4 * j as i32), vel(48.0, t0));
                    }
                }
                if !lift && beats >= 4 && part == Part::NightShift && k % 2 == 1 && kr.chance(0.5) {
                    let to = pitch(next.root + next.ivs[1], 72);
                    let lad = ladder(&scale, to - 5, to);
                    if let Some(&from) = lad.first() {
                        w.note(glass, behind(t_bar + 2 * beat, 20), 2 * beat, from, vel(50.0, t_bar));
                    }
                }
            }
            // the strings: the chord's root, fifth, third and seventh, held as long as they
            // last from chord to chord (a slow pad isn't struck again)
            if pres(Layer::Strings, t_bar + bar / 2) > 0.03 {
                for &(t0, len, c) in &halves {
                    let want: Vec<i32> = [0usize, 2, 1, 3]
                        .iter()
                        .filter_map(|&i| c.ivs.get(i))
                        .enumerate()
                        .map(|(j, iv)| pitch(c.root + iv, [53, 57, 62, 66][j]))
                        .collect();
                    // (a note the last chord had rings on)
                    let keep: Vec<(i32, usize)> = pad_held.iter().copied().filter(|(k, _)| want.contains(k)).collect();
                    for &key in &want {
                        if let Some(&(_, ni)) = keep.iter().find(|(k, _)| *k == key) {
                            if let Some(n) = w.notes[strings].get_mut(ni) {
                                n.len = (t0 + len).saturating_sub(n.start).min(end - n.start);
                            }
                        } else {
                            w.note(strings, t0, len, key, vel(62.0, t0));
                        }
                    }
                    let base = w.notes[strings].len();
                    pad_held = want
                        .iter()
                        .map(|&key| {
                            let i = w.notes[strings].iter().rposition(|n| n.key as i32 == key).unwrap_or(base);
                            (key, i)
                        })
                        .collect();
                }
            } else {
                pad_held.clear();
            }
            // the air: root and fifth high above, a phrase at a time
            if in_four == 0 && pres(Layer::Air, t_bar + bar) > 0.05 {
                let len = (4 * bar).min(zz.saturating_sub(t_bar));
                w.note(air, t_bar, len, pitch(chord.root, 76), vel(56.0, t_bar));
                w.note(air, t_bar, len, pitch(chord.root + 7, 83), vel(52.0, t_bar));
            }
            // the harp: a short flourish now and then, catching the light: an arpeggio
            // rising (once in a while falling), or a quick glissando up the scale
            let hp = pres(Layer::Harp, t_bar);
            if t_bar >= next_harp && hp > 0.3 && harp_r.chance(0.35 + 0.3 * hp) {
                let start = t_bar + beat * harp_r.range(1, beats.saturating_sub(1).max(1) as i32) as u32;
                let tones: Vec<i32> = chord.ivs.iter().map(|iv| (chord.root + iv + root).rem_euclid(12)).collect();
                let (keys, step): (Vec<i32>, u32) = if harp_r.chance(0.3) {
                    (ladder(&scale, 74, 91).into_iter().step_by(1).take(9).collect(), PPQ / 8)
                } else {
                    let mut up: Vec<i32> = ladder(&tones, 67, 91).into_iter().take(harp_r.range(5, 7) as usize).collect();
                    if harp_r.chance(0.25) {
                        up.reverse();
                    }
                    (up, PPQ / 4)
                };
                for (j, &key) in keys.iter().enumerate() {
                    let t = start + j as u32 * step;
                    if t < zz {
                        w.note(harp, t, beat * 3, key, vel(62.0 - 1.5 * j as f64, t));
                        harp_starts.push(t);
                    }
                }
                next_harp = t_bar + bar * harp_r.range(2, 4) as u32;
            }
            // the bass: the root long, the fifth on three, now and then a step walking
            // into the next chord
            if pres(Layer::Bass, t_bar) > 0.05 {
                for &(t0, len, c) in &halves {
                    let rt = pitch(c.root, 39);
                    if len >= 3 * beat && beats >= 4 {
                        w.note(bass, behind(t0, 18), 2 * beat - beat / 6, rt, vel(76.0, t0));
                        let fifth = pitch(c.root + 7, rt + 7);
                        let walk = next.root != c.root && br.chance(0.3);
                        w.note(bass, behind(t0 + 2 * beat, 18), if walk { beat } else { len - 2 * beat - beat / 6 }, fifth, vel(66.0, t0));
                        if walk {
                            let to = pitch(next.root, 39);
                            let lad = ladder(&scale, to - 3, to + 3);
                            let step = if to > fifth { lad.iter().rev().find(|&&x| x < to) } else { lad.iter().find(|&&x| x > to) };
                            if let Some(&s) = step {
                                w.note(bass, behind(t0 + 3 * beat, 18), beat - beat / 6, s, vel(62.0, t0));
                            }
                        }
                    } else {
                        w.note(bass, behind(t0, 18), len.saturating_sub(beat / 6), rt, vel(74.0, t0));
                    }
                }
            }
            // the beat: the kick on one and three, a rim (then a brush) behind two and
            // four, a shaker (then hats) swung; soft, dusty, no fills
            let dp = pres(Layer::Beat, t_bar);
            // (in the last part it stops two-fifths of the way through: the pianos end alone)
            let stopped = part == Part::Fade && k * 5 >= nb * 2;
            if dp > 0.05 && !stopped {
                let full = matches!(part, Part::Swell | Part::NightShift);
                for b in 0..beats {
                    if b % 2 == 0 {
                        w.note(drums, behind(t_bar + b * beat, 10), beat / 2, 36, vel(if b == 0 { 72.0 } else { 62.0 }, t_bar));
                    } else if full || part == Part::Fade {
                        let hit = if part == Part::NightShift { 38 } else { 37 };
                        w.note(drums, t_bar + b * beat + 24 + dr.range(0, 16) as u32, beat / 2, hit, vel(54.0, t_bar));
                    }
                    for second in [false, true] {
                        let t = behind(t_bar + swing(b, second), 14);
                        let v = if second { 26.0 } else { 36.0 } + dr.range(-3, 3) as f64;
                        w.note(drums, t, beat / 3, 82, vel(v, t_bar));
                        if full {
                            w.note(drums, t, beat / 3, 42, vel(v - 6.0, t_bar));
                        }
                    }
                }
            }
        }
    }
    // the warble: the pianos, harp and strings wavering a few cents like worn tape
    let secs_per_tick = 60.0 / p.bpm / PPQ as f64;
    wobble(&mut w.ctrls[tines], &keys_starts, 2 * bar, end, beat, secs_per_tick, 6.0);
    wobble(&mut w.ctrls[glass], &keys_starts, 2 * bar, end, beat, secs_per_tick, 5.0);
    wobble(&mut w.ctrls[harp], &harp_starts, 2 * bar, end, beat, secs_per_tick, 7.0);
    let pad_starts: Vec<u32> = w.notes[strings].iter().map(|n| n.start).collect();
    wobble(&mut w.ctrls[strings], &pad_starts, 4 * bar, end, beat, secs_per_tick, 5.0);

    // expression a quaver at a time; the strings opening a little as it brightens
    for (ti, layer) in LAYERS.iter().enumerate() {
        let track = tr[ti];
        let (mut l11, mut l74) = (-1.0, -1.0);
        let mut t = 0;
        while t < end {
            let v = match layer {
                Layer::Dust => 127.0 * pres(*layer, t),
                Layer::Tines | Layer::Harp => 127.0 * (0.6 + 0.4 * pres(*layer, t)),
                _ => 127.0 * pres(*layer, t) * (0.85 + 0.15 * inten(t)),
            };
            let v = if l11 < 0.0 { v.round() } else { (l11 + (v - l11).clamp(-8.0, 8.0)).round() };
            if v != l11 {
                w.cc(track, t, 11, v);
                l11 = v;
            }
            if *layer == Layer::Strings {
                let b = (50.0 + 20.0 * inten(t)).round();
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
        let mut r = Recipe { style: Style::Sunreel, ..Recipe::random(seed) };
        Style::Sunreel.settle(&mut r);
        compose(&r, Style::Sunreel.tempo(), (4, 4), bars)
    }

    fn track<'a>(p: &'a Project, name: &str) -> &'a Track {
        p.tracks.iter().find(|t| t.name == name).unwrap_or_else(|| panic!("{name}"))
    }

    fn starts(p: &Project, name: &str, (a, b): (u32, u32)) -> usize {
        p.tracks.iter().filter(|t| t.name == name).flat_map(|t| &t.notes).filter(|n| n.start >= a && n.start < b).count()
    }

    /// E♭ major; the pianos and pad open alone, the beat and bass after, the air only
    /// later, the beat gone before the end; every tuned note in the key.
    #[test]
    fn opens_on_the_pianos_and_grooves() {
        for seed in 0..10 {
            let p = piece(seed, 32);
            assert_eq!(p.recipe.map(|r| (r.root, r.mode)), Some((3, Mode::Major)));
            let b = p.block_ticks();
            assert_eq!(b.len(), 5);
            assert!(starts(&p, "Tines", b[0]) >= 3, "seed {seed}");
            for name in ["Drums", "Bass", "Air"] {
                assert_eq!(starts(&p, name, b[0]), 0, "seed {seed} {name}");
            }
            assert!(starts(&p, "Drums", b[2]) >= 20, "seed {seed}");
            assert!(starts(&p, "Air", b[3]) >= 1, "seed {seed}");
            let tail = b[4].0 + (b[4].1 - b[4].0) / 2;
            assert_eq!(starts(&p, "Drums", (tail, p.end_tick())), 0, "seed {seed}");
            for t in p.tracks.iter().filter(|t| !matches!(t.role, Some(Role::Drums | Role::City))) {
                for n in &t.notes {
                    let pc = (n.key as i32 - 3).rem_euclid(12);
                    assert!(MAJOR.contains(&pc), "seed {seed} {}: {}", t.name, n.key);
                }
            }
        }
    }

    /// The kick on one and three only, the rim and brush behind the beat, the shaker
    /// swung: its second quaver well past halfway.
    #[test]
    fn a_soft_swung_half_time_beat() {
        let p = piece(4, 32);
        let drums = track(&p, "Drums");
        let beat = p.beat_ticks();
        for n in drums.notes.iter().filter(|n| n.key == 36) {
            let off = n.start % (2 * beat);
            assert!(off < 12, "a kick off one and three: {}", n.start);
        }
        for n in drums.notes.iter().filter(|n| matches!(n.key, 37 | 38)) {
            let off = n.start % beat;
            assert!((20..48).contains(&off), "a backbeat not laid back: {off}");
        }
        let swung = drums.notes.iter().filter(|n| n.key == 82 && n.start % beat > beat / 2).map(|n| n.start % beat).min().unwrap();
        assert!(swung >= beat * 3 / 5, "{swung}");
    }

    /// The harp's flourishes are highlights: two to four bars apart at least.
    #[test]
    fn the_harp_sparkles_now_and_then() {
        for seed in 0..10 {
            let p = piece(seed, 48);
            let bar = p.bar_ticks();
            let harp = track(&p, "Sun Harp");
            let mut runs: Vec<u32> = Vec::new();
            for n in &harp.notes {
                if runs.last().is_none_or(|&s| n.start >= s + bar) {
                    runs.push(n.start);
                }
            }
            assert!(runs.len() >= 3, "seed {seed}: {} flourishes", runs.len());
            assert!(runs.windows(2).all(|w| w[1] - w[0] >= bar), "seed {seed}");
            assert!(harp.notes.len() <= p.bars() as usize * 3, "seed {seed}");
        }
    }

    /// The pianos, harp and strings warble: pitch bends of a few cents at most.
    #[test]
    fn the_warble_is_gentle() {
        let p = piece(2, 32);
        for name in ["Tines", "Glass EP", "Sun Harp", "Strings"] {
            let bends: Vec<i16> = track(&p, name).ctrls.iter().filter(|c| c.kind == CtrlKind::Bend).map(|c| c.value).collect();
            assert!(!bends.is_empty(), "{name}");
            // 8 cents of a two-semitone range is 328
            assert!(bends.iter().all(|b| b.abs() <= 330), "{name}");
        }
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
            let r = Recipe { style: Style::Sunreel, ..Recipe::random(seed) };
            plans.push(random_plan(&r, 86.0, (4, 4), 40));
        }
        for (i, plan) in plans.iter().enumerate() {
            let p = compose_plan(&Recipe { style: Style::Sunreel, ..Recipe::random(i as u64) }, 86.0, (4, 4), plan);
            for t in &p.tracks {
                let cc: Vec<i16> = t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(11)).map(|c| c.value).collect();
                assert!(cc.windows(2).all(|w| (w[1] - w[0]).abs() <= 8), "{plan:?} {}", t.name);
            }
        }
    }

    /// Any arrangement and metre: the length exactly, and sound in every section.
    #[test]
    fn any_arrangement() {
        for (meter, bars) in [((4, 4), 9), ((3, 4), 24), ((6, 8), 17), ((5, 4), 33), ((4, 4), 3), ((15, 8), 20), ((7, 8), 40)] {
            let p = compose(&Recipe { style: Style::Sunreel, ..Recipe::random(7) }, 86.0, meter, bars);
            assert_eq!(p.bars(), bars.max(2));
            for (a, z) in p.block_ticks() {
                assert!(p.tracks.iter().any(|t| t.notes.iter().any(|n| n.start >= a && n.start < z)), "{meter:?} {bars}");
            }
        }
    }
}
