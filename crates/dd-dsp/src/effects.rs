//! The shared effects around the reverb: a string-machine ensemble chorus and a
//! tempo-synced tape echo, plus the master soft clipper.
//!
//! Lifted from Ambient MIDI Generator's `mixer.rs` and `synth.rs`
//! (https://github.com/catskinroyale/ambient-midi-generator, MIT); made public, otherwise
//! unchanged.

use std::f32::consts::TAU;

use crate::fx::Echo;

/// Gentle saturation that leaves everything below 0.6 untouched.
#[inline]
pub fn soft_clip(x: f32) -> f32 {
    if x.abs() < 0.6 { x } else { x.signum() * (0.6 + 0.4 * ((x.abs() - 0.6) / 0.4).tanh()) }
}

/// A string-machine ensemble: three delays per side, swept by a slow and a
/// fast wobble a third of a cycle apart, so one voice sounds like several
/// slightly out-of-tune ones. Left and right sweep out of step, for width.
pub struct Ensemble {
    sr: f32,
    lines: [Vec<f32>; 2],
    idx: usize,
    slow: f32,
    fast: f32,
    /// The amount, gliding to `target`.
    pub amount: f32,
    pub target: f32,
    lp: [f32; 2],
    lp_coef: f32,
}

impl Ensemble {
    pub fn new(sr: f32) -> Self {
        let len = (sr * 0.02) as usize;
        Ensemble {
            sr,
            lines: [vec![0.0; len], vec![0.0; len]],
            idx: 0,
            slow: 0.0,
            fast: 0.0,
            amount: 0.0,
            target: 0.0,
            lp: [0.0; 2],
            lp_coef: (-TAU * 7000.0 / sr).exp(),
        }
    }

    /// Off, and not on its way in or out.
    pub fn active(&self) -> bool {
        self.target > 0.0 || self.amount > 1e-4
    }

    pub fn clear(&mut self) {
        for l in self.lines.iter_mut() {
            l.fill(0.0);
        }
        self.lp = [0.0; 2];
        self.amount = self.target;
    }

    #[inline]
    fn read(&self, side: usize, d: f32) -> f32 {
        let line = &self.lines[side];
        let n = line.len();
        let pos = self.idx as f32 + n as f32 - d;
        let i = pos as usize;
        let f = pos - i as f32;
        let a = line[i % n];
        let b = line[(i + 1) % n];
        a + (b - a) * f
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.amount += (self.target - self.amount) * 0.0005;
        let n = self.lines[0].len();
        self.lines[0][self.idx] = l;
        self.lines[1][self.idx] = r;
        self.slow = (self.slow + 0.6 / self.sr).fract();
        self.fast = (self.fast + 6.1 / self.sr).fract();
        let a = self.amount;
        let ms = self.sr * 0.001;
        let (base, slow, fast) = (6.0 * ms, (0.6 + 1.6 * a) * ms, (0.1 + 0.15 * a) * ms);
        let mut out = [0.0f32; 2];
        for (s, o) in out.iter_mut().enumerate() {
            let mut sum = 0.0;
            for k in 0..3 {
                let off = k as f32 / 3.0 + s as f32 / 6.0;
                let d = base + slow * ((self.slow + off) * TAU).sin() + fast * ((self.fast + off) * TAU).sin();
                sum += self.read(s, d);
            }
            // the bucket-brigade chips' dull top end
            // (the taps add up mostly out of phase, so scale them by the root of their number)
            self.lp[s] = self.lp_coef * self.lp[s] + (1.0 - self.lp_coef) * sum * 0.577;
            *o = self.lp[s];
        }
        self.idx = (self.idx + 1) % n;
        // the dry level falls as the chorus comes in, keeping the loudness about even
        let (dry, wet) = (1.0 - 0.4 * a, 0.9 * a);
        (l * dry + out[0] * wet, r * dry + out[1] * wet)
    }
}

/// The echo: a stereo, tempo-synced delay with darkening, slightly wobbling
/// repeats, which can bounce from side to side.
pub struct EchoFx {
    sr: f32,
    lines: [Vec<f32>; 2],
    idx: usize,
    /// Delay in samples, and the value it glides to when the tempo or time changes.
    delay: f32,
    pub target: f32,
    beats: f64,
    feedback: f32,
    ping_pong: bool,
    lp: [f32; 2],
    lp_coef: f32,
    hp: [f32; 2],
    hp_coef: f32,
    wow: f32,
    phase: f32,
    pub to_reverb: f32,
}

/// The longest echo, in seconds.
const MAX_ECHO_SECS: f32 = 3.0;

impl EchoFx {
    pub fn new(sr: f32) -> Self {
        let len = (sr * (MAX_ECHO_SECS + 0.1)) as usize;
        let mut e = EchoFx {
            sr,
            lines: [vec![0.0; len], vec![0.0; len]],
            idx: 0,
            delay: sr * 0.75,
            target: sr * 0.75,
            beats: 0.75,
            feedback: 0.4,
            ping_pong: true,
            lp: [0.0; 2],
            lp_coef: 0.0,
            hp: [0.0; 2],
            hp_coef: (-TAU * 140.0 / sr).exp(),
            wow: 0.0,
            phase: 0.0,
            to_reverb: 0.5,
        };
        e.set(&Echo::default(), 60.0);
        e.delay = e.target;
        e
    }

    pub fn set(&mut self, echo: &Echo, bpm: f64) {
        self.beats = echo.time.beats();
        self.feedback = echo.feedback.clamp(0.0, 1.0) * 0.88;
        self.ping_pong = echo.ping_pong;
        self.lp_coef = (-TAU * 1500.0 * 8f32.powf(echo.tone.clamp(0.0, 1.0)) / self.sr).exp();
        self.wow = echo.wow.clamp(0.0, 1.0);
        self.to_reverb = echo.to_reverb.clamp(0.0, 1.0);
        self.set_tempo(bpm);
    }

    pub fn set_tempo(&mut self, bpm: f64) {
        let secs = (self.beats * 60.0 / bpm.max(1.0)) as f32;
        self.target = secs.min(MAX_ECHO_SECS) * self.sr;
    }

    pub fn clear(&mut self) {
        for l in self.lines.iter_mut() {
            l.fill(0.0);
        }
        self.lp = [0.0; 2];
        self.hp = [0.0; 2];
        self.delay = self.target;
    }

    #[inline]
    fn read(&self, side: usize, d: f32) -> f32 {
        let line = &self.lines[side];
        let n = line.len();
        let pos = self.idx as f32 + n as f32 - d;
        let i = pos as usize;
        let f = pos - i as f32;
        let a = line[i % n];
        let b = line[(i + 1) % n];
        a + (b - a) * f
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        // glide to a new time slowly, like turning a tape echo's speed knob
        self.delay += (self.target - self.delay) * 0.0002;
        self.phase = (self.phase + 0.55 / self.sr).fract();
        let wobble = (self.phase * TAU).sin() * self.wow * 0.004 * self.sr;
        let d = (self.delay + wobble).clamp(1.0, self.lines[0].len() as f32 - 2.0);
        let out = [self.read(0, d), self.read(1, d)];
        let mut fb = [0.0f32; 2];
        for s in 0..2 {
            self.lp[s] = self.lp_coef * self.lp[s] + (1.0 - self.lp_coef) * out[s];
            self.hp[s] = self.hp_coef * self.hp[s] + (1.0 - self.hp_coef) * self.lp[s];
            fb[s] = (self.lp[s] - self.hp[s]) * self.feedback;
        }
        let (in_l, in_r) = if self.ping_pong {
            // a mono input starts on the left; each repeat crosses over
            ((l + r) * 0.5 + fb[1], fb[0])
        } else {
            (l + fb[0], r + fb[1])
        };
        let n = self.lines[0].len();
        self.lines[0][self.idx] = in_l.tanh();
        self.lines[1][self.idx] = in_r.tanh();
        self.idx = (self.idx + 1) % n;
        (out[0], out[1])
    }
}

/// Below this a low cut is off.
pub const LOW_CUT_OFF: f32 = 20.0;
/// At or above this a high cut is off.
pub const HIGH_CUT_OFF: f32 = 20_000.0;

/// One channel of a 12 dB/octave Butterworth state-variable filter (Andrew Simper's
/// zero-delay-feedback design), giving its low- and high-pass outputs.
#[derive(Clone, Copy, Default, Debug)]
struct Pole2 {
    ic1: f32,
    ic2: f32,
}

#[derive(Clone, Copy, Default, Debug)]
struct Coefs {
    a1: f32,
    a2: f32,
    a3: f32,
}

const BUTTERWORTH_K: f32 = std::f32::consts::SQRT_2;

impl Coefs {
    fn new(hz: f32, sr: f32) -> Coefs {
        let g = (std::f32::consts::PI * hz.clamp(10.0, sr * 0.45) / sr).tan();
        let a1 = 1.0 / (1.0 + g * (g + BUTTERWORTH_K));
        let a2 = g * a1;
        Coefs { a1, a2, a3: g * a2 }
    }
}

impl Pole2 {
    /// (low, high)
    #[inline]
    fn process(&mut self, c: &Coefs, x: f32) -> (f32, f32) {
        let v3 = x - self.ic2;
        let v1 = c.a1 * self.ic1 + c.a2 * v3;
        let v2 = self.ic2 + c.a2 * self.ic1 + c.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, x - BUTTERWORTH_K * v1 - v2)
    }
}

/// A track's low cut and high cut, on its output, so it works on any sound: the
/// synth, the kits and SoundFonts alike. Each is 12 dB/octave and off at its end of
/// the range ([`LOW_CUT_OFF`], [`HIGH_CUT_OFF`]). Allocation-free.
#[derive(Clone, Copy, Debug)]
pub struct CutFilter {
    sr: f32,
    low_hz: f32,
    high_hz: f32,
    low: Coefs,
    high: Coefs,
    hp: [Pole2; 2],
    lp: [Pole2; 2],
}

impl CutFilter {
    pub fn new(sr: f32) -> CutFilter {
        CutFilter {
            sr,
            low_hz: LOW_CUT_OFF,
            high_hz: HIGH_CUT_OFF,
            low: Coefs::default(),
            high: Coefs::default(),
            hp: Default::default(),
            lp: Default::default(),
        }
    }

    /// Set the cut-offs in Hz (cheap when they haven't changed).
    pub fn set(&mut self, low_hz: f32, high_hz: f32) {
        if low_hz != self.low_hz {
            if self.low_hz <= LOW_CUT_OFF {
                self.hp = Default::default();
            }
            self.low_hz = low_hz;
            self.low = Coefs::new(low_hz, self.sr);
        }
        if high_hz != self.high_hz {
            if self.high_hz >= HIGH_CUT_OFF {
                self.lp = Default::default();
            }
            self.high_hz = high_hz;
            self.high = Coefs::new(high_hz, self.sr);
        }
    }

    pub fn active(&self) -> bool {
        self.low_hz > LOW_CUT_OFF || self.high_hz < HIGH_CUT_OFF
    }

    /// Filter a block in place.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let (lo, hi) = (self.low_hz > LOW_CUT_OFF, self.high_hz < HIGH_CUT_OFF);
        for (ch, buf) in [l, r].into_iter().enumerate() {
            for x in buf.iter_mut() {
                if lo {
                    *x = self.hp[ch].process(&self.low, *x).1;
                }
                if hi {
                    *x = self.lp[ch].process(&self.high, *x).0;
                }
            }
        }
    }
}

/// The most a track's compressor ever takes off, in dB: past this a track loses its
/// life, so the gain reduction stops here however far over the threshold it goes.
pub const MAX_REDUCTION_DB: f32 = 6.0;
/// The soft knee's width in dB, centred on the threshold.
const KNEE_DB: f32 = 6.0;

/// A track's compressor, after its cuts and before its fader: both sides follow one
/// detector (the louder side's peak), so the image doesn't shift. A soft knee, attack
/// and release on the gain reduction in dB, at most [`MAX_REDUCTION_DB`] taken off,
/// then make-up gain. Allocation-free.
#[derive(Clone, Copy, Debug)]
pub struct Compressor {
    sr: f32,
    threshold_db: f32,
    /// 1 - 1/ratio: the share of the level over the threshold taken off.
    slope: f32,
    attack: f32,
    release: f32,
    /// The make-up gain now and where it's gliding to, as gains.
    makeup: f32,
    makeup_to: f32,
    /// The level it's following: up at once with each peak, falling at the release.
    level: f32,
    /// The gain reduction now, in dB (0 or more).
    reduction: f32,
}

impl Compressor {
    pub fn new(sr: f32) -> Compressor {
        let mut c = Compressor {
            sr,
            threshold_db: 0.0,
            slope: 0.0,
            attack: 0.0,
            release: 0.0,
            makeup: 1.0,
            makeup_to: 1.0,
            level: 0.0,
            reduction: 0.0,
        };
        c.set(-18.0, 2.0, 20.0, 120.0, 0.0);
        c.makeup = c.makeup_to;
        c
    }

    /// Threshold and make-up in dB, ratio (1 or more, as n:1), attack and release in ms.
    pub fn set(&mut self, threshold_db: f32, ratio: f32, attack_ms: f32, release_ms: f32, makeup_db: f32) {
        self.threshold_db = threshold_db;
        self.slope = 1.0 - 1.0 / ratio.max(1.0);
        let coef = |ms: f32| (-1.0 / (ms.max(0.1) * 0.001 * self.sr)).exp();
        self.attack = coef(attack_ms);
        self.release = coef(release_ms);
        self.makeup_to = 10f32.powf(makeup_db / 20.0);
    }

    /// Forget the level it was following (after it was off, or a panic).
    pub fn clear(&mut self) {
        self.level = 0.0;
        self.reduction = 0.0;
        self.makeup = self.makeup_to;
    }

    /// The gain reduction in dB a level in dB asks for: none below the knee, the
    /// ratio's share above it, a smooth curve between, never past the most.
    fn wanted(&self, level_db: f32) -> f32 {
        let over = level_db - self.threshold_db;
        let gr = if 2.0 * over < -KNEE_DB {
            0.0
        } else if 2.0 * over <= KNEE_DB {
            self.slope * (over + KNEE_DB / 2.0).powi(2) / (2.0 * KNEE_DB)
        } else {
            self.slope * over
        };
        gr.min(MAX_REDUCTION_DB)
    }

    /// Compress a block in place; returns the most gain reduction in it, in dB.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) -> f32 {
        let n = l.len().min(r.len());
        let (m0, m1) = (self.makeup, self.makeup_to);
        let inv = 1.0 / n.max(1) as f32;
        let mut most = 0.0f32;
        for k in 0..n {
            // the level falls at the release, so the reduction lets go at its pace, and
            // the reduction comes in at the attack, so a hit's front gets through
            let peak = l[k].abs().max(r[k].abs());
            self.level = if peak > self.level { peak } else { self.level * self.release };
            let level_db = if self.level > 1e-6 { 20.0 * self.level.log10() } else { -120.0 };
            let want = self.wanted(level_db);
            self.reduction = if want > self.reduction { want + (self.reduction - want) * self.attack } else { want };
            most = most.max(self.reduction);
            let g = (-self.reduction * std::f32::consts::LN_10 / 20.0).exp() * (m0 + (m1 - m0) * (k + 1) as f32 * inv);
            l[k] *= g;
            r[k] *= g;
        }
        self.makeup = m1;
        most
    }
}

#[cfg(test)]
mod compressor_tests {
    use super::*;

    /// The steady level (dB) of a 1 kHz tone at `in_db` once compressed, and the
    /// reduction it reported.
    fn through(c: &mut Compressor, in_db: f32, secs: f32) -> (f32, f32) {
        let sr = 48_000.0;
        let a = 10f32.powf(in_db / 20.0);
        let n = (secs * sr) as usize;
        let mut l: Vec<f32> = (0..n).map(|i| a * (TAU * 1000.0 * i as f32 / sr).sin()).collect();
        let mut r = l.clone();
        let gr = c.process(&mut l, &mut r);
        let peak = l[n / 2..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        (20.0 * peak.log10(), gr)
    }

    #[test]
    fn compresses_over_the_threshold_by_its_ratio() {
        let mut c = Compressor::new(48_000.0);
        c.set(-20.0, 4.0, 10.0, 100.0, 0.0);
        // well under the knee: untouched
        let (out, gr) = through(&mut c, -30.0, 0.5);
        assert!((out + 30.0).abs() < 0.05 && gr < 0.01, "{out} {gr}");
        // 8 dB over at 4:1: 6 dB taken off, to 2 dB over
        let (out, gr) = through(&mut c, -12.0, 0.5);
        assert!((out + 18.0).abs() < 0.2, "{out}");
        assert!((gr - 6.0).abs() < 0.2, "{gr}");
        // make-up brings it back up
        c.set(-20.0, 4.0, 10.0, 100.0, 3.0);
        let (out, _) = through(&mut c, -12.0, 0.5);
        assert!((out + 15.0).abs() < 0.2, "{out}");
    }

    #[test]
    fn never_takes_off_more_than_six_db() {
        let mut c = Compressor::new(48_000.0);
        c.set(-40.0, 10.0, 5.0, 100.0, 0.0);
        let (out, gr) = through(&mut c, -6.0, 0.5);
        assert!(gr <= MAX_REDUCTION_DB + 1e-3, "{gr}");
        assert!((out + 12.0).abs() < 0.2, "{out}");
    }

    #[test]
    fn a_slow_attack_lets_the_hit_through() {
        let sr = 48_000.0;
        let mut c = Compressor::new(sr);
        c.set(-20.0, 4.0, 25.0, 100.0, 0.0);
        let mut l = vec![0.5f32; 48];
        let mut r = l.clone();
        c.process(&mut l, &mut r);
        // the first millisecond of a hit is barely touched
        assert!(l[47] > 0.45, "{}", l[47]);
    }
}

#[cfg(test)]
mod cut_tests {
    use super::*;

    fn level(hz: f32, low: f32, high: f32) -> f32 {
        let sr = 48_000.0;
        let mut f = CutFilter::new(sr);
        f.set(low, high);
        let n = 48_000;
        let mut l: Vec<f32> = (0..n).map(|i| (TAU * hz * i as f32 / sr).sin()).collect();
        let mut r = l.clone();
        f.process(&mut l, &mut r);
        l[n / 2..].iter().fold(0.0f32, |m, x| m.max(x.abs()))
    }

    #[test]
    fn cuts_where_asked_and_leaves_the_rest() {
        // off: untouched
        assert!((level(50.0, LOW_CUT_OFF, HIGH_CUT_OFF) - 1.0).abs() < 1e-3);
        // a low cut at 200 Hz: -3 dB there, about -24 dB two octaves below, the top kept
        assert!((level(200.0, 200.0, HIGH_CUT_OFF) - 0.707).abs() < 0.03);
        assert!(level(50.0, 200.0, HIGH_CUT_OFF) < 0.07);
        assert!(level(4000.0, 200.0, HIGH_CUT_OFF) > 0.99);
        // a high cut at 2 kHz
        assert!((level(2000.0, LOW_CUT_OFF, 2000.0) - 0.707).abs() < 0.03);
        assert!(level(8000.0, LOW_CUT_OFF, 2000.0) < 0.07);
        assert!(level(100.0, LOW_CUT_OFF, 2000.0) > 0.99);
    }
}

/// Worn tape over the whole mix: the pitch wowing slowly and fluttering quickly as the
/// transport wavers (and wandering now and then as it drags), the loud moments saturated
/// softly, and the top end dulled. One transport, so both sides waver together.
pub struct Tape {
    sr: f32,
    lines: [Vec<f32>; 2],
    idx: usize,
    wow: f32,
    flutter: f32,
    /// The drag: a slow random wander, and where it is heading.
    drag: f32,
    drag_to: f32,
    drag_step: u32,
    seed: u64,
    lp: [f32; 2],
    /// The amount, gliding to `target`.
    pub amount: f32,
    pub target: f32,
}

/// The tape's delay around which it wavers, in seconds.
const TAPE_BASE_SECS: f32 = 0.006;

impl Tape {
    pub fn new(sr: f32) -> Self {
        let len = (sr * 0.02) as usize;
        Tape {
            sr,
            lines: [vec![0.0; len], vec![0.0; len]],
            idx: 0,
            wow: 0.0,
            flutter: 0.0,
            drag: 0.0,
            drag_to: 0.0,
            drag_step: 0,
            seed: 0x7A9E_0000_0001,
            lp: [0.0; 2],
            amount: 0.0,
            target: 0.0,
        }
    }

    /// Off, and not on its way in or out.
    pub fn active(&self) -> bool {
        self.target > 0.0 || self.amount > 1e-4
    }

    pub fn clear(&mut self) {
        for l in self.lines.iter_mut() {
            l.fill(0.0);
        }
        self.lp = [0.0; 2];
        self.amount = self.target;
    }

    fn rand(&mut self) -> f32 {
        // splitmix64: the same wander every time
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    }

    #[inline]
    fn read(&self, side: usize, d: f32) -> f32 {
        let line = &self.lines[side];
        let n = line.len();
        let pos = self.idx as f32 + n as f32 - d;
        let i = pos as usize;
        let f = pos - i as f32;
        let a = line[i % n];
        let b = line[(i + 1) % n];
        a + (b - a) * f
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.amount += (self.target - self.amount) * 0.0005;
        let a = self.amount;
        let n = self.lines[0].len();
        self.lines[0][self.idx] = l;
        self.lines[1][self.idx] = r;
        self.wow = (self.wow + 0.43 / self.sr).fract();
        self.flutter = (self.flutter + 6.3 / self.sr).fract();
        // a new place for the drag to wander to every 0.7 s or so
        if self.drag_step == 0 {
            self.drag_to = self.rand();
            self.drag_step = (self.sr * 0.7) as u32;
        }
        self.drag_step -= 1;
        self.drag += (self.drag_to - self.drag) * (1.0 / (self.sr * 0.5));
        let ms = self.sr * 0.001;
        // (about ±12 cents of wow at full, ±1.5 of flutter, ±6 of drag)
        let d = TAPE_BASE_SECS * self.sr + a * ms * (2.9 * (self.wow * TAU).sin() + 0.05 * (self.flutter * TAU).sin() + 1.4 * self.drag);
        let d = d.clamp(1.0, n as f32 - 2.0);
        let (wet_l, wet_r) = (self.read(0, d), self.read(1, d));
        self.idx = (self.idx + 1) % n;
        // the top dulled: from 20 kHz untouched to 7 kHz at full
        let hz = 20000.0 * (7000.0f32 / 20000.0).powf(a);
        let c = (-TAU * hz / self.sr).exp();
        // saturation: untouched below a knee that falls as it's driven (to 0.55 at
        // full), rounded off above it, never past full scale
        let knee = 1.0 - 0.45 * a;
        let sat = |x: f32| {
            let m = x.abs();
            if m <= knee { x } else { x.signum() * (knee + (1.0 - knee) * ((m - knee) / (1.0 - knee)).tanh()) }
        };
        let mut out = [0.0f32; 2];
        for (s, (o, x)) in out.iter_mut().zip([wet_l, wet_r]).enumerate() {
            self.lp[s] = c * self.lp[s] + (1.0 - c) * x;
            *o = sat(self.lp[s]);
        }
        // fade from the dry signal to the tape's, so turning it on doesn't jump
        let mix = (a * 8.0).min(1.0);
        (l + (out[0] - l) * mix, r + (out[1] - r) * mix)
    }
}

#[cfg(test)]
mod tape_tests {
    use super::*;

    /// Off, it passes the signal untouched; on, a steady tone comes out wavering in
    /// pitch, a little dulled and saturated, never louder than it went in.
    #[test]
    fn tape_wavers_and_stays_in_bounds() {
        let sr = 48_000.0;
        let tone = |i: usize| 0.9 * (TAU * 440.0 * i as f32 / sr).sin();
        let mut off = Tape::new(sr);
        for i in 0..4800 {
            let (a, b) = off.process(tone(i), tone(i));
            assert_eq!((a, b), (tone(i), tone(i)));
        }
        assert!(!off.active());
        let mut t = Tape::new(sr);
        t.target = 1.0;
        t.amount = 1.0;
        let n = 48_000 * 4;
        let out: Vec<f32> = (0..n).map(|i| t.process(tone(i), tone(i)).0).collect();
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 0.95));
        // the period between upward zero crossings wanders
        let ups: Vec<usize> = (1..n).filter(|&i| out[i - 1] < 0.0 && out[i] >= 0.0).collect();
        let periods: Vec<f32> = ups.windows(2).map(|w| (w[1] - w[0]) as f32).collect();
        let (lo, hi) = periods.iter().fold((f32::MAX, 0.0f32), |(a, b), p| (a.min(*p), b.max(*p)));
        assert!(hi - lo >= 1.0, "{lo}..{hi}");
        assert!(hi / lo < 1.05, "{lo}..{hi}");
    }
}

/// Analogue warmth over the whole mix (D71): the colour of a valve stage and a console,
/// not tape's wow or hiss. A gentle lift around the low mids, a soft asymmetric
/// saturation that adds mostly second (even) harmonics with a little third, a softened top,
/// and the level matched so turning it on doesn't just make it louder. Deterministic,
/// no allocation; the amount glides so it can be switched while playing.
pub struct Warmth {
    sr: f32,
    /// The low-mid lift's one-pole low-pass state, the top's, and the DC blocker's.
    low: [f32; 2],
    top: [f32; 2],
    dc_x: [f32; 2],
    dc_y: [f32; 2],
    /// The amount, gliding to `target`.
    pub amount: f32,
    pub target: f32,
}

impl Warmth {
    pub fn new(sr: f32) -> Self {
        Warmth { sr, low: [0.0; 2], top: [0.0; 2], dc_x: [0.0; 2], dc_y: [0.0; 2], amount: 0.0, target: 0.0 }
    }

    /// Off, and not on its way in or out.
    pub fn active(&self) -> bool {
        self.target > 0.0 || self.amount > 1e-4
    }

    pub fn clear(&mut self) {
        self.low = [0.0; 2];
        self.top = [0.0; 2];
        self.dc_x = [0.0; 2];
        self.dc_y = [0.0; 2];
        self.amount = self.target;
    }

    #[inline]
    fn side(&mut self, s: usize, x: f32, a: f32) -> f32 {
        let k_low = 1.0 - (-std::f32::consts::TAU * 220.0 / self.sr).exp();
        // the top rolls from about 16 kHz down to 7 kHz as the amount rises
        let fc = 16_000.0 - 9_000.0 * a;
        let k_top = 1.0 - (-std::f32::consts::TAU * fc / self.sr).exp();
        // a low-mid lift of up to about 3 dB
        self.low[s] += (x - self.low[s]) * k_low;
        let lifted = x + self.low[s] * 0.4 * a;
        // asymmetric saturation: tanh with a bias, so the curve bends more one way (even
        // harmonics), driven harder as the amount rises, then the bias's offset taken away
        // (scaled so a moderate level, 0.3, passes at unity: louder bends, quieter is clean)
        let drive = 1.0 + 1.5 * a;
        let bias = 0.15 * a;
        let norm = 0.3 / (0.3 * drive).tanh();
        let y = ((lifted * drive + bias).tanh() - bias.tanh()) * norm;
        // the DC the asymmetry leaves, blocked (a 10 Hz high-pass)
        let r = 1.0 - std::f32::consts::TAU * 10.0 / self.sr;
        let out = y - self.dc_x[s] + r * self.dc_y[s];
        self.dc_x[s] = y;
        self.dc_y[s] = out;
        self.top[s] += (out - self.top[s]) * k_top;
        // matched loudness: the saturation and lift together come out about level
        let wet = self.top[s] * (1.0 - 0.1 * a);
        x + (wet - x) * a.min(1.0).sqrt()
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.amount += (self.target - self.amount) * 0.0005;
        let a = self.amount;
        (self.side(0, l, a), self.side(1, r, a))
    }
}

#[cfg(test)]
mod warmth_tests {
    use super::Warmth;

    /// A sine through it gains a second harmonic, keeps about its level, and nothing
    /// passes through when it is off.
    #[test]
    fn adds_even_harmonics_at_about_the_same_level() {
        let sr = 48_000.0;
        let mut w = Warmth::new(sr);
        w.target = 1.0;
        w.clear();
        let f = 440.0;
        let n = 48_000;
        let (mut h1, mut h2, mut e_in, mut e_out) = ([0.0f64; 2], [0.0f64; 2], 0.0f64, 0.0f64);
        for i in 0..n {
            let t = i as f32 / sr;
            let x = 0.5 * (std::f32::consts::TAU * f * t).sin();
            let (y, _) = w.process(x, x);
            if i > 4800 {
                let ph = std::f64::consts::TAU * f as f64 * t as f64;
                h1[0] += y as f64 * ph.sin();
                h1[1] += y as f64 * ph.cos();
                h2[0] += y as f64 * (2.0 * ph).sin();
                h2[1] += y as f64 * (2.0 * ph).cos();
                e_in += (x * x) as f64;
                e_out += (y * y) as f64;
            }
        }
        let a1 = h1[0].hypot(h1[1]);
        let a2 = h2[0].hypot(h2[1]);
        assert!(a2 / a1 > 0.005, "second harmonic {:.4}", a2 / a1);
        let db = 10.0 * (e_out / e_in).log10();
        assert!(db.abs() < 2.5, "level changed by {db:.2} dB");
        let mut off = Warmth::new(sr);
        assert!(!off.active());
        assert_eq!(off.process(0.3, -0.2), (0.3, -0.2));
    }
}
