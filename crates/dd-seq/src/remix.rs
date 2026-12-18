//! Remix (D67): the whole piece made into another one from where it is, by an amount
//! from a touch (0) to radical (1). The more, the more of it changes, and in bigger
//! ways:
//!
//! - every track's three dials turn toward somewhere new: variety by the amount,
//!   density and complexity by its square (a little of either is heard at once), and a
//!   track's variations may be another set (its `variant`): a touch nudges them, all the
//!   way sets them anywhere;
//! - from about a third, in a mashup, other styles lead some of the sections (the turns
//!   drawn again);
//! - from a little under half, breakdowns: in some sections a few tracks drop out (a
//!   bar's fade out and back in), always leaving most of them playing;
//! - from 60%, new notes: some tracks (more the further it goes, up to over half) are
//!   written again with a new seed, in the piece's key and sections.
//!
//! The drones are the style's ground: only their variety turns (D66: a drone changes its
//! shape slowly), and they never drop out or get new notes. The beds of ambience and the
//! sound effects are left as they are. The same piece, amount and seed always remix the same way.

use crate::compose::compose_plan;
use crate::project::{Project, level_at, set_level};
use crate::rng::Rng;
use crate::shape::{is_drone, is_ground};

/// What a remix changed, to say so.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remixed {
    /// Tracks whose dials turned.
    pub dials: usize,
    /// Sections led by another style now (a mashup's), as (section, style).
    pub leads: Vec<(String, String)>,
    /// Breakdowns: sections with tracks dropped out, and how many.
    pub breaks: Vec<(String, usize)>,
    /// Tracks written again.
    pub rewritten: Vec<String>,
}

impl Remixed {
    /// One line saying what changed.
    pub fn summary(&self) -> String {
        let mut said = vec![format!("dials turned on {} track{}", self.dials, if self.dials == 1 { "" } else { "s" })];
        if !self.leads.is_empty() {
            said.push(self.leads.iter().map(|(s, st)| format!("{st} leads {s}")).collect::<Vec<_>>().join(", "));
        }
        if !self.breaks.is_empty() {
            let n: Vec<String> = self.breaks.iter().map(|(s, _)| s.clone()).collect();
            said.push(format!("breakdowns in {}", n.join(", ")));
        }
        if !self.rewritten.is_empty() {
            said.push(format!("new notes for {}", self.rewritten.join(", ")));
        }
        said.join("; ")
    }
}

/// Remix the piece by `amount` (0..1) with `seed`.
pub fn remix(p: &mut Project, amount: f32, seed: u64) -> Remixed {
    let a = amount.clamp(0.0, 1.0) as f64;
    let mut out = Remixed::default();
    if a <= 0.0 {
        return out;
    }
    let mut rng = Rng::stream(seed, "remix");
    // ------------------------------------------------ the dials
    for t in p.tracks.iter_mut().filter(|t| (!is_ground(t) || is_drone(t)) && !t.notes.is_empty()) {
        let drone = is_drone(t);
        // (density and complexity by the square of the amount: near straight up a
        // little of either is already heard)
        let mut turn = |cur: f32, lo: f64, hi: f64, by: f64| {
            let to = rng.range_f(lo, hi);
            ((cur as f64 + (to - cur as f64) * by) * 100.0).round() as f32 / 100.0
        };
        // (a drone's only its variety: it stays the ground under the rest)
        if !drone {
            t.density = turn(t.density, 0.12, 0.9, a * a);
            t.complexity = turn(t.complexity, 0.12, 0.92, a * a);
        }
        let none = crate::variety::is_none(&t.variety);
        t.variety = turn(t.variety, 0.25, 1.0, a);
        if none || rng.chance(a) {
            t.variant = (rng.next_u64() % 1_000_000) as u32 + 1;
        }
        out.dials += 1;
    }
    let labels = p.section_labels();
    let n_sections = p.sections.len();
    // ------------------------------------------------ a mashup's turns
    let styles = p.recipe.map(|r| crate::mashup::styles(&r)).unwrap_or_default();
    if a >= 0.3 && styles.len() >= 2 && n_sections >= 3 {
        let parts: Vec<_> = p.sections.iter().map(|s| s.part.unwrap_or(crate::project::Part::Neon)).collect();
        let mut lead_of = crate::mashup::leaders(&parts, styles.len());
        for (k, lead) in lead_of.iter_mut().enumerate().take(n_sections - 1).skip(1) {
            if rng.chance(a) {
                let now = rng.range(0, styles.len() as i32 - 1) as usize;
                if now != *lead {
                    *lead = now;
                    out.leads.push((labels.get(k).cloned().unwrap_or_default(), styles[now].label().to_string()));
                }
            }
        }
        if !out.leads.is_empty() {
            let from = crate::mashup::sources(p);
            crate::mashup::draw_turns(p, &from, &lead_of);
        }
    }
    // ------------------------------------------------ breakdowns
    if a >= 0.45 && n_sections >= 3 {
        let chance = (a - 0.45) * 0.9;
        let music: Vec<usize> = (0..p.tracks.len()).filter(|&i| !is_ground(&p.tracks[i]) && !p.tracks[i].notes.is_empty()).collect();
        let bars = p.bars();
        for k in 1..n_sections - 1 {
            let from = p.sections[k].bar;
            let to = p.sections.get(k + 1).map_or(bars, |s| s.bar);
            if to < from + 3 || music.len() < 3 || !rng.chance(chance) {
                continue;
            }
            // a third of the tracks at most, never leaving fewer than two
            let most = (music.len() / 3).max(1).min(music.len() - 2);
            let n = rng.range(1, most as i32) as usize;
            let mut pool = music.clone();
            for _ in 0..n {
                let ti = pool.remove(rng.range(0, pool.len() as i32 - 1) as usize);
                let lv = &mut p.tracks[ti].levels;
                let (at_from, at_to) = (level_at(lv, from as f64).round() as u8, level_at(lv, to as f64).round() as u8);
                lv.retain(|l| l.bar < from || l.bar > to);
                set_level(lv, from, at_from);
                set_level(lv, from + 1, 0);
                set_level(lv, to - 1, 0);
                set_level(lv, to, at_to);
            }
            out.breaks.push((labels.get(k).cloned().unwrap_or_default(), n));
        }
    }
    // ------------------------------------------------ new notes
    if a >= 0.6
        && let (Some(r), Some(plan)) = (p.recipe, p.plan())
    {
        let chance = (a - 0.6) / 0.4 * 0.6;
        let fresh_seed = rng.next_u64() % 1_000_000;
        let mut fresh = None;
        for t in p.tracks.iter_mut().filter(|t| !is_ground(t) && !t.added && !t.notes.is_empty()) {
            if !rng.chance(chance) {
                continue;
            }
            let f = fresh.get_or_insert_with(|| compose_plan(&crate::compose::Recipe { seed: fresh_seed, ..r }, p.bpm, p.meter, &plan));
            if let Some(src) = f.tracks.iter().find(|f| f.name == t.name).filter(|f| !f.notes.is_empty()) {
                t.notes = src.notes.clone();
                t.ctrls = src.ctrls.clone();
                out.rewritten.push(t.name.clone());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compose::{Recipe, Style, compose};
    use crate::shape::played;

    fn piece(style: Style, with: [Option<Style>; 2]) -> Project {
        let mut r = Recipe { style, with, ..Recipe::random(4) };
        style.settle(&mut r);
        compose(&r, style.tempo(), style.meter().unwrap_or((4, 4)), 48)
    }

    /// How much of what the piece plays changed: the share of (track, time, key) played
    /// in one and not the other.
    fn difference(a: &Project, b: &Project) -> f64 {
        let notes = |p: &Project| -> std::collections::BTreeSet<(usize, u32, u8)> {
            p.tracks
                .iter()
                .enumerate()
                .flat_map(|(i, t)| played(p, t).iter().map(move |n| (i, n.start, n.key)).collect::<Vec<_>>())
                .collect()
        };
        let (x, y) = (notes(a), notes(b));
        x.symmetric_difference(&y).count() as f64 / (x.len() + y.len()).max(1) as f64
    }

    /// A touch changes a little, all the way a lot; nothing at 0; the same seed the
    /// same remix, another seed another.
    #[test]
    fn the_amount_is_the_degree() {
        let p = piece(Style::Nocturne, [None, None]);
        let mut zero = p.clone();
        remix(&mut zero, 0.0, 1);
        assert_eq!(zero, p);
        let mut last = 0.0;
        for amount in [0.1, 0.5, 1.0] {
            let mut q = p.clone();
            remix(&mut q, amount, 1);
            let d = difference(&p, &q);
            assert!(d > last, "{amount}: {d} after {last}");
            last = d;
        }
        assert!(last > 0.5, "{last}");
        let (mut a, mut b, mut c) = (p.clone(), p.clone(), p.clone());
        remix(&mut a, 0.7, 5);
        remix(&mut b, 0.7, 5);
        remix(&mut c, 0.7, 6);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    /// A slight remix keeps the notes as written and most of what's heard.
    #[test]
    fn slight_is_slight() {
        let p = piece(Style::Canopy, [None, None]);
        let mut q = p.clone();
        let out = remix(&mut q, 0.1, 3);
        assert!(out.rewritten.is_empty() && out.breaks.is_empty() && out.leads.is_empty());
        assert!(q.untouched());
        assert!(difference(&p, &q) < 0.35, "{}", difference(&p, &q));
    }

    /// A radical remix of a mashup hands sections to other styles, breaks down and
    /// writes new notes (over a few seeds); the ground stays as it was.
    #[test]
    fn radical_remixes_a_mashup() {
        let p = piece(Style::Nocturne, [Some(Style::Tarn), Some(Style::Pursuit)]);
        let (mut leads, mut breaks, mut new) = (0, 0, 0);
        for seed in 0..6 {
            let mut q = p.clone();
            let out = remix(&mut q, 1.0, seed);
            leads += out.leads.len();
            breaks += out.breaks.len();
            new += out.rewritten.len();
            // (a mashup's drones take their turns like the rest: their levels may change)
            for (t, o) in q.tracks.iter().zip(&p.tracks).filter(|(t, _)| is_ground(t)) {
                assert_eq!((&t.notes, t.density, t.complexity), (&o.notes, o.density, o.complexity), "{}", t.name);
                if !is_drone(t) {
                    assert_eq!(t.variety, o.variety, "{}", t.name);
                }
            }
            // never everything dropped out at once
            for s in &q.sections {
                let heard = q.tracks.iter().filter(|t| !is_ground(t) && level_at(&t.levels, s.bar as f64 + 1.5) > 0.0).count();
                assert!(heard >= 2, "{seed}: {heard} at {}", s.bar);
            }
            assert!(!out.summary().is_empty());
        }
        assert!(leads > 0 && breaks > 0 && new > 0, "{leads} {breaks} {new}");
    }
}
