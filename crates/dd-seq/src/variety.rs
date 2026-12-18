//! A track's variety (D66): the third dial beside density and complexity. Those two
//! play more or fewer of the notes written (and add octaves, harmony, arpeggios around
//! them); variety changes the notes themselves, so a style is somewhere to start from
//! rather than a finished piece. At 0 the notes play as written; turned up, more and
//! more of them change, and in bigger ways:
//!
//! - **a line** (single notes): a note moved to its neighbour in the scale (off the
//!   beat) or a third away (on it; a bass line jumps the octave instead), a grace note
//!   before a note, a turn on a long note, a note on the beat anticipated by a quaver;
//!   a bar of a melody up or down the octave; and past halfway, a bar of it turned
//!   upside down (its intervals mirrored in the scale) or played backwards;
//! - **a chord**: voiced another way (its bass up the octave, or its top down), rolled
//!   like a strummed chord, a suspension (a middle note a step up, falling back halfway
//!   through), and past halfway, a held chord broken into a figure over its held bass
//!   (up, down, up and down, or low-high-middle-high), in quavers or, near the top,
//!   semiquavers;
//! - **a held note or chord** (two bars or more: a drone, a pad): cut into spans of
//!   two or four bars (one in a short one), the first as written, and in the others
//!   something blending in for a while. Under a drone: a soft layer (its fifth, the
//!   octave above or below, the ninth), or the drone itself moving for a span to a
//!   root a fourth or a third below (its old root still in the new one's chord) and
//!   back. In a held chord: a voice a step up for a span (a long suspension), a layer
//!   above its top, or past halfway the chord voiced another way. So a drone changes
//!   its shape slowly rather than holding one sound all the way;
//! - **drums**: a fill at the end of every fourth bar (snare into the toms, from the
//!   last beat, or the last two near the top) and a crash on the bar after it, a snare
//!   hit as a clap, a kick on a beat pulled a quaver early;
//! - sound effects are left as they are (their keys are different sounds).
//!
//! Everything stays in the piece's scale (`shape::scale_of`) and inside the time the
//! written notes take (a grace note or an anticipation just before them). Which notes
//! change, and how, is decided by a hash of where they are and the track's `variant`,
//! so editing one note doesn't change the others, the same settings always play the
//! same notes, and a new variant (New notes, a remix) varies them another way.

use dd_dsp::kit::drum;

use crate::project::{Note, Source};
use crate::shape::{Kind, TOGETHER, along, kind, scale, weight};

/// Whether a variety plays the notes as written.
pub fn is_none(v: &f32) -> bool {
    *v <= 1e-4
}

pub fn is_zero(v: &u32) -> bool {
    *v == 0
}

/// A hash of a place, a salt and the variant, in 0..1.
fn hash(a: u32, b: u32, salt: u32, variant: u32) -> f64 {
    let mut x = ((a as u64) << 32 | b as u64)
        ^ (salt as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (variant as u64).wrapping_mul(0xd6e8_feb8_6659_fd93).rotate_left(17);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^= x >> 33;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// The scale's pitch classes, lowest first.
fn classes(sc: &[bool; 12]) -> Vec<u8> {
    (0..12u8).filter(|&c| sc[c as usize]).collect()
}

/// A key's place in the scale counted from the bottom (a key outside the scale counts as
/// the scale note below it).
fn degree(key: u8, cls: &[u8]) -> i32 {
    let n = cls.len().max(1) as i32;
    let below = cls.iter().filter(|&&c| c <= key % 12).count() as i32;
    (key / 12) as i32 * n + below - 1
}

fn from_degree(d: i32, cls: &[u8]) -> Option<u8> {
    let n = cls.len() as i32;
    if n == 0 {
        return None;
    }
    let k = d.div_euclid(n) * 12 + cls[d.rem_euclid(n) as usize] as i32;
    (0..=127).contains(&k).then_some(k as u8)
}

/// The notes as varied: each with the written note it is, unchanged (by index), or none
/// for a note varied or added. In time order, never two on one key at once.
pub fn vary(
    notes: &[Note],
    source: &Source,
    variety: f32,
    variant: u32,
    bar: u32,
    beat: u32,
    sc: &[bool; 12],
) -> Vec<(Note, Option<usize>)> {
    let mut out: Vec<(Note, Option<usize>)> = notes.iter().copied().enumerate().map(|(i, n)| (n, Some(i))).collect();
    let v = variety.clamp(0.0, 1.0) as f64;
    if is_none(&variety) || notes.is_empty() {
        return out;
    }
    let (bar, beat) = (bar.max(1), beat.max(1));
    match kind(source) {
        Kind::Effects => return out,
        Kind::Drums => out = drums(notes, v, variant, bar, beat),
        Kind::Pitched => out = pitched(notes, v, variant, bar, beat, sc),
    }
    out.retain(|(n, _)| n.len > 0);
    // (where two land on one key at once, the written one stays)
    out.sort_by_key(|(n, o)| (n.start, n.key, o.is_none()));
    out.dedup_by_key(|(n, _)| (n.start, n.key));
    out
}

fn pitched(notes: &[Note], v: f64, variant: u32, bar: u32, beat: u32, sc: &[bool; 12]) -> Vec<(Note, Option<usize>)> {
    let h = |a: u32, b: u32, salt: u32| hash(a, b, salt, variant);
    let cls = classes(sc);
    let (s16, q8) = ((beat / 4).max(1), (beat / 2).max(1));
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by_key(|&i| (notes[i].start, notes[i].key));
    let mut chords: Vec<Vec<usize>> = Vec::new();
    for &i in &order {
        match chords.last_mut() {
            Some(c) if notes[i].start - notes[c[0]].start <= TOGETHER => c.push(i),
            _ => chords.push(vec![i]),
        }
    }
    let singles: Vec<usize> = chords.iter().filter(|c| c.len() == 1).map(|c| c[0]).collect();
    let mut keys: Vec<u8> = singles.iter().map(|&i| notes[i].key).collect();
    keys.sort_unstable();
    let middle = keys.get(keys.len() / 2).copied().unwrap_or(60);
    let (melodic, bass) = (middle >= 57, middle < 48);
    let mut out: Vec<(Note, Option<usize>)> = Vec::new();
    // what's been varied already (a written note is varied once)
    let mut done = vec![false; notes.len()];

    // ------------------------------------------------ a bar of a line at a time
    let reshape = ((v - 0.55) / 0.45).clamp(0.0, 1.0) * 0.6;
    let mut k = 0;
    while k < singles.len() {
        let b = notes[singles[k]].start / bar;
        let mut z = k;
        while z < singles.len() && notes[singles[z]].start / bar == b {
            z += 1;
        }
        let here = &singles[k..z];
        k = z;
        if here.len() < 3 || bass {
            continue;
        }
        let new_keys: Option<Vec<u8>> = if h(b, 0, 1) < reshape {
            if h(b, 1, 2) < 0.5 {
                // upside down: each interval from the bar's first note mirrored in the scale
                let d0 = degree(notes[here[0]].key, &cls);
                here.iter().map(|&i| from_degree(2 * d0 - degree(notes[i].key, &cls), &cls)).collect()
            } else {
                // backwards: the bar's pitches in the other order, to its rhythm
                Some(here.iter().rev().map(|&i| notes[i].key).collect())
            }
        } else if melodic && h(b, 2, 3) < 0.3 * v {
            // the bar up or down the octave (toward the middle)
            let shift: i32 = if middle < 72 { 12 } else { -12 };
            here.iter().map(|&i| u8::try_from(notes[i].key as i32 + shift).ok().filter(|k| (36..=100).contains(k))).collect()
        } else {
            None
        };
        // (a mirrored bar far out of the line's range isn't used)
        let Some(new_keys) = new_keys.filter(|ks| ks.iter().all(|&k| (k as i32 - middle as i32).abs() <= 19)) else { continue };
        for (&i, &key) in here.iter().zip(&new_keys) {
            done[i] = true;
            out.push((Note { key, ..notes[i] }, (key == notes[i].key).then_some(i)));
        }
    }

    // ------------------------------------------------ note by note, chord by chord
    for (ci, ch) in chords.iter().enumerate() {
        if ch.iter().all(|&i| notes[i].len >= 2 * bar && !done[i]) {
            held(notes, ch, v, variant, bar, sc, &mut out);
            continue;
        }
        if ch.len() == 1 {
            let i = ch[0];
            if done[i] {
                continue;
            }
            let n = notes[i];
            let strong = weight(n.start, bar, beat) >= 3.0;
            let up = h(n.start, n.key as u32, 10) < 0.5;
            let prev_end = ci.checked_sub(1).map_or(0, |p| chords[p].iter().map(|&j| notes[j].end()).max().unwrap_or(0));
            let prev_start = ci.checked_sub(1).map_or(0, |p| notes[chords[p][0]].start);
            if h(n.start, n.key as u32, 11) < 0.4 * v {
                // another note: a step off the beat, a third (a bass, the octave) on it
                let key = if bass {
                    if strong {
                        u8::try_from(n.key as i32 + if n.key < 40 { 12 } else { -12 }).ok()
                    } else {
                        along(n.key, if up { 1 } else { -1 }, sc)
                    }
                } else {
                    along(n.key, if strong { 2 } else { 1 } * if up { 1 } else { -1 }, sc)
                };
                if let Some(key) = key {
                    out.push((Note { key, ..n }, None));
                    continue;
                }
            }
            if n.len >= 2 * beat
                && h(n.start, n.key as u32, 12) < 0.35 * v
                && let Some(upper) = along(n.key, 1, sc)
            {
                // a turn: the note, the one above, the note held
                out.push((Note { len: s16, ..n }, None));
                out.push((Note { start: n.start + s16, len: s16, key: upper, vel: scale(n.vel, 0.8) }, None));
                out.push((Note { start: n.start + 2 * s16, len: n.len - 2 * s16, ..n }, None));
                continue;
            }
            if strong && n.start >= q8 && prev_end + q8 <= n.start && h(n.start, n.key as u32, 13) < 0.25 * v {
                // anticipated: a quaver early, held as long
                out.push((Note { start: n.start - q8, len: n.len + q8, ..n }, None));
                continue;
            }
            out.push((n, Some(i)));
            let g = (beat / 8).max(1);
            if !bass
                && n.len >= q8
                && n.start >= g
                && prev_start + g < n.start
                && h(n.start, n.key as u32, 14) < 0.45 * v
                && let Some(key) = along(n.key, if up { 1 } else { -1 }, sc)
            {
                // a grace note just before it, from a step away
                out.push((Note { start: n.start - g, len: g, key, vel: scale(n.vel, 0.55) }, None));
            }
            continue;
        }
        // a chord
        let mut by_pitch: Vec<usize> = ch.clone();
        by_pitch.sort_by_key(|&i| notes[i].key);
        let (lo, hi) = (by_pitch[0], by_pitch[by_pitch.len() - 1]);
        let start = notes[lo].start;
        let len = ch.iter().map(|&i| notes[i].len).min().unwrap_or(0);
        let salt = notes[lo].key as u32;
        let figure = ((v - 0.45) / 0.55).clamp(0.0, 1.0) * 0.5;
        if len >= 2 * beat && by_pitch.len() >= 3 && h(start, salt, 20) < figure {
            // broken into a figure over its held bass
            out.push((notes[lo], Some(lo)));
            let upper: Vec<Note> = by_pitch[1..].iter().map(|&i| notes[i]).collect();
            let step = if v > 0.8 && h(start, salt, 21) < 0.5 { s16 } else { q8 };
            let m = upper.len();
            let pattern = (h(start, salt, 22) * 4.0) as usize;
            let mut t = start;
            let mut j = 0usize;
            while t + step / 2 < start + len {
                let idx = match pattern {
                    0 => j % m,
                    1 => m - 1 - j % m,
                    2 => {
                        let cyc = (2 * m).saturating_sub(2).max(1);
                        let x = j % cyc;
                        if x < m { x } else { cyc - x }
                    }
                    _ => [0, m - 1, m / 2, m - 1][j % 4],
                };
                let u = upper[idx.min(m - 1)];
                out.push((
                    Note { start: t, len: step.min(start + len - t), key: u.key, vel: scale(u.vel, if j == 0 { 0.9 } else { 0.75 }) },
                    None,
                ));
                t += step;
                j += 1;
            }
            continue;
        }
        let pick = h(start, salt, 23);
        if pick < 0.45 * v {
            // voiced another way: the bass up the octave, or the top down
            let raise = h(start, salt, 24) < 0.5;
            let (moved, key) = if raise { (lo, notes[lo].key as i32 + 12) } else { (hi, notes[hi].key as i32 - 12) };
            if (28..=108).contains(&key) && !ch.iter().any(|&i| notes[i].key as i32 == key) {
                for &i in ch {
                    out.push(if i == moved { (Note { key: key as u8, ..notes[i] }, None) } else { (notes[i], Some(i)) });
                }
                continue;
            }
        } else if pick < 0.75 * v && by_pitch.len() >= 3 && len >= beat {
            // a suspension: a middle note a step up, falling back halfway through
            let mid = by_pitch[1];
            if let Some(sus) = along(notes[mid].key, 1, sc).filter(|k| !ch.iter().any(|&i| notes[i].key == *k)) {
                let half = notes[mid].len / 2;
                for &i in ch {
                    if i == mid {
                        out.push((Note { len: half, key: sus, ..notes[i] }, None));
                        out.push((Note { start: notes[i].start + half, len: notes[i].len - half, ..notes[i] }, None));
                    } else {
                        out.push((notes[i], Some(i)));
                    }
                }
                continue;
            }
        } else if pick < 1.05 * v && len >= beat {
            // rolled, from the bottom up
            let g = (beat / 16).max(1);
            for (r, &i) in by_pitch.iter().enumerate() {
                let d = r as u32 * g;
                let n = notes[i];
                out.push(if d == 0 { (n, Some(i)) } else { (Note { start: n.start + d, len: n.len.saturating_sub(d).max(1), ..n }, None) });
            }
            continue;
        }
        out.extend(ch.iter().map(|&i| (notes[i], Some(i))));
    }
    out
}

/// A held note or chord (a drone, a pad) varied span by span: see the module's notes.
fn held(notes: &[Note], ch: &[usize], v: f64, variant: u32, bar: u32, sc: &[bool; 12], out: &mut Vec<(Note, Option<usize>)>) {
    let h = |a: u32, b: u32, salt: u32| hash(a, b, salt, variant);
    let mut by_pitch: Vec<usize> = ch.to_vec();
    by_pitch.sort_by_key(|&i| notes[i].key);
    let (lo, hi) = (by_pitch[0], by_pitch[by_pitch.len() - 1]);
    let start = notes[lo].start;
    let len = ch.iter().map(|&i| notes[i].len).min().unwrap_or(0);
    let salt = notes[lo].key as u32;
    let span = if len < 4 * bar {
        bar
    } else if h(start, salt, 40) < 0.5 || len < 8 * bar {
        2 * bar
    } else {
        4 * bar
    };
    let spans = len.div_ceil(span) as usize;
    // each note's key span by span (the first as written), and the layers added
    let mut keys: Vec<Vec<u8>> = by_pitch.iter().map(|&i| vec![notes[i].key; spans]).collect();
    let mut layers: Vec<Note> = Vec::new();
    let single = by_pitch.len() == 1;
    #[allow(clippy::needless_range_loop)]
    for k in 1..spans {
        let at = start + k as u32 * span;
        let r = h(at, salt, 41);
        let pick = h(at, salt, 42);
        // a layer reaching over one span or two
        let reach = if h(at, salt, 43) < 0.5 { span } else { 2 * span };
        let layer_end = (at + reach).min(start + len);
        let mut layer = |key: Option<u8>, x: f64| {
            if let Some(key) = key.filter(|k| (24..=108).contains(k))
                && !by_pitch.iter().any(|&i| notes[i].key == key)
            {
                layers.push(Note { start: at, len: layer_end - at, key, vel: scale(notes[hi].vel, x) });
            }
        };
        if single {
            let key = notes[lo].key;
            if r < 0.55 * v {
                // a soft layer over the drone (or a sub octave under it)
                let to = match (pick * 5.0) as usize {
                    0 => along(key, 4, sc),
                    1 => key.checked_add(12),
                    2 => key.checked_sub(12),
                    3 => along(key, 8, sc),
                    _ => along(key, 4, sc).and_then(|k| k.checked_add(12)),
                };
                layer(to, 0.6);
            } else if v > 0.3 && r < 0.55 * v + (v - 0.3) * 0.6 {
                // the drone moves for a span: a fourth or a third below, its old root
                // still in the new one's chord
                if let Some(to) = along(key, if pick < 0.6 { -3 } else { -2 }, sc).filter(|k| *k >= 24) {
                    keys[0][k] = to;
                }
            }
        } else if r < 0.45 * v {
            // a voice a step up for the span, falling back after: a long suspension
            let voice = if by_pitch.len() >= 3 { 1 + (pick * (by_pitch.len() - 2) as f64) as usize } else { by_pitch.len() - 1 };
            let key = notes[by_pitch[voice]].key;
            if let Some(up) = along(key, 1, sc).filter(|u| !by_pitch.iter().any(|&i| notes[i].key == *u)) {
                keys[voice][k] = up;
            }
        } else if r < 0.8 * v {
            // a layer above the top: the octave, or the scale's third above it
            let top = notes[hi].key;
            layer(if pick < 0.5 { top.checked_add(12) } else { along(top, 2, sc) }, 0.55);
        } else if v > 0.5 && r < 0.8 * v + (v - 0.5) * 0.4 {
            // voiced another way for the span: its bass up the octave
            let up = notes[lo].key as i32 + 12;
            if up <= 108 && !by_pitch.iter().any(|&i| notes[i].key as i32 == up) {
                keys[0][k] = up as u8;
            }
        }
    }
    // each note as runs of one key: as written where nothing changed
    for (j, &i) in by_pitch.iter().enumerate() {
        let n = notes[i];
        if keys[j].iter().all(|&k| k == n.key) {
            out.push((n, Some(i)));
            continue;
        }
        let mut k = 0;
        while k < spans {
            let key = keys[j][k];
            let mut z = k + 1;
            while z < spans && keys[j][z] == key {
                z += 1;
            }
            let a = n.start + k as u32 * span;
            let b = if z == spans { n.end() } else { n.start + z as u32 * span };
            if b > a {
                out.push((Note { start: a, len: b - a, key, ..n }, None));
            }
            k = z;
        }
    }
    out.extend(layers.into_iter().map(|l| (l, None)));
}

fn drums(notes: &[Note], v: f64, variant: u32, bar: u32, beat: u32) -> Vec<(Note, Option<usize>)> {
    let h = |a: u32, b: u32, salt: u32| hash(a, b, salt, variant);
    let s16 = (beat / 4).max(1);
    let q8 = (beat / 2).max(1);
    let kick = |k: u8| matches!(k, drum::KICK | drum::HEARTBEAT | drum::DEEP_KICK);
    let last = notes.iter().map(|n| n.start).max().unwrap_or(0);
    // the fills: the end of every fourth bar, where the kit is playing
    let mut fills: Vec<(u32, u32)> = Vec::new();
    for b in (3..=last / bar).step_by(4) {
        if h(b, 0, 30) >= 0.7 * v {
            continue;
        }
        let long = v > 0.7 && h(b, 1, 31) < 0.5;
        let fill = (if long { 2 * beat } else { beat }).min(bar / 2).max(s16);
        let (a, z) = ((b + 1) * bar - fill, (b + 1) * bar);
        if notes.iter().any(|n| n.start >= a && n.start < z) {
            fills.push((a, z));
        }
    }
    let in_fill = |t: u32| fills.iter().any(|&(a, z)| t >= a && t < z);
    let mut out: Vec<(Note, Option<usize>)> = Vec::new();
    for (i, &n) in notes.iter().enumerate() {
        // (a fill keeps its kicks; the rest of what's there gives way to it)
        if in_fill(n.start) && !kick(n.key) {
            continue;
        }
        let w = weight(n.start, bar, beat);
        if n.key == drum::SNARE && h(n.start, n.key as u32, 32) < 0.2 * v {
            out.push((Note { key: drum::CLAP, ..n }, None));
        } else if kick(n.key)
            && w == 3.0
            && n.start >= q8
            && !notes.iter().any(|m| m.start == n.start - q8)
            && h(n.start, n.key as u32, 33) < 0.25 * v
        {
            out.push((Note { start: n.start - q8, ..n }, None));
        } else {
            out.push((n, Some(i)));
        }
    }
    let vel = notes.iter().map(|n| n.vel).max().unwrap_or(100);
    for &(a, z) in &fills {
        let hits = ((z - a) / s16).max(1);
        const ROLL: [u8; 8] =
            [drum::SNARE, drum::SNARE, drum::TOM_HIGH, drum::TOM_HIGH, drum::TOM_MID, drum::TOM_MID, drum::TOM_LOW, drum::TOM_LOW];
        for j in 0..hits {
            let key = ROLL[(j * 8 / hits) as usize];
            let x = 0.55 + 0.4 * j as f64 / hits as f64;
            out.push((Note { start: a + j * s16, len: s16, key, vel: scale(vel, x) }, None));
        }
        // and a crash where the next bar comes in
        if notes.iter().any(|n| n.start >= z) {
            out.push((Note { start: z, len: beat, key: drum::CRASH, vel: scale(vel, 0.9) }, None));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_dsp::sampler::KitKind;

    const C_MAJOR: [bool; 12] = [true, false, true, false, true, true, false, true, false, true, false, true];

    fn synth() -> Source {
        Source::Synth(dd_dsp::patch::by_name("Neon Brass"))
    }

    fn n(start: u32, len: u32, key: u8) -> Note {
        Note { start, len, key, vel: 90 }
    }

    fn changed(out: &[(Note, Option<usize>)]) -> usize {
        out.iter().filter(|(_, o)| o.is_none()).count()
    }

    #[test]
    fn degrees_round_trip() {
        let cls = classes(&C_MAJOR);
        for key in 0..=127u8 {
            if C_MAJOR[(key % 12) as usize] {
                assert_eq!(from_degree(degree(key, &cls), &cls), Some(key), "{key}");
            }
        }
        assert_eq!(degree(62, &cls) - degree(60, &cls), 1);
        assert_eq!(degree(72, &cls) - degree(60, &cls), 7);
    }

    /// At 0 every note as written; up, more and more changed, all in the scale and in
    /// the written notes' time (a grace or an anticipation just before).
    #[test]
    fn more_variety_changes_more() {
        let tune: Vec<Note> = (0..64).map(|i| n(i * 480, 440, [72, 67, 76, 72, 79, 74, 71, 69][i as usize % 8])).collect();
        let none = vary(&tune, &synth(), 0.0, 1, 3840, 960, &C_MAJOR);
        assert_eq!(changed(&none), 0);
        assert_eq!(none.len(), tune.len());
        let mut last = 0;
        for v in [0.2, 0.5, 1.0] {
            let out = vary(&tune, &synth(), v, 1, 3840, 960, &C_MAJOR);
            let c = changed(&out);
            assert!(c > last, "{v}: {c} after {last}");
            last = c;
            assert!(out.iter().all(|(n, _)| C_MAJOR[(n.key % 12) as usize]));
            assert!(out.iter().all(|(n, _)| n.end() <= 64 * 480 && n.len > 0));
        }
        assert!(last > tune.len() / 3, "{last}");
    }

    /// Another variant varies other notes.
    #[test]
    fn variants_differ() {
        let tune: Vec<Note> = (0..64).map(|i| n(i * 480, 440, [72, 67, 76, 72, 79, 74, 71, 69][i as usize % 8])).collect();
        let a = vary(&tune, &synth(), 0.6, 1, 3840, 960, &C_MAJOR);
        let b = vary(&tune, &synth(), 0.6, 2, 3840, 960, &C_MAJOR);
        assert_ne!(a, b);
        assert_eq!(a, vary(&tune, &synth(), 0.6, 1, 3840, 960, &C_MAJOR));
    }

    /// Held chords are voiced, rolled, suspended, and near the top broken into figures.
    #[test]
    fn chords_vary() {
        let chords: Vec<Note> =
            (0..32).flat_map(|i| [n(i * 3840, 3840, 48), n(i * 3840, 3840, 55), n(i * 3840, 3840, 64), n(i * 3840, 3840, 67)]).collect();
        let out = vary(&chords, &synth(), 1.0, 3, 3840, 960, &C_MAJOR);
        let starts: std::collections::BTreeSet<u32> = out.iter().map(|(n, _)| n.start).collect();
        assert!(starts.iter().any(|s| s % 480 == 0 && s % 3840 != 0), "figures in quavers");
        assert!(out.iter().any(|(n, _)| n.key == 60), "the bass up the octave");
        assert!(out.iter().any(|(n, _)| n.start % 3840 == 60), "rolled");
        assert!(out.iter().all(|(n, _)| C_MAJOR[(n.key % 12) as usize]));
    }

    /// A held drone changes its shape span by span: layers blend in over it, and further
    /// up it moves to another root for a while; the first span as written, everything in
    /// the scale and inside the drone's time. A held chord's voices move too.
    #[test]
    fn drones_change_shape() {
        let drone = vec![n(0, 32 * 3840, 41)];
        let none = vary(&drone, &synth(), 0.0, 1, 3840, 960, &C_MAJOR);
        assert_eq!(changed(&none), 0);
        let (mut layers, mut moves) = (0, 0);
        for variant in 0..12 {
            let out = vary(&drone, &synth(), 0.9, variant, 3840, 960, &C_MAJOR);
            assert!(out.iter().all(|(n, _)| C_MAJOR[(n.key % 12) as usize] && n.end() <= 32 * 3840));
            // as written at first
            assert!(out.iter().any(|(n, _)| n.start == 0 && n.key == 41));
            assert!(!out.iter().any(|(n, _)| n.start == 0 && n.key != 41));
            layers += out.iter().filter(|(n, _)| n.start > 0 && n.key > 41).count();
            moves += out.iter().filter(|(n, _)| n.key == 36 || n.key == 38).count();
            // the drone sounds all the way
            for bar in 0..32 {
                let t = bar * 3840 + 100;
                assert!(out.iter().any(|(n, _)| n.start <= t && n.end() > t && n.key <= 41), "{variant}: bar {bar}");
            }
        }
        assert!(layers > 12 && moves > 4, "{layers} {moves}");
        let pad: Vec<Note> = [48, 55, 60, 64].iter().map(|&k| n(0, 16 * 3840, k)).collect();
        let out = vary(&pad, &synth(), 0.8, 2, 3840, 960, &C_MAJOR);
        assert!(changed(&out) > 0);
        // (no quaver figures in a held pad)
        assert!(out.iter().all(|(n, _)| n.start % 3840 == 0));
    }

    /// Drums get fills at the ends of phrases, and a crash after.
    #[test]
    fn drums_fill() {
        let kit: Vec<Note> = (0..16 * 8)
            .map(|i| {
                n(
                    i * 480,
                    100,
                    if i % 4 == 0 {
                        36
                    } else if i % 4 == 2 {
                        38
                    } else {
                        42
                    },
                )
            })
            .collect();
        let out = vary(&kit, &Source::Kit(KitKind::Drums), 1.0, 1, 3840, 960, &C_MAJOR);
        assert!(out.iter().any(|(n, _)| n.key == drum::TOM_LOW));
        assert!(out.iter().any(|(n, _)| n.key == drum::CRASH && n.start % (4 * 3840) == 0));
        let none = vary(&kit, &Source::Kit(KitKind::Drums), 0.0, 1, 3840, 960, &C_MAJOR);
        assert_eq!(changed(&none), 0);
    }

    /// Never two notes on one key at once.
    #[test]
    fn no_doubles() {
        let tune: Vec<Note> = (0..64).map(|i| n(i * 240, 220, [60, 62, 64, 65][i as usize % 4])).collect();
        for variant in 0..20 {
            let out = vary(&tune, &synth(), 1.0, variant, 3840, 960, &C_MAJOR);
            let mut seen = std::collections::BTreeSet::new();
            assert!(out.iter().all(|(n, _)| seen.insert((n.start, n.key))));
        }
    }
}
