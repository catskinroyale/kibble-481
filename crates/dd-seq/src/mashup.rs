//! Mashups (D47): two or three styles written over one arrangement and played as one
//! piece. The first is the lead: its tempo, metre, sections, key, title, hall and mix.
//! Each of the others writes its own parts to the same sections, in the key closest to
//! the lead's that shares its notes (the same tonic where the modes nearly agree, else
//! the mode's own tonic on the lead's notes), so nothing clashes. Then the sections take
//! turns: each is led by one style (the lead opens and closes the piece), the others
//! play under it, and the hand-over is a two-bar crossfade drawn as the tracks' bar
//! levels, so it can be changed by hand like any other.

use crate::compose::{Mode, Recipe, Style, compose_plan, fingerprint};
use crate::project::{LEVEL_UNITY, Part, Project, set_level};

/// The level a style plays at under the one leading a section: the lead a little under,
/// the others further.
const UNDER_LEAD: u8 = 72;
const UNDER: u8 = 56;

/// Bars each crossfade takes.
const FADE_BARS: u32 = 2;

/// The styles of a recipe, the lead first.
pub fn styles(r: &Recipe) -> Vec<Style> {
    std::iter::once(r.style).chain(r.with.iter().flatten().copied()).collect()
}

/// Two or three different styles of those offered, chosen at random from `entropy`,
/// the lead first: two more often than three (three is a lot at once).
pub fn random_styles(entropy: u64) -> Vec<Style> {
    let mut rng = crate::rng::Rng::new(entropy);
    let mut pool: Vec<Style> = Style::ALL.into_iter().filter(|s| s.offered()).collect();
    let n = if rng.chance(0.65) { 2 } else { 3 };
    (0..n)
        .map(|_| {
            let i = rng.range(0, pool.len() as i32 - 1) as usize;
            pool.remove(i)
        })
        .collect()
}

/// Whether a recipe is a mashup.
pub fn is_mashup(r: &Recipe) -> bool {
    r.with.iter().any(Option::is_some)
}

/// The scale's pitch classes on a tonic.
fn scale(root: u8, mode: Mode) -> [u8; 7] {
    mode.steps().map(|s| (root + s) % 12)
}

/// The tonic for a style in `mode` beside a lead on `root` in `lead`: the lead's own
/// tonic when the two scales differ by a note at most, otherwise the tonic whose scale
/// shares the most notes with the lead's (nearest the lead's tonic on a tie).
pub(crate) fn align(root: u8, lead: Mode, mode: Mode) -> u8 {
    let ours = scale(root, lead);
    let shared = |r: u8| scale(r, mode).iter().filter(|p| ours.contains(p)).count();
    if shared(root) >= 6 {
        return root;
    }
    let dist = |r: u8| {
        let d = (r as i32 - root as i32).rem_euclid(12);
        d.min(12 - d)
    };
    (0..12u8).max_by_key(|&r| (shared(r), -dist(r))).unwrap_or(root)
}

/// The seed a style after the lead writes with: its own, from the piece's.
fn seed_for(seed: u64, i: usize) -> u64 {
    (seed ^ (0x9e37_79b9_7f4a_7c15u64.wrapping_mul(i as u64 + 1))) % 1_000_000
}

/// Which style leads each section: the lead the first and last, the others in turn
/// between.
pub(crate) fn leaders(parts: &[Part], n: usize) -> Vec<usize> {
    let last = parts.len().saturating_sub(1);
    (0..parts.len()).map(|k| if k == 0 || k == last || n < 2 { 0 } else { k % n }).collect()
}

/// Write a mashup to an arrangement of sections.
pub(crate) fn compose(r: &Recipe, bpm: f64, meter: (u32, u32), plan: &[(Part, u32)]) -> Project {
    let styles = styles(r);
    let solo = Recipe { with: [None; 2], ..*r };
    let lead_mode = r.style.mode().unwrap_or(r.mode);
    let mut p = compose_plan(&solo, bpm, meter, plan);
    let n_lead = p.tracks.len();
    let mut from: Vec<usize> = vec![0; n_lead];
    for (i, &s) in styles.iter().enumerate().skip(1) {
        let mode = s.mode().unwrap_or(lead_mode);
        let ri = Recipe { style: s, mode, root: align(r.root, lead_mode, mode), seed: seed_for(r.seed, i), with: [None; 2], ..*r };
        let q = compose_plan(&ri, bpm, meter, plan);
        // (each style's tracks are mixed for its own master level: kept at that level
        // under the lead's)
        let trim = q.master_db - p.master_db;
        for mut t in q.tracks {
            t.strip.gain_db += trim;
            // (a bed the lead already has isn't laid twice)
            if t.ambience && p.tracks.iter().any(|o| o.ambience && o.name == t.name) {
                continue;
            }
            if !t.ambience {
                t.name = format!("{} · {}", t.name, s.label());
            }
            p.tracks.push(t);
            from.push(i);
        }
    }
    let parts: Vec<Part> = p.sections.iter().map(|s| s.part.unwrap_or(Part::Neon)).collect();
    let lead_of = leaders(&parts, styles.len());
    draw_turns(&mut p, &from, &lead_of);
    // (two or three styles together: the whole a little down)
    p.master_db -= 1.5 * (styles.len() - 1) as f32;
    p.recipe = Some(*r);
    p.composed = fingerprint(&p);
    p
}

/// Which of a mashup's styles each track is (by index in [`styles`]): the lead's, unless
/// its name ends with another's.
pub(crate) fn sources(p: &Project) -> Vec<usize> {
    let styles = p.recipe.map(|r| styles(&r)).unwrap_or_default();
    p.tracks
        .iter()
        .map(|t| styles.iter().skip(1).position(|s| t.name.ends_with(&format!(" · {}", s.label()))).map_or(0, |i| i + 1))
        .collect()
}

/// Draw the turns as the tracks' bar levels: in each section the style `lead_of` names
/// full, the others under it, a two-bar crossfade where it changes (track `ti` is style
/// `from[ti]`'s; the beds of ambience are left as they are).
pub(crate) fn draw_turns(p: &mut Project, from: &[usize], lead_of: &[usize]) {
    let starts: Vec<u32> = p.sections.iter().map(|s| s.bar).collect();
    let level = |src: usize, k: usize| {
        if lead_of.get(k).copied().unwrap_or(0) == src {
            LEVEL_UNITY
        } else if src == 0 {
            UNDER_LEAD
        } else {
            UNDER
        }
    };
    let length = p.length_bars;
    for (ti, t) in p.tracks.iter_mut().enumerate() {
        if t.ambience {
            continue;
        }
        let src = from.get(ti).copied().unwrap_or(0);
        t.levels.clear();
        set_level(&mut t.levels, 0, level(src, 0));
        for k in 1..starts.len() {
            let (before, now) = (level(src, k - 1), level(src, k));
            if before != now {
                let next = starts.get(k + 1).copied().unwrap_or(length);
                set_level(&mut t.levels, starts[k], before);
                set_level(&mut t.levels, (starts[k] + FADE_BARS).min(next.saturating_sub(1)).max(starts[k] + 1), now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compose::compose;
    use crate::palette::Role;
    use crate::project::level_at;

    fn mash(seed: u64, lead: Style, with: [Option<Style>; 2], bars: u32) -> Project {
        let mut r = Recipe { style: lead, with, ..Recipe::random(seed) };
        lead.settle(&mut r);
        compose(&r, lead.tempo(), lead.meter().unwrap_or((4, 4)), bars)
    }

    /// The scales line up: the same tonic where they nearly agree, else the lead's notes.
    #[test]
    fn keys_share_notes() {
        // D minor and D Dorian differ by a note: the same tonic
        assert_eq!(align(2, Mode::Aeolian, Mode::Dorian), 2);
        // D minor and Lydian: B♭ Lydian has D minor's notes
        assert_eq!(align(2, Mode::Aeolian, Mode::Lydian), 10);
        // F Lydian (C major's notes) and minor: A minor
        assert_eq!(align(5, Mode::Lydian, Mode::Aeolian), 9);
        for lead in Mode::ALL.into_iter().chain([Mode::Lydian, Mode::Major]) {
            for mode in Mode::ALL.into_iter().chain([Mode::Lydian, Mode::Major]) {
                for root in 0..12 {
                    let r = align(root, lead, mode);
                    let shared = scale(r, mode).iter().filter(|p| scale(root, lead).contains(p)).count();
                    assert!(shared >= 6, "{lead:?} on {root} with {mode:?}: {r} shares {shared}");
                }
            }
        }
    }

    /// Every style's tracks are there, the others named for their style; one tempo, the
    /// lead's sections; the length exactly.
    #[test]
    fn all_styles_one_piece() {
        for (lead, with) in [
            (Style::Tarn, [Some(Style::DeepField), None]),
            (Style::Nocturne, [Some(Style::Canopy), Some(Style::Pursuit)]),
            (Style::Glassmere, [Some(Style::QuietHours), None]),
            (Style::Orbit, [Some(Style::Strata), None]),
        ] {
            let p = mash(3, lead, with, 40);
            let alone = mash(3, lead, [None, None], 40);
            assert_eq!(p.bars(), alone.bars(), "{lead:?}");
            assert_eq!(p.sections, alone.sections, "{lead:?}");
            assert_eq!((p.bpm, p.meter), (alone.bpm, alone.meter));
            for s in with.iter().flatten() {
                assert!(p.tracks.iter().any(|t| t.name.ends_with(&format!(" · {}", s.label()))), "{lead:?} {s:?}");
            }
            assert!(p.tracks.len() > alone.tracks.len());
            assert_eq!(p.recipe.map(|r| r.with), Some(with));
            assert!(p.untouched(), "{lead:?}");
        }
    }

    /// The lead's own tracks are the lead alone, note for note: a mashup adds to it.
    #[test]
    fn the_lead_is_itself() {
        let p = mash(8, Style::Canopy, [Some(Style::Noir), None], 32);
        let alone = mash(8, Style::Canopy, [None, None], 32);
        for t in alone.tracks.iter().filter(|t| !t.ambience) {
            let m = p.tracks.iter().find(|o| o.name == t.name).expect(&t.name);
            assert_eq!(m.notes, t.notes, "{}", t.name);
        }
    }

    /// The sections take turns, crossfading: the lead full at the start and the end, and
    /// in a section another leads, its tracks full and the lead's under.
    #[test]
    fn sections_take_turns() {
        let p = mash(5, Style::Tarn, [Some(Style::Strata), None], 44);
        let lead = p.tracks.iter().find(|t| t.role == Some(Role::Keys) && !t.name.contains(" · ")).unwrap();
        let other = p.tracks.iter().find(|t| t.name.ends_with(" · Strata")).unwrap();
        let mid = |k: usize| {
            let a = p.sections[k].bar as f64;
            let z = p.sections.get(k + 1).map_or(p.length_bars, |s| s.bar) as f64;
            (a + z) / 2.0 + 1.0
        };
        assert_eq!(level_at(&lead.levels, 0.5), 100.0);
        assert_eq!(level_at(&other.levels, 0.5), UNDER as f32);
        assert_eq!(level_at(&other.levels, mid(1)), 100.0);
        assert_eq!(level_at(&lead.levels, mid(1)), UNDER_LEAD as f32);
        let last = p.sections.len() - 1;
        assert_eq!(level_at(&lead.levels, mid(last)), 100.0);
        // the crossfade is gradual: halfway through it, between the two
        let b = p.sections[1].bar as f64 + 1.0;
        let v = level_at(&other.levels, b);
        assert!(v > UNDER as f32 && v < 100.0, "{v}");
    }

    /// New notes give every style new notes: the others' seeds follow the piece's.
    #[test]
    fn every_style_follows_the_seed() {
        let a = mash(1, Style::Nocturne, [Some(Style::Tarn), None], 32);
        let b = mash(2, Style::Nocturne, [Some(Style::Tarn), None], 32);
        let notes = |p: &Project| p.tracks.iter().filter(|t| t.name.ends_with(" · Tarn")).map(|t| t.notes.clone()).collect::<Vec<_>>();
        assert_ne!(notes(&a), notes(&b));
        assert_eq!(notes(&a), notes(&mash(1, Style::Nocturne, [Some(Style::Tarn), None], 32)));
    }

    /// A random mashup: two or three different styles, all offered, both sizes coming up.
    #[test]
    fn random_mashups_vary() {
        let mut sizes = [0; 4];
        let mut leads = std::collections::BTreeSet::new();
        for e in 0..200 {
            let s = random_styles(e);
            assert!((2..=3).contains(&s.len()), "{s:?}");
            assert!(s.iter().all(|x| x.offered()), "{s:?}");
            assert!(s.iter().enumerate().all(|(i, x)| !s[..i].contains(x)), "{s:?}");
            sizes[s.len()] += 1;
            leads.insert(format!("{:?}", s[0]));
        }
        assert!(sizes[2] > sizes[3] && sizes[3] > 20, "{sizes:?}");
        assert!(leads.len() >= 15, "{} leads", leads.len());
        assert_eq!(random_styles(7), random_styles(7));
    }

    /// The leaders: the lead first and last, the others in turn.
    #[test]
    fn leaders_turn() {
        let parts = [Part::Intro, Part::Neon, Part::Swell, Part::NightShift, Part::Fade];
        assert_eq!(leaders(&parts, 2), [0, 1, 0, 1, 0]);
        assert_eq!(leaders(&parts, 3), [0, 1, 2, 0, 0]);
        assert_eq!(leaders(&parts, 1), [0, 0, 0, 0, 0]);
    }
}
