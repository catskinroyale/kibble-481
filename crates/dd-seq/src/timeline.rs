//! A project flattened into time-ordered events for the engine.

use dd_dsp::kit::fx;
use dd_dsp::sampler::KitKind;

use crate::project::{CtrlKind, Project, Source, TAIL_SECS, level_at, level_gain};

/// One message to a track's instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    On(u8, u8),
    Off(u8),
    Cc(u8, u8),
    Bend(i16),
    Pressure(u8),
}

impl Msg {
    /// Order of messages at the same moment: a note ends before the next starts.
    fn rank(&self) -> u8 {
        match self {
            Msg::Off(_) => 0,
            Msg::Cc(..) | Msg::Bend(_) | Msg::Pressure(_) => 1,
            Msg::On(..) => 2,
        }
    }

    /// Whether two messages set the same controller.
    pub fn same_control(&self, o: &Msg) -> bool {
        match (self, o) {
            (Msg::Cc(a, _), Msg::Cc(b, _)) => a == b,
            (Msg::Bend(_), Msg::Bend(_)) | (Msg::Pressure(_), Msg::Pressure(_)) => true,
            _ => false,
        }
    }

    /// The same controller at rest, as before anything was written for it, for those that
    /// rest alike on every instrument (the wheel and volume don't: they stay put).
    pub fn at_rest(&self) -> Option<Msg> {
        match *self {
            Msg::Cc(11, _) => Some(Msg::Cc(11, 127)),
            Msg::Cc(c @ (10 | 74), _) => Some(Msg::Cc(c, 64)),
            Msg::Cc(64, _) => Some(Msg::Cc(64, 0)),
            Msg::Bend(_) => Some(Msg::Bend(0)),
            Msg::Pressure(_) => Some(Msg::Pressure(0)),
            _ => None,
        }
    }

    pub fn of_ctrl(kind: CtrlKind, value: i16) -> Msg {
        match kind {
            CtrlKind::Cc(n) => Msg::Cc(n, value.clamp(0, 127) as u8),
            CtrlKind::Bend => Msg::Bend(value.clamp(-8192, 8191)),
            CtrlKind::Pressure => Msg::Pressure(value.clamp(0, 127) as u8),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub t: f64,
    pub track: u16,
    pub msg: Msg,
}

/// A note, for restarting the notes that sound across a seek.
#[derive(Clone, Copy, Debug)]
struct Span {
    start: f64,
    end: f64,
    track: u16,
    key: u8,
    vel: u8,
    /// Whether it is worth restarting part way through (see `chases`).
    chase: bool,
}

/// A note held at some moment: its track, its key, and its strike as `chase` gives it, if
/// it is one to restart part way through.
pub type Held = (u16, u8, Option<(Msg, f64)>);

#[derive(Clone, Debug, Default)]
pub struct Timeline {
    pub events: Vec<Event>,
    spans: Vec<Span>,
    /// The music, in whole bars.
    pub music: f64,
    /// The music and its reverb tail.
    pub duration: f64,
    /// Each track's bar levels as (seconds, gain) points, ramping between them; empty
    /// for a track at the fader's level throughout.
    pub levels: Vec<Vec<(f64, f32)>>,
}

/// The controllers that glide from one written point to the next rather than jumping:
/// expression and brightness. (The composer's swells are a handful of points each; heard
/// as steps, the filter snaps open at the peak and the level jumps by several dB.)
const GLIDES: [u8; 2] = [11, 74];
/// The finest a glide is played in, in seconds.
const GLIDE_STEP: f64 = 0.02;

/// Whether a note is worth restarting part way through: sustained sounds are; hits,
/// thunder and risers would land at the wrong time, so they aren't.
fn chases(source: &Source, key: u8) -> bool {
    match source {
        Source::Kit(KitKind::Drums) => false,
        Source::Kit(KitKind::CityFx) => {
            matches!(
                key,
                fx::HUM | fx::NEON | fx::TAPE_HISS | fx::RADIO | fx::CRACKLE | fx::BIRDS | fx::PLAYGROUND | fx::CRICKETS | fx::BREEZE
            ) || dd_dsp::rain::RainKind::of_key(key).is_some()
                || (fx::DRONE..fx::DRONE + 12).contains(&key)
                || (fx::ANALOG_DRONE..fx::ANALOG_DRONE + 12).contains(&key)
        }
        Source::SoundFont { bank: 128, .. } => false,
        _ => true,
    }
}

/// How long a bed of ambience takes to fade out at the end of the music: two bars, but
/// at least 6 and at most 15 seconds, and never more than a quarter of the piece.
pub fn bed_fade_secs(p: &Project) -> f64 {
    (2.0 * p.bar_secs()).clamp(6.0, 15.0).min(p.music_secs() / 4.0)
}

impl Timeline {
    pub fn from_project(p: &Project) -> Timeline {
        let mut events = Vec::new();
        let mut spans = Vec::new();
        for (ti, t) in p.tracks.iter().enumerate() {
            let track = ti as u16;
            // as its density and complexity have it
            let mut notes = crate::shape::played(p, t).into_owned();
            notes.sort_by_key(|n| (n.key, n.start));
            // two copies of a key struck at once are one note, as long and loud as the
            // longer and louder (else the first, cut to nothing, ends the second with it)
            notes.dedup_by(|b, a| {
                let same = a.key == b.key && a.start == b.start;
                if same {
                    a.len = a.len.max(b.len);
                    a.vel = a.vel.max(b.vel);
                }
                same
            });
            // a key can't sound twice on one track: end each note before the next on its key
            for i in 0..notes.len() {
                if let Some(next) = notes.get(i + 1).copied()
                    && next.key == notes[i].key
                    && notes[i].end() > next.start
                {
                    notes[i].len = next.start.saturating_sub(notes[i].start).max(1);
                }
            }
            for n in &notes {
                let (a, b) = (p.tick_secs(n.start), p.tick_secs(n.end()));
                events.push(Event { t: a, track, msg: Msg::On(n.key, n.vel.max(1)) });
                events.push(Event { t: b, track, msg: Msg::Off(n.key) });
                spans.push(Span { start: a, end: b, track, key: n.key, vel: n.vel.max(1), chase: chases(&t.source, n.key) });
            }
            for c in &t.ctrls {
                events.push(Event { t: p.tick_secs(c.tick), track, msg: Msg::of_ctrl(c.kind, c.value) });
            }
            for cc in GLIDES {
                let mut points: Vec<(u32, i16)> =
                    t.ctrls.iter().filter(|c| c.kind == CtrlKind::Cc(cc)).map(|c| (c.tick, c.value.clamp(0, 127))).collect();
                points.sort_by_key(|c| c.0);
                for w in points.windows(2) {
                    let ((a, va), (b, vb)) = (w[0], w[1]);
                    let (ta, tb) = (p.tick_secs(a), p.tick_secs(b));
                    // a step at least a controller unit and GLIDE_STEP seconds apart
                    let steps = (vb - va).unsigned_abs().min(((tb - ta) / GLIDE_STEP) as u16);
                    for k in 1..steps {
                        let x = k as f64 / steps as f64;
                        let v = (va as f64 + (vb - va) as f64 * x).round() as u8;
                        events.push(Event { t: ta + (tb - ta) * x, track, msg: Msg::Cc(cc, v) });
                    }
                }
            }
        }
        events.sort_by(|a, b| a.t.total_cmp(&b.t).then(a.msg.rank().cmp(&b.msg.rank())).then(a.track.cmp(&b.track)));
        let music = p.music_secs();
        let bar_secs = p.bar_secs();
        let levels = p
            .tracks
            .iter()
            .map(|t| {
                let mut ls = t.levels.clone();
                ls.sort_by_key(|l| l.bar);
                ls.iter().map(|l| (l.bar as f64 * bar_secs, level_gain(level_at(&ls, l.bar as f64)))).collect()
            })
            .collect();
        let mut tl = Timeline { events, spans, music, duration: music + TAIL_SECS, levels };
        // a bed of ambience sinks away with the music rather than stopping on its last
        // beat: its level falls to nothing over the closing seconds, sends and all, so
        // what it left in the reverb rings out with the instruments' tails
        let fade = bed_fade_secs(p);
        for (ti, t) in p.tracks.iter().enumerate() {
            if t.ambience && fade > 0.0 {
                let from = music - fade;
                let at = tl.level(ti, from);
                let pts = &mut tl.levels[ti];
                pts.retain(|q| q.0 < from);
                pts.push((from, at));
                pts.push((music, 0.0));
            }
        }
        tl
    }

    /// A track's bar-level gain at `t` seconds (1 without any).
    pub fn level(&self, track: usize, t: f64) -> f32 {
        let Some(pts) = self.levels.get(track).filter(|p| !p.is_empty()) else { return 1.0 };
        let i = pts.partition_point(|p| p.0 <= t);
        if i == 0 {
            return pts[0].1;
        }
        let a = pts[i - 1];
        match pts.get(i) {
            // ramp in the level's own units, so a fade sounds even
            Some(b) => {
                let (va, vb) = (a.1.sqrt(), b.1.sqrt());
                let v = va + (vb - va) * ((t - a.0) / (b.0 - a.0).max(1e-9)) as f32;
                v * v
            }
            None => a.1,
        }
    }

    /// The index of the first event after `t`.
    pub fn index_after(&self, t: f64) -> usize {
        self.events.partition_point(|e| e.t <= t)
    }

    /// What to send to pick up the music at `t`: each track's controllers as they
    /// stand, then the sustained notes sounding across it; each with when it was sent
    /// (a note, when it began).
    pub fn chase(&self, t: f64) -> Vec<(u16, Msg, f64)> {
        let mut out = self.controls(t);
        for s in &self.spans {
            if s.chase && s.start < t && s.end - t > 0.15 {
                out.push((s.track, Msg::On(s.key, s.vel), s.start));
            }
        }
        out
    }

    /// The notes held at `t`.
    pub fn held(&self, t: f64) -> Vec<Held> {
        let again = |s: &Span| (s.chase && s.end - t > 0.15).then_some((Msg::On(s.key, s.vel), s.start));
        self.spans.iter().filter(|s| s.start <= t && s.end > t).map(|s| (s.track, s.key, again(s))).collect()
    }

    /// Each track's controllers as they stand at `t`, with when each was sent.
    pub fn controls(&self, t: f64) -> Vec<(u16, Msg, f64)> {
        let mut out: Vec<(u16, Msg, f64)> = Vec::new();
        let mut seen: Vec<(u16, u8)> = Vec::new();
        // the latest of each controller before t, newest first
        for e in self.events[..self.index_after(t)].iter().rev() {
            let id = match e.msg {
                Msg::Cc(n, _) => n,
                Msg::Bend(_) => 200,
                Msg::Pressure(_) => 201,
                _ => continue,
            };
            if !seen.contains(&(e.track, id)) {
                seen.push((e.track, id));
                out.push((e.track, e.msg, e.t));
            }
        }
        out.reverse();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::rain_on_neon;

    #[test]
    fn events_are_ordered_and_balanced() {
        let p = rain_on_neon();
        let tl = Timeline::from_project(&p);
        assert!(tl.events.windows(2).all(|w| w[0].t <= w[1].t));
        let ons = tl.events.iter().filter(|e| matches!(e.msg, Msg::On(..))).count();
        let offs = tl.events.iter().filter(|e| matches!(e.msg, Msg::Off(..))).count();
        assert_eq!(ons, offs);
        assert!((tl.music - 24.0 * 4.0 * 60.0 / 66.0).abs() < 1e-6);
    }

    /// A key written twice at the same moment sounds once, for the longer of the two,
    /// rather than being cut off by its own copy.
    #[test]
    fn a_doubled_note_plays_once_and_whole() {
        use crate::project::Note;
        let mut p = rain_on_neon();
        p.tracks.truncate(1);
        p.tracks[0].ctrls.clear();
        p.tracks[0].notes = vec![
            Note { start: 0, len: 1920, key: 60, vel: 90 },
            Note { start: 0, len: 3840, key: 60, vel: 70 },
            Note { start: 0, len: 3840, key: 64, vel: 70 },
        ];
        let tl = Timeline::from_project(&p);
        let of = |k: u8| tl.events.iter().filter(|e| matches!(e.msg, Msg::On(x, _) | Msg::Off(x) if x == k)).collect::<Vec<_>>();
        let c = of(60);
        assert_eq!(c.len(), 2, "{c:?}");
        assert_eq!(c[0].msg, Msg::On(60, 90));
        assert!((c[1].t - p.tick_secs(3840)).abs() < 1e-9);
        assert_eq!(of(64).len(), 2);
    }

    /// Expression glides between its points a unit at a time; the pedal still switches.
    #[test]
    fn expression_glides_between_points() {
        use crate::project::Ctrl;
        let mut p = rain_on_neon();
        p.tracks.truncate(1);
        p.tracks[0].notes.clear();
        p.tracks[0].ctrls = vec![
            Ctrl { tick: 0, kind: CtrlKind::Cc(11), value: 20 },
            Ctrl { tick: 3840, kind: CtrlKind::Cc(11), value: 120 },
            Ctrl { tick: 0, kind: CtrlKind::Cc(64), value: 0 },
            Ctrl { tick: 3840, kind: CtrlKind::Cc(64), value: 127 },
        ];
        let tl = Timeline::from_project(&p);
        let ex: Vec<(f64, u8)> = tl.events.iter().filter_map(|e| if let Msg::Cc(11, v) = e.msg { Some((e.t, v)) } else { None }).collect();
        assert_eq!(ex.len(), 101);
        assert!(ex.windows(2).all(|w| w[1].1 == w[0].1 + 1 && w[1].0 > w[0].0));
        assert_eq!(tl.events.iter().filter(|e| matches!(e.msg, Msg::Cc(64, _))).count(), 2);
    }

    #[test]
    fn chase_restarts_rain_but_not_thunder() {
        let p = rain_on_neon();
        let tl = Timeline::from_project(&p);
        let rain = p.tracks.iter().position(|t| t.name == "Rain").unwrap() as u16;
        let thunder = p.tracks.iter().position(|t| t.name == "Thunder").unwrap() as u16;
        let at = p.bar_secs() * 11.0 + 0.1 + p.bar_secs() * 0.75;
        let c = tl.chase(at);
        assert!(c.iter().any(|&(t, m, _)| t == rain && m == Msg::On(fx::RAIN, 100)));
        assert!(!c.iter().any(|(t, m, _)| *t == thunder && matches!(m, Msg::On(fx::THUNDER, _))));
    }
}
