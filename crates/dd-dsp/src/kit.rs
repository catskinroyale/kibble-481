// Copied from Ambient MIDI Generator (src/kit.rs, MIT); the ship's sounds (hull groan,
// pipe clang, steam hiss, ticking, tape hiss, metal scrape, engine throb, life-support
// pump) were added here for Derelict.
//! The score kit: trailer drums, and effects (a sub drone, 808-style booms,
//! braams, risers, reversed cymbals, whooshes, impacts and glassy grains), all
//! synthesised here from oscillators and seeded noise. The built-in synth
//! renders them at its own sample rate, and examples/make_soundfont.rs bakes
//! them into the Ambient Electronic SoundFont, so this file uses nothing else
//! from the crate.

use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// Keys of the drum part. They sit where General MIDI puts similar drums, so
/// another kit plays something like them.
pub mod drum {
    /// A soft, muffled kick, played in pairs like a heartbeat.
    /// A deep, dull kick with no click, heavy rather than punchy.
    pub const DEEP_KICK: u8 = 34;
    pub const HEARTBEAT: u8 = 35;
    pub const KICK: u8 = 36;
    /// A short filtered tick.
    pub const TICK: u8 = 37;
    pub const SNARE: u8 = 38;
    pub const CLAP: u8 = 39;
    /// A snare with a short burst of dense room, cut off: the 1980s gated sound.
    pub const GATED_SNARE: u8 = 40;
    pub const TOM_LOW: u8 = 41;
    pub const HAT: u8 = 42;
    pub const TOM_MID: u8 = 43;
    pub const TOM_HIGH: u8 = 45;
    pub const CRASH: u8 = 49;
    /// Tabla: the small drum's ringing "tin", and the large drum's low
    /// stroke, swooping up as the palm slides. General MIDI kits play bongos.
    pub const TABLA_HIGH: u8 = 60;
    pub const TABLA_LOW: u8 = 61;
    /// A dry wooden click.
    pub const WOOD: u8 = 76;
    pub const SHAKER: u8 = 82;
}

/// Keys of the effects part. The pitched sounds take an octave of keys each:
/// play the note wanted in that octave. The drone sounds at the key; the
/// booms, braams and grains an octave below it.
pub mod fx {
    pub const DRONE: u8 = 24;
    pub const BOOM: u8 = 36;
    pub const BRAAM: u8 = 48;
    pub const RISER: u8 = 60;
    pub const RISER_LONG: u8 = 61;
    pub const REVERSE: u8 = 62;
    pub const REVERSE_LONG: u8 = 63;
    pub const WHOOSH: u8 = 64;
    pub const DOWNLIFTER: u8 = 65;
    pub const RAIN: u8 = 66;
    pub const IMPACT: u8 = 67;
    /// Distant thunder.
    pub const THUNDER: u8 = 68;
    /// Machinery and mains hum, far off.
    pub const HUM: u8 = 69;
    /// The buzz and flicker of a neon sign.
    pub const NEON: u8 = 70;
    /// Distant metal: a slow, bowed clang.
    pub const METAL: u8 = 71;
    pub const GRAINS: u8 = 72;
    /// A slowly evolving analogue drone, two octaves below the key.
    pub const ANALOG_DRONE: u8 = 84;
    /// A concert timpani, tuned: its octave of keys plays C2 to B2.
    pub const TIMPANI: u8 = 96;
    /// A ship's hull groaning under strain, tuned: its octave of keys plays C1 to B1.
    pub const HULL: u8 = 0;
    /// A struck pipe ringing down a corridor, tuned: its octave of keys plays C3 to B3.
    pub const PIPE: u8 = 12;
    /// A valve venting steam.
    pub const STEAM: u8 = 116;
    /// Faint mechanical ticking, a relay or a clock: a tick for a firm note (velocity
    /// `TICK_FROM` or more), its lower tock for a soft one (the ambience plays one on every
    /// beat). Every key of the kit is taken, so the tock is a velocity layer of this key.
    pub const TICKING: u8 = 117;
    /// The softest velocity that plays the tick rather than the tock.
    pub const TICK_FROM: u8 = 64;
    /// Tape hiss, for as long as it's held.
    pub const TAPE_HISS: u8 = 118;
    /// Metal dragged on metal.
    pub const SCRAPE: u8 = 119;
    /// Heavy machinery deep in a ship, throbbing, for as long as it's held.
    pub const ENGINE: u8 = 120;
    /// A life-support pump breathing in and out with a clank, for as long as it's held.
    pub const PUMP: u8 = 121;
    /// A radio far off between stations: static that fades and sputters, a whistle
    /// drifting through it, for as long as it's held.
    pub const RADIO: u8 = 122;
    /// A worn record's surface: crackle and pops over a faint hiss, for as long as it's held.
    pub const CRACKLE: u8 = 123;
    /// Birdsong in the trees: chirps, warbles and calls near and far, for as long as it's held.
    pub const BIRDS: u8 = 124;
    /// A playground across the field: children calling, laughing and chattering, far
    /// off, for as long as it's held.
    pub const PLAYGROUND: u8 = 125;
    /// Crickets in the grass at dusk: chirping near and far, out of step, for as long
    /// as it's held.
    pub const CRICKETS: u8 = 126;
    /// A breeze through the trees: soft gusts of air and the leaves rustling with them,
    /// for as long as it's held.
    pub const BREEZE: u8 = 127;
}

/// The drum kit's General MIDI program: the Orchestra kit's place, so a General
/// MIDI SoundFont plays concert drums instead.
pub const KIT_PROGRAM: u8 = 48;
/// The effects' program: General MIDI's Reverse Cymbal.
pub const FX_PROGRAM: u8 = 119;

/// How long the risers and reversed cymbals take to reach their peak, which
/// is where they end.
pub const RISER_SECS: f64 = 4.0;
pub const RISER_LONG_SECS: f64 = 8.0;
pub const REVERSE_SECS: f64 = 2.0;
pub const REVERSE_LONG_SECS: f64 = 4.0;
/// When a whoosh is loudest.
pub const WHOOSH_PEAK_SECS: f64 = 0.9;

/// One sound of the kit.
pub struct Sound {
    /// The SoundFont builder names its samples with it.
    #[allow(dead_code)]
    pub name: &'static str,
    /// The keys it plays on: one, or an octave for a pitched sound.
    pub keys: (u8, u8),
    /// The key on which the sample plays at the pitch it was made.
    pub root: u8,
    pub data: Arc<[f32]>,
    /// Loop start and end for a sustained sound. The samples just past the
    /// end repeat the loop's start, for interpolation.
    pub looped: Option<(usize, usize)>,
    /// For a sustained sound: how long it takes to swell in, and to die away
    /// once let go, in seconds.
    pub fades: (f64, f64),
    /// The velocities it plays at: all of them, or a layer (the ticking's tick for a firm
    /// note, its tock for a soft one).
    pub vels: (u8, u8),
}

impl Sound {
    pub fn pitched(&self) -> bool {
        self.keys.0 != self.keys.1
    }
}

/// The drum part's sounds.
pub fn drums(sr: f64) -> Vec<Sound> {
    vec![
        one(drum::DEEP_KICK, "Dull Kick", 0.95, deep_kick(sr)),
        one(drum::HEARTBEAT, "Heartbeat", 0.85, heartbeat(sr)),
        one(drum::KICK, "Trailer Kick", 1.0, kick(sr)),
        one(drum::TICK, "Tick", 0.3, tick(sr)),
        one(drum::SNARE, "Big Snare", 0.75, snare(sr)),
        one(drum::CLAP, "Clap", 0.55, clap(sr)),
        one(drum::GATED_SNARE, "Gated Snare", 0.6, gated_snare(sr)),
        one(drum::TOM_LOW, "Taiko Low", 1.0, tom(sr, 58.0, 0.5, 11)),
        one(drum::HAT, "Filtered Hat", 0.22, hat(sr)),
        one(drum::TOM_MID, "Taiko Mid", 0.9, tom(sr, 78.0, 0.42, 12)),
        one(drum::TOM_HIGH, "Taiko High", 0.8, tom(sr, 104.0, 0.34, 13)),
        one(drum::CRASH, "Crash", 0.4, cymbal(sr, 4.5, 1.1, 14)),
        one(drum::TABLA_HIGH, "Tabla", 0.55, tabla_high(sr)),
        one(drum::TABLA_LOW, "Tabla Low", 0.75, tabla_low(sr)),
        one(drum::WOOD, "Wood Click", 0.4, wood(sr)),
        one(drum::SHAKER, "Shaker", 0.2, shaker(sr)),
    ]
}

/// The effects part's sounds.
pub fn effects(sr: f64) -> Vec<Sound> {
    let (drone, looped) = drone(sr);
    let reverse = |secs: f64, seed| {
        let mut c = cymbal(sr, secs, secs / 3.0, seed);
        c.reverse();
        fade(&mut c, sr, 0.04, 0.006);
        c
    };
    vec![
        Sound { looped: Some(looped), ..pitched(fx::DRONE, "Sub Drone", 0.5, drone) },
        pitched(fx::BOOM, "Sub Boom", 1.0, boom(sr)),
        pitched(fx::BRAAM, "Braam", 0.85, braam(sr)),
        one(fx::RISER, "Riser", 0.42, riser(sr, RISER_SECS, 21)),
        one(fx::RISER_LONG, "Long Riser", 0.42, riser(sr, RISER_LONG_SECS, 22)),
        one(fx::REVERSE, "Reverse Cymbal", 0.45, reverse(REVERSE_SECS, 23)),
        one(fx::REVERSE_LONG, "Long Reverse Cymbal", 0.45, reverse(REVERSE_LONG_SECS, 24)),
        one(fx::WHOOSH, "Whoosh", 0.4, whoosh(sr)),
        one(fx::DOWNLIFTER, "Downlifter", 0.4, downlifter(sr)),
        looping(fx::RAIN, "Rain", 0.3, rain(sr), (5.0, 6.0)),
        one(fx::IMPACT, "Impact", 1.0, impact(sr)),
        one(fx::THUNDER, "Thunder", 0.8, thunder(sr)),
        looping(fx::HUM, "Hum", 0.35, hum(sr), (4.0, 5.0)),
        looping(fx::NEON, "Neon Buzz", 0.18, neon(sr), (0.3, 1.5)),
        one(fx::METAL, "Distant Metal", 0.4, metal(sr)),
        pitched(fx::GRAINS, "Glass Grains", 0.32, grains(sr)),
        pitched(fx::ANALOG_DRONE, "Analog Drone", 0.55, analog_drone(sr)),
        pitched(fx::TIMPANI, "Timpani", 1.0, timpani(sr)),
        pitched(fx::HULL, "Hull Groan", 0.8, hull(sr)),
        pitched(fx::PIPE, "Pipe Clang", 0.55, pipe(sr)),
        one(fx::STEAM, "Steam Hiss", 0.3, steam(sr)),
        // (the tick played firmly, the tock softly: each as loud as the old loop's at the
        // velocities the ambience plays them)
        Sound { vels: (fx::TICK_FROM, 127), ..one(fx::TICKING, "Ticking", 0.09, ticking(sr, 3100.0)) },
        Sound { vels: (1, fx::TICK_FROM - 1), ..one(fx::TICKING, "Tock", 0.17, ticking(sr, 2300.0)) },
        looping(fx::TAPE_HISS, "Tape Hiss", 0.06, tape_hiss(sr), (1.5, 2.0)),
        one(fx::SCRAPE, "Metal Scrape", 0.4, scrape(sr)),
        looping(fx::ENGINE, "Engine Throb", 0.7, engine(sr), (2.0, 3.0)),
        looping(fx::PUMP, "Life Support", 0.45, pump(sr), (0.5, 1.5)),
        looping(fx::RADIO, "Radio Static", 0.3, radio(sr), (2.0, 3.0)),
        looping(fx::CRACKLE, "Vinyl Crackle", 0.35, crackle(sr), (0.5, 1.5)),
        looping(fx::BIRDS, "Birdsong", 0.4, birds(sr), (3.0, 4.0)),
        looping(fx::PLAYGROUND, "Playground", 0.4, playground(sr), (3.0, 4.0)),
        looping(fx::CRICKETS, "Crickets", 0.35, crickets(sr), (3.0, 4.0)),
        looping(fx::BREEZE, "Breeze", 0.45, breeze(sr), (4.0, 5.0)),
    ]
}

/// The pitch the pitched sounds are made at, as a key: F#, in the middle of
/// their octave, so no key moves the sample more than half an octave.
const MADE_AT: u8 = 6;

/// The kit's loudest sounds peak this far below full scale.
const LEVEL: f64 = 0.75;

fn finish(data: Vec<f64>, gain: f64) -> Arc<[f32]> {
    let peak = data.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-9);
    data.iter().map(|v| (v / peak * gain * LEVEL) as f32).collect()
}

fn one(key: u8, name: &'static str, gain: f64, data: Vec<f64>) -> Sound {
    Sound { name, keys: (key, key), root: key, data: finish(data, gain), looped: None, fades: (0.6, 2.5), vels: (1, 127) }
}

/// An unpitched sustained sound on one key, looping until it is let go.
fn looping(key: u8, name: &'static str, gain: f64, (data, looped): (Vec<f64>, (usize, usize)), fades: (f64, f64)) -> Sound {
    Sound { looped: Some(looped), fades, ..one(key, name, gain, data) }
}

/// A sound for the octave of keys from `base`, which plays the sample as made
/// on `base + MADE_AT`. Sounds that play an octave below their keys are made
/// an octave down.
fn pitched(base: u8, name: &'static str, gain: f64, data: Vec<f64>) -> Sound {
    Sound { name, keys: (base, base + 11), root: base + MADE_AT, data: finish(data, gain), looped: None, fades: (0.6, 2.5), vels: (1, 127) }
}

/// The frequency of the made-at note in the octave of keys from `base`.
fn made_hz(base: u8) -> f64 {
    440.0 * 2f64.powf((base as f64 + MADE_AT as f64 - 69.0) / 12.0)
}

// ------------------------------------------------------------------ helpers

/// Deterministic noise (splitmix64), so the kit is the same every time.
struct Noise(u64);

impl Noise {
    fn new(seed: u64) -> Self {
        Noise(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ 0x5EED_0000_0000_0000)
    }

    /// Uniform in 0..1.
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in -1..1.
    fn next(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// A state-variable filter (Simper's trapezoidal form), which can be retuned
/// every sample.
#[derive(Default)]
struct Svf {
    ic1: f64,
    ic2: f64,
}

struct Bands {
    low: f64,
    band: f64,
    high: f64,
}

impl Svf {
    fn run(&mut self, x: f64, hz: f64, q: f64, sr: f64) -> Bands {
        let g = (PI * (hz / sr).clamp(1e-5, 0.49)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        Bands { low: v2, band: v1, high: x - k * v1 - v2 }
    }
}

/// A band-limited sawtooth (PolyBLEP).
#[derive(Default)]
struct Saw {
    phase: f64,
}

impl Saw {
    fn next(&mut self, hz: f64, sr: f64) -> f64 {
        let dt = (hz / sr).min(0.5);
        let t = self.phase;
        let mut y = 2.0 * t - 1.0;
        if t < dt {
            let x = t / dt;
            y -= x + x - x * x - 1.0;
        } else if t > 1.0 - dt {
            let x = (t - 1.0) / dt;
            y -= x * x + x + x + 1.0;
        }
        self.phase += dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        y
    }
}

/// A sine whose frequency can change every sample.
#[derive(Default)]
struct Osc {
    phase: f64,
}

impl Osc {
    fn next(&mut self, hz: f64, sr: f64) -> f64 {
        let y = (TAU * self.phase).sin();
        self.phase = (self.phase + hz / sr).fract();
        y
    }
}

/// Soft saturation that keeps the level of quiet signals.
fn drive(x: f64, amount: f64) -> f64 {
    (x * amount).tanh() / amount.tanh()
}

/// Fade in over `inn` and out over `out` seconds.
fn fade(data: &mut [f64], sr: f64, inn: f64, out: f64) {
    let (a, b) = ((inn * sr) as usize, (out * sr) as usize);
    for (i, v) in data.iter_mut().take(a).enumerate() {
        *v *= i as f64 / a as f64;
    }
    for (i, v) in data.iter_mut().rev().take(b).enumerate() {
        *v *= i as f64 / b as f64;
    }
}

fn len(sr: f64, secs: f64) -> usize {
    (secs * sr) as usize
}

// -------------------------------------------------------------------- drums

/// A deep, soft kick with no click: felt more than heard.
fn heartbeat(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let mut lp = Svf::default();
    let mut noise = Noise::new(1);
    let mut out: Vec<f64> = (0..len(sr, 0.9))
        .map(|i| {
            let t = i as f64 / sr;
            let body = osc.next(40.0 + 34.0 * (-t / 0.03).exp(), sr) * (-t / 0.17).exp();
            let thump = lp.run(noise.next(), 260.0, 0.7, sr).low * (-t / 0.012).exp();
            drive(body + 0.6 * thump, 1.3)
        })
        .collect();
    fade(&mut out, sr, 0.002, 0.05);
    out
}

/// A deep, heavy kick, muffled: a slow sine drop into a long, low body.
fn deep_kick(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let mut lp = Svf::default();
    let mut noise = Noise::new(8);
    let mut out: Vec<f64> = (0..len(sr, 1.6))
        .map(|i| {
            let t = i as f64 / sr;
            let body = osc.next(34.0 + 24.0 * (-t / 0.05).exp(), sr) * (-t / 0.38).exp() * (1.0 - (-t / 0.004).exp());
            let thump = lp.run(noise.next(), 180.0, 0.7, sr).low * (-t / 0.02).exp();
            drive(body + 0.5 * thump, 1.6)
        })
        .collect();
    fade(&mut out, sr, 0.001, 0.2);
    out
}

/// A big, round kick: a falling sine with a long sub tail and a beater click.
fn kick(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let mut hp = Svf::default();
    let mut noise = Noise::new(2);
    let mut out: Vec<f64> = (0..len(sr, 1.4))
        .map(|i| {
            let t = i as f64 / sr;
            let amp = 0.7 * (-t / 0.22).exp() + 0.3 * (-t / 0.6).exp();
            let body = osc.next(46.0 + 120.0 * (-t / 0.032).exp(), sr) * amp;
            let click = hp.run(noise.next(), 3000.0, 0.7, sr).high * (-t / 0.003).exp();
            drive(body + 0.35 * click, 1.8)
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.1);
    out
}

fn tick(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let mut bp = Svf::default();
    let mut noise = Noise::new(3);
    let mut out: Vec<f64> = (0..len(sr, 0.2))
        .map(|i| {
            let t = i as f64 / sr;
            bp.run(noise.next(), 4200.0, 3.0, sr).band * (-t / 0.012).exp() + 0.3 * osc.next(2600.0, sr) * (-t / 0.006).exp()
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.03);
    out
}

/// A closed hat, filtered down to a soft tick of air.
fn hat(sr: f64) -> Vec<f64> {
    let mut bp = Svf::default();
    let mut hp = Svf::default();
    let mut noise = Noise::new(4);
    let mut out: Vec<f64> = (0..len(sr, 0.25))
        .map(|i| {
            let t = i as f64 / sr;
            let x = hp.run(noise.next(), 5000.0, 0.7, sr).high;
            bp.run(x, 7500.0, 1.2, sr).band * (-t / 0.03).exp()
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.04);
    out
}

/// A big snare: a short tuned body, a wire rattle and a little room after it.
fn snare(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let (mut bp, mut hp, mut lp) = (Svf::default(), Svf::default(), Svf::default());
    let mut noise = Noise::new(5);
    let mut out: Vec<f64> = (0..len(sr, 1.2))
        .map(|i| {
            let t = i as f64 / sr;
            let n = noise.next();
            let body = osc.next(180.0 + 70.0 * (-t / 0.02).exp(), sr) * (-t / 0.07).exp();
            let wires = (bp.run(n, 2200.0, 0.8, sr).band + 0.6 * hp.run(n, 3500.0, 0.7, sr).high) * (-t / 0.16).exp();
            let room = lp.run(n, 3000.0, 0.7, sr).low * 0.12 * (-t / 0.4).exp() * (1.0 - (-t / 0.02).exp());
            drive(0.8 * body + wires + room, 1.5)
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.15);
    out
}

/// A handclap: a few quick bursts, then a short tail.
fn clap(sr: f64) -> Vec<f64> {
    let mut bp = Svf::default();
    let mut noise = Noise::new(6);
    let bursts = [0.0, 0.011, 0.023, 0.034];
    let mut out: Vec<f64> = (0..len(sr, 0.8))
        .map(|i| {
            let t = i as f64 / sr;
            let env: f64 = bursts
                .iter()
                .enumerate()
                .map(|(k, &at)| {
                    if t < at {
                        0.0
                    } else {
                        let tau = if k + 1 == bursts.len() { 0.18 } else { 0.006 };
                        (-(t - at) / tau).exp()
                    }
                })
                .sum();
            bp.run(noise.next(), 1300.0, 1.4, sr).band * env
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.1);
    out
}

/// A taiko-like drum: the skin's pitch falls as it rings, with a second mode
/// above it and the slap of the stick.
fn tom(sr: f64, hz: f64, decay: f64, seed: u64) -> Vec<f64> {
    let (mut a, mut b) = (Osc::default(), Osc::default());
    let mut lp = Svf::default();
    let mut noise = Noise::new(seed);
    let mut out: Vec<f64> = (0..len(sr, 2.2))
        .map(|i| {
            let t = i as f64 / sr;
            let f = hz * (1.0 + 0.6 * (-t / 0.05).exp());
            let body = a.next(f, sr) * (-t / decay).exp() + 0.35 * b.next(1.52 * f, sr) * (-t / (0.5 * decay)).exp();
            let slap = lp.run(noise.next(), 1100.0, 0.8, sr).low * (-t / 0.025).exp();
            drive(body + 0.8 * slap, 2.0)
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.2);
    out
}

/// A crash or ride: bright noise and a cluster of inharmonic partials.
fn cymbal(sr: f64, secs: f64, decay: f64, seed: u64) -> Vec<f64> {
    let mut noise = Noise::new(seed);
    let (mut hp, mut bp) = (Svf::default(), Svf::default());
    let partials: Vec<(f64, f64)> = (0..24).map(|_| (400.0 * (22.0f64).powf(noise.unit()), noise.unit())).collect();
    let mut oscs: Vec<Osc> = partials.iter().map(|_| Osc { phase: noise.unit() }).collect();
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let t = i as f64 / sr;
            let n = noise.next();
            let hiss = hp.run(n, 4000.0, 0.7, sr).high + 0.5 * bp.run(n, 7000.0, 1.0, sr).band;
            let ring: f64 = oscs.iter_mut().zip(&partials).map(|(o, (f, a))| o.next(*f, sr) * a).sum::<f64>() / 8.0;
            let env = (-t / decay).exp() * (1.0 - (-t / 0.003).exp());
            (hiss + 0.4 * ring) * env
        })
        .collect();
    fade(&mut out, sr, 0.0, 0.3);
    out
}

/// A snare whose room is a dense burst of noise, cut off short.
fn gated_snare(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let (mut bp, mut room, mut dark) = (Svf::default(), Svf::default(), Svf::default());
    let mut noise = Noise::new(7);
    let gate = 0.26;
    let mut out: Vec<f64> = (0..len(sr, 0.45))
        .map(|i| {
            let t = i as f64 / sr;
            let n = noise.next();
            let body = osc.next(170.0 + 60.0 * (-t / 0.02).exp(), sr) * (-t / 0.06).exp();
            let wires = bp.run(n, 1900.0, 0.9, sr).band * (-t / 0.08).exp();
            let shut = if t < gate { 1.0 } else { (-(t - gate) / 0.012).exp() };
            let tail = room.run(n, 2500.0, 0.7, sr).low * 0.5 * (1.0 - (-t / 0.015).exp()) * (1.0 - 0.4 * t / gate) * shut;
            // far off, so the top is dulled
            dark.run(drive(0.8 * body + wires + tail, 1.4), 3200.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.02);
    out
}

/// The tabla's small drum struck at its rim: a ringing, nearly harmonic tone
/// (the black patch on its head tunes the overtones), with a finger's tap.
fn tabla_high(sr: f64) -> Vec<f64> {
    let f0 = 520.0;
    let modes = [(1.0, 1.0, 0.32), (2.0, 0.55, 0.22), (3.0, 0.35, 0.16), (4.0, 0.2, 0.1), (5.02, 0.12, 0.07)];
    let mut oscs: Vec<Osc> = modes.iter().map(|_| Osc::default()).collect();
    let mut bp = Svf::default();
    let mut noise = Noise::new(60);
    let mut out: Vec<f64> = (0..len(sr, 0.9))
        .map(|i| {
            let t = i as f64 / sr;
            let bend = 1.0 + 0.03 * (-t / 0.02).exp();
            let ring: f64 = oscs.iter_mut().zip(&modes).map(|(o, (r, a, tau))| a * o.next(f0 * r * bend, sr) * (-t / tau).exp()).sum();
            let tap = bp.run(noise.next(), 2400.0, 1.2, sr).band * (-t / 0.006).exp();
            0.8 * ring + 1.5 * tap
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.1);
    out
}

/// The tabla's large drum: a deep, soft stroke whose pitch swoops up as the
/// heel of the hand slides across the head.
fn tabla_low(sr: f64) -> Vec<f64> {
    let mut osc = Osc::default();
    let mut lp = Svf::default();
    let mut noise = Noise::new(61);
    let mut out: Vec<f64> = (0..len(sr, 1.0))
        .map(|i| {
            let t = i as f64 / sr;
            let hz = 92.0 + 46.0 * (1.0 - (-t / 0.12).exp());
            let body = (osc.next(hz, sr) + 0.25 * (2.0 * TAU * osc.phase).sin()) * (-t / 0.3).exp() * (1.0 - (-t / 0.003).exp());
            let thump = lp.run(noise.next(), 400.0, 0.7, sr).low * (-t / 0.015).exp();
            drive(body + 0.6 * thump, 1.2)
        })
        .collect();
    fade(&mut out, sr, 0.001, 0.15);
    out
}

/// A wood block: two hollow modes, gone almost at once.
fn wood(sr: f64) -> Vec<f64> {
    let (mut a, mut b) = (Osc::default(), Osc::default());
    let mut hp = Svf::default();
    let mut noise = Noise::new(76);
    let mut out: Vec<f64> = (0..len(sr, 0.2))
        .map(|i| {
            let t = i as f64 / sr;
            let tone = a.next(1350.0, sr) * (-t / 0.045).exp() + 0.5 * b.next(2620.0, sr) * (-t / 0.02).exp();
            let click = hp.run(noise.next(), 3000.0, 0.7, sr).high * (-t / 0.002).exp();
            tone + 0.7 * click
        })
        .collect();
    fade(&mut out, sr, 0.0003, 0.03);
    out
}

/// A shaker: a short swish of fine beads, high and soft.
fn shaker(sr: f64) -> Vec<f64> {
    let (mut hp, mut lp) = (Svf::default(), Svf::default());
    let mut noise = Noise::new(82);
    let mut out: Vec<f64> = (0..len(sr, 0.18))
        .map(|i| {
            let t = i as f64 / sr;
            let env = (t / 0.012).min(1.0) * (-t / 0.045).exp();
            // the beads: noise in grains rather than a smooth hiss
            let grain = if noise.unit() < 0.35 { 1.0 } else { 0.3 };
            lp.run(hp.run(noise.next() * grain, 5000.0, 0.7, sr).high, 10_000.0, 0.7, sr).low * env
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.03);
    out
}

// ------------------------------------------------------------------ effects

/// A seamless loop of `secs` from a sound that never repeats: the last
/// `cross` seconds of it are faded into its start.
fn crossfaded(sr: f64, secs: f64, cross: f64, mut make: impl FnMut(f64) -> f64) -> (Vec<f64>, (usize, usize)) {
    let (n, x) = (len(sr, secs), len(sr, cross));
    let raw: Vec<f64> = (0..n + x).map(|i| make(i as f64 / sr)).collect();
    let mut out: Vec<f64> = raw[..n].to_vec();
    for (i, v) in out.iter_mut().take(x).enumerate() {
        // equal power, for uncorrelated noise
        let w = (i as f64 / x as f64 * PI / 2.0).sin();
        *v = *v * w + raw[n + i] * (1.0 - w * w).sqrt();
    }
    let guard: Vec<f64> = out[..8].to_vec();
    out.extend(guard);
    (out, (0, n))
}

/// Rain on a city: a hiss of drops, single drops pattering close by, and the
/// low roar of it on roofs.
fn rain(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let mut noise = Noise::new(41);
    let (mut hiss_hp, mut hiss_lp, mut roar, mut drop_bp) = (Svf::default(), Svf::default(), Svf::default(), Svf::default());
    let mut drop = (0.0f64, 3000.0f64);
    crossfaded(sr, 6.0, 1.0, |_| {
        let n = noise.next();
        let hiss = hiss_lp.run(hiss_hp.run(n, 500.0, 0.7, sr).high, 7000.0, 0.7, sr).low;
        let low = roar.run(n, 250.0, 0.7, sr).low;
        // a new drop now and then, each a tiny ping of filtered noise
        if noise.unit() < 400.0 / sr {
            drop = (0.4 + 0.6 * noise.unit(), 1500.0 + 6000.0 * noise.unit());
        }
        drop.0 *= 1.0 - 1.0 / (0.004 * sr);
        let ping = drop_bp.run(n, drop.1, 6.0, sr).band * drop.0;
        0.35 * hiss + 0.9 * low + 1.2 * ping
    })
}

/// Far-off thunder: a soft crack, then rolling rumbles dying away.
fn thunder(sr: f64) -> Vec<f64> {
    let mut noise = Noise::new(42);
    let (mut crack, mut rumble, mut body) = (Svf::default(), Svf::default(), Svf::default());
    let rolls: Vec<(f64, f64)> = (0..5).map(|k| (0.3 + k as f64 * 0.9 + 0.6 * noise.unit(), 0.4 + 0.6 * noise.unit())).collect();
    let mut out: Vec<f64> = (0..len(sr, 9.0))
        .map(|i| {
            let t = i as f64 / sr;
            let n = noise.next();
            let roll: f64 = rolls
                .iter()
                .map(|(at, a)| if t < *at { 0.0 } else { a * (-(t - at) / 1.2).exp() * (1.0 - (-(t - at) / 0.15).exp()) })
                .sum();
            let low = rumble.run(n, 90.0 + 60.0 * (-t / 2.0).exp(), 0.8, sr).low;
            let mid = body.run(n, 400.0, 0.7, sr).low * (-t / 0.8).exp();
            let snap = crack.run(n, 1800.0, 0.7, sr).low * (-((t - 0.25).max(0.0)) / 0.08).exp() * if t > 0.25 { 1.0 } else { 0.0 };
            2.5 * low * roll + 0.6 * mid * roll + 0.25 * snap
        })
        .collect();
    fade(&mut out, sr, 0.02, 1.0);
    out
}

/// Machinery in the distance: mains hum and its harmonics over a low rumble
/// of air.
fn hum(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let mut noise = Noise::new(43);
    let mut air = Svf::default();
    // a whole number of cycles of 50 Hz in the loop, so the hum loops cleanly
    let secs = 4.0;
    crossfaded(sr, secs, 1.0, |t| {
        let ph = TAU * 50.0 * (t % secs);
        let mains: f64 = (1..=10).map(|k| if k % 2 == 1 { 1.0 } else { 0.4 } / k as f64 * (k as f64 * ph).sin()).sum();
        let wobble = 1.0 + 0.15 * (TAU * 0.25 * t).sin();
        0.25 * mains * wobble + air.run(noise.next(), 180.0, 1.5, sr).band * 2.0
    })
}

/// A neon sign: a bright 120 Hz buzz that flickers now and then.
fn neon(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 4.0;
    let mut noise = Noise::new(44);
    let dips: Vec<(f64, f64)> = (0..3).map(|_| (0.5 + 3.0 * noise.unit(), 0.3 + 0.6 * noise.unit())).collect();
    let mut bp = Svf::default();
    crossfaded(sr, secs, 0.4, |t| {
        let ph = TAU * 120.0 * t;
        let buzz: f64 = (1..=40).map(|k| (k as f64 * ph).sin() / k as f64).sum();
        let flicker: f64 = dips.iter().map(|(at, d)| d * (-((t - at) / 0.03).powi(2)).exp()).sum();
        bp.run(buzz, 2800.0, 0.8, sr).band * (1.0 - flicker.min(0.95))
    })
}

/// Distant metal: a slow, bowed swell of inharmonic partials, muffled by distance.
fn metal(sr: f64) -> Vec<f64> {
    let partials = [(1.0, 1.0), (2.76, 0.5), (5.4, 0.25), (8.93, 0.12), (1.49, 0.4)];
    let mut oscs: Vec<Osc> = partials.iter().map(|_| Osc::default()).collect();
    let mut noise = Noise::new(45);
    let (mut scrape, mut lp) = (Svf::default(), Svf::default());
    let mut out: Vec<f64> = (0..len(sr, 8.0))
        .map(|i| {
            let t = i as f64 / sr;
            let swell = (1.0 - (-t / 1.2).exp()) * (-t / 2.8).exp();
            let ring: f64 =
                oscs.iter_mut().zip(&partials).map(|(o, (r, a))| o.next(180.0 * r * (1.0 + 0.002 * (t * 0.7).sin()), sr) * a).sum();
            let grit = scrape.run(noise.next(), 1400.0, 3.0, sr).band * (0.5 + 0.5 * (TAU * 0.6 * t).sin());
            lp.run((ring + 0.8 * grit) * swell, 1800.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.01, 1.0);
    out
}

/// A slowly evolving analogue drone: detuned saws and one an octave down,
/// through a filter that opens and closes over sixteen seconds, swelling in
/// and dying away so overlapping notes blend.
fn analog_drone(sr: f64) -> Vec<f64> {
    let f0 = made_hz(fx::BOOM);
    let voices: [(f64, f64); 5] = [(-8.0, 1.0), (0.0, 0.8), (7.0, 1.0), (-1203.0, 0.9), (1198.0, 0.25)];
    let mut saws: Vec<Saw> = (0..voices.len()).map(|k| Saw { phase: k as f64 / 5.0 }).collect();
    let (mut f1, mut f2) = (Svf::default(), Svf::default());
    let secs = 16.0;
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let t = i as f64 / sr;
            let mut x = 0.0;
            for (k, (saw, (cents, amp))) in saws.iter_mut().zip(&voices).enumerate() {
                let drift = 1.0 + 0.0015 * (TAU * (0.07 + 0.03 * k as f64) * t + k as f64).sin();
                x += amp * saw.next(f0 * 2f64.powf(cents / 1200.0) * drift, sr);
            }
            let sweep = 0.5 - 0.5 * (TAU * t / secs).cos();
            let fc = 220.0 + 900.0 * sweep + 120.0 * (TAU * 0.21 * t).sin();
            let y = f2.run(f1.run(x / 3.0, fc, 1.3, sr).low, fc * 1.5, 0.7, sr).low;
            let env = (t / 4.0).min(1.0) * ((secs - t) / 5.0).min(1.0);
            drive(y * env, 1.5)
        })
        .collect();
    fade(&mut out, sr, 0.0, 0.05);
    out
}

/// A deep sine with a little warmth above it, looped. It is a whole number of
/// cycles long, so the loop is seamless; the rounding moves the pitch by a
/// tiny fraction of a cent.
fn drone(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let f0 = made_hz(fx::DRONE);
    let cycles = 24.0;
    let n = (cycles * sr / f0).round() as usize;
    let mut out: Vec<f64> = (0..n)
        .map(|i| {
            let ph = TAU * cycles * i as f64 / n as f64;
            ph.sin() + 0.2 * (2.0 * ph).sin() + 0.05 * (3.0 * ph).sin()
        })
        .collect();
    let guard: Vec<f64> = out[..8].to_vec();
    out.extend(guard);
    (out, (0, n))
}

/// An 808-style sub hit: a short drop into a long, gently driven sine.
fn boom(sr: f64) -> Vec<f64> {
    let f0 = made_hz(fx::DRONE);
    let mut osc = Osc::default();
    let mut out: Vec<f64> = (0..len(sr, 3.5))
        .map(|i| {
            let t = i as f64 / sr;
            let f = f0 * (1.0 + 1.3 * (-t / 0.022).exp());
            drive(osc.next(f, sr) * (-t / 0.95).exp(), 2.4)
        })
        .collect();
    fade(&mut out, sr, 0.001, 0.4);
    out
}

/// The trailer horn: a wall of detuned saws, with an octave below, through a
/// resonant filter that blares open and slowly closes, then driven hard.
fn braam(sr: f64) -> Vec<f64> {
    let f0 = made_hz(fx::BOOM);
    let voices: [(f64, f64); 6] = [(-9.0, 1.0), (-3.0, 1.0), (4.0, 1.0), (10.0, 1.0), (-1205.0, 0.8), (-1195.0, 0.8)];
    let mut saws: Vec<Saw> = (0..voices.len()).map(|k| Saw { phase: k as f64 / 7.0 }).collect();
    let mut sub = Osc::default();
    let (mut f1, mut f2) = (Svf::default(), Svf::default());
    let mut out: Vec<f64> = (0..len(sr, 5.5))
        .map(|i| {
            let t = i as f64 / sr;
            let scoop = 1.0 - 0.03 * (-t / 0.08).exp();
            let mut x = 0.0;
            for (saw, (cents, amp)) in saws.iter_mut().zip(&voices) {
                x += amp * saw.next(f0 * scoop * 2f64.powf(cents / 1200.0), sr);
            }
            x = x / 4.0 + 0.6 * sub.next(f0 / 2.0 * scoop, sr);
            let open = (1.0 - (-t / 0.05).exp()) * (0.3 + 0.7 * (-t / 0.8).exp());
            let fc = 180.0 + 3000.0 * open;
            let y = f2.run(f1.run(x, fc, 1.6, sr).low, fc * 1.2, 0.8, sr).low;
            let amp = (1.0 - (-t / 0.02).exp()) * (-t / 2.4).exp();
            drive(y * amp, 2.8)
        })
        .collect();
    fade(&mut out, sr, 0.0, 0.6);
    out
}

/// A rising sweep that peaks at its end: noise through a band-pass climbing
/// five octaves, and a tone climbing with it, trembling faster as it goes.
fn riser(sr: f64, secs: f64, seed: u64) -> Vec<f64> {
    let mut noise = Noise::new(seed);
    let mut bp = Svf::default();
    let (mut tone, mut trem) = (Osc::default(), Osc::default());
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let x = i as f64 / sr / secs;
            let swept = bp.run(noise.next(), 250.0 * 32f64.powf(x), 2.0 + 4.0 * x, sr).band;
            let flutter = 1.0 - 0.45 * x * (0.5 + 0.5 * trem.next(3.0 + 14.0 * x, sr));
            let rising = tone.next(110.0 * 16f64.powf(x), sr) * flutter;
            (swept + 0.25 * rising) * x.powf(2.2)
        })
        .collect();
    fade(&mut out, sr, 0.0, 0.015);
    out
}

/// Air rushing past: band-passed noise that sweeps up as it nears and down as
/// it goes.
fn whoosh(sr: f64) -> Vec<f64> {
    let secs = 2.2;
    let peak = WHOOSH_PEAK_SECS / secs;
    let mut noise = Noise::new(31);
    let mut bp = Svf::default();
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let x = i as f64 / sr / secs;
            let near = if x < peak { (x / peak).powf(2.0) } else { (-(x - peak) / 0.18).exp() };
            bp.run(noise.next(), 300.0 + 3500.0 * near, 1.5, sr).band * near
        })
        .collect();
    fade(&mut out, sr, 0.0, 0.05);
    out
}

/// The opposite of a riser: noise and a tone falling away.
fn downlifter(sr: f64) -> Vec<f64> {
    let secs = 3.0;
    let mut noise = Noise::new(32);
    let mut bp = Svf::default();
    let mut tone = Osc::default();
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let x = i as f64 / sr / secs;
            let swept = bp.run(noise.next(), 6000.0 * (-3.4 * x).exp(), 1.8, sr).band;
            (swept * (-2.5 * x).exp() + 0.3 * tone.next(300.0 * 2f64.powf(-3.0 * x), sr) * (-2.0 * x).exp())
                * (1.0 - (-x * secs / 0.01).exp())
        })
        .collect();
    fade(&mut out, sr, 0.0, 0.1);
    out
}

/// A cinematic hit: a sub drop, a burst of noise closing down, a metallic
/// shimmer and a long low rumble.
fn impact(sr: f64) -> Vec<f64> {
    let mut noise = Noise::new(33);
    let mut osc = Osc::default();
    let (mut burst, mut rumble, mut metal) = (Svf::default(), Svf::default(), Svf::default());
    let mut out: Vec<f64> = (0..len(sr, 6.0))
        .map(|i| {
            let t = i as f64 / sr;
            let n = noise.next();
            let sub = osc.next(38.0 * (1.0 + 2.0 * (-t / 0.03).exp()), sr) * (-t / 1.4).exp();
            let crack = burst.run(n, 150.0 + 4000.0 * (-t / 0.15).exp(), 0.8, sr).low * (-t / 0.25).exp();
            let shimmer = metal.run(n, 6000.0, 0.7, sr).high * 0.12 * (-t / 1.8).exp();
            let low = rumble.run(n, 120.0, 0.7, sr).low * 0.9 * (-t / 2.0).exp();
            drive(sub + 0.7 * crack + shimmer + low, 1.6)
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.8);
    out
}

/// A glassy granular texture: short, soft grains of the root, fifth, octave,
/// ninth and twelfth, scattered over ten seconds.
fn grains(sr: f64) -> Vec<f64> {
    let secs = 10.0;
    let f0 = made_hz(fx::BOOM + 12 * 2);
    let mut noise = Noise::new(34);
    let mut out = vec![0.0; len(sr, secs)];
    const STEPS: [f64; 7] = [0.0, 7.0, 12.0, 12.0, 14.0, 19.0, 24.0];
    for _ in 0..150 {
        let at = noise.unit() * (secs - 0.4);
        let dur = 0.08 + 0.3 * noise.unit();
        let step = STEPS[(noise.unit() * STEPS.len() as f64) as usize % STEPS.len()];
        let hz = f0 * 2f64.powf((step + 0.06 * noise.next()) / 12.0);
        let drift = 1.0 + 0.004 * noise.next();
        let amp = 0.3 + 0.7 * noise.unit();
        let phase = noise.unit();
        let (a, n) = (len(sr, at), len(sr, dur));
        for k in 0..n.min(out.len() - a) {
            let x = k as f64 / n as f64;
            let window = (PI * x).sin().powi(2);
            let t = k as f64 / sr;
            out[a + k] += amp * window * (TAU * (phase + hz * t * (1.0 + (drift - 1.0) * x))).sin();
        }
    }
    // fade in, hold, then thin away
    let n = out.len();
    for (i, v) in out.iter_mut().enumerate() {
        let t = i as f64 / sr;
        let env = (t / 2.5).min(1.0) * if t > 6.0 { 1.0 - (t - 6.0) / (secs - 6.0) } else { 1.0 };
        *v *= env.max(0.0);
        if i + 1 == n {
            *v = 0.0;
        }
    }
    out
}

/// A tuned kettledrum: the membrane's inharmonic modes, the lowest ringing
/// longest, settling onto pitch after the stroke, with a soft felt thump.
fn timpani(sr: f64) -> Vec<f64> {
    let f0 = made_hz(fx::BOOM);
    // (ratio to the pitch, level, decay in seconds)
    const MODES: [(f64, f64, f64); 6] =
        [(0.5, 0.25, 0.5), (1.0, 1.0, 2.4), (1.5, 0.5, 1.6), (1.98, 0.3, 1.1), (2.44, 0.16, 0.8), (2.98, 0.1, 0.6)];
    let mut oscs: Vec<Osc> = MODES.iter().map(|_| Osc::default()).collect();
    let mut lp = Svf::default();
    let mut noise = Noise::new(41);
    let mut out: Vec<f64> = (0..len(sr, 4.5))
        .map(|i| {
            let t = i as f64 / sr;
            let settle = 1.0 + 0.025 * (-t / 0.06).exp();
            let mut x = 0.0;
            for (osc, (ratio, amp, decay)) in oscs.iter_mut().zip(&MODES) {
                x += amp * osc.next(f0 * ratio * settle, sr) * (-t / decay).exp();
            }
            let thump = lp.run(noise.next(), 500.0, 0.7, sr).low * (-t / 0.03).exp();
            drive(x + 1.5 * thump, 1.4)
        })
        .collect();
    fade(&mut out, sr, 0.001, 0.8);
    out
}

// ------------------------------------------------------------------ the ship

/// A hull groaning under strain: low, inharmonic partials of a vast metal structure
/// sagging slowly flat, beating against each other, with creaks of stressed plate.
fn hull(sr: f64) -> Vec<f64> {
    let f0 = made_hz(fx::DRONE);
    // (ratio, level, how fast it beats)
    const PARTIALS: [(f64, f64, f64); 6] =
        [(1.0, 1.0, 0.13), (1.93, 0.7, 0.21), (2.87, 0.45, 0.17), (4.12, 0.3, 0.29), (5.63, 0.2, 0.23), (7.4, 0.12, 0.31)];
    let mut oscs: Vec<Osc> = PARTIALS.iter().map(|_| Osc::default()).collect();
    let mut noise = Noise::new(51);
    let (mut creak_bp, mut creak_bp2, mut lp) = (Svf::default(), Svf::default(), Svf::default());
    let creaks: Vec<(f64, f64, f64)> =
        (0..7).map(|_| (0.6 + 6.0 * noise.unit(), 280.0 + 700.0 * noise.unit(), 0.3 + 0.7 * noise.unit())).collect();
    let secs = 9.0;
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let t = i as f64 / sr;
            let swell = (1.0 - (-t / 1.8).exp()) * (-t / 3.6).exp();
            // sagging a little over a semitone flat as the strain grows
            let sag = 2f64.powf(-1.2 * (t / secs).powf(0.7) / 12.0);
            let ring: f64 = oscs
                .iter_mut()
                .zip(&PARTIALS)
                .map(|(o, (r, a, beat))| o.next(f0 * r * sag, sr) * a * (0.6 + 0.4 * (TAU * beat * t).sin()))
                .sum();
            let n = noise.next();
            let creak: f64 = creaks.iter().map(|(at, _, amp)| amp * (-((t - at) / 0.12).powi(2)).exp()).sum();
            let hz = creaks.iter().min_by(|a, b| (a.0 - t).abs().total_cmp(&(b.0 - t).abs())).map_or(500.0, |c| c.1);
            let grit = creak_bp2.run(creak_bp.run(n, hz, 9.0, sr).band, hz * 1.5, 6.0, sr).band * creak;
            lp.run(drive(ring * swell, 1.6) + 3.0 * grit * swell.sqrt(), 1100.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.01, 1.5);
    out
}

/// A pipe struck somewhere down a corridor: the partials of a free metal tube, long and
/// ringing, a clank of the strike, muffled a little by distance.
fn pipe(sr: f64) -> Vec<f64> {
    let f0 = made_hz(fx::BOOM) * 2.0;
    // (ratio, level, decay in seconds)
    const MODES: [(f64, f64, f64); 5] = [(1.0, 1.0, 3.8), (2.76, 0.6, 2.4), (5.40, 0.35, 1.4), (8.93, 0.2, 0.8), (13.34, 0.1, 0.4)];
    let mut oscs: Vec<Osc> = MODES.iter().map(|_| Osc::default()).collect();
    let mut noise = Noise::new(52);
    let (mut bp, mut lp) = (Svf::default(), Svf::default());
    let mut out: Vec<f64> = (0..len(sr, 6.0))
        .map(|i| {
            let t = i as f64 / sr;
            let mut x = 0.0;
            for (k, (osc, (ratio, amp, decay))) in oscs.iter_mut().zip(&MODES).enumerate() {
                // each mode wavers a little as the pipe swings
                let wobble = 1.0 + 0.0015 * (TAU * (1.3 + 0.4 * k as f64) * t).sin();
                x += amp * osc.next(f0 * ratio * wobble, sr) * (-t / decay).exp();
            }
            let clank = bp.run(noise.next(), 2400.0, 2.0, sr).band * (-t / 0.015).exp();
            lp.run(x + 1.2 * clank, 5000.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.0005, 1.2);
    out
}

/// A valve venting steam: a hiss that bursts out, flutters with the pressure and dies.
fn steam(sr: f64) -> Vec<f64> {
    let mut noise = Noise::new(53);
    let (mut hp, mut bp, mut lp) = (Svf::default(), Svf::default(), Svf::default());
    let secs = 4.0;
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let t = i as f64 / sr;
            let env = (1.0 - (-t / 0.06).exp()) * if t < 1.2 { 1.0 } else { (-(t - 1.2) / 0.8).exp() };
            let flutter = 1.0 + 0.25 * (TAU * 9.0 * t).sin() * (TAU * 0.7 * t).sin();
            let n = noise.next();
            let air = hp.run(n, 1800.0, 0.7, sr).high;
            let whistle = bp.run(n, 5200.0 - 900.0 * (t / secs), 4.0, sr).band;
            lp.run((air + 0.6 * whistle) * env * flutter, 11000.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.002, 0.6);
    out
}

/// Ticking, a relay or a clock somewhere in the machinery: one tick (3.1 kHz) or tock
/// (2.3 kHz), a click of filtered noise and a brief metallic ring. The ambience plays one
/// on every beat, so it keeps the piece's tempo.
fn ticking(sr: f64, hz: f64) -> Vec<f64> {
    let n = len(sr, 0.06);
    let mut noise = Noise::new(54);
    let (mut bp, mut osc) = (Svf::default(), Osc::default());
    let mut out: Vec<f64> = (0..n)
        .map(|j| {
            let t = j as f64 / sr;
            bp.run(noise.next(), hz, 5.0, sr).band * (-t / 0.006).exp() + 0.25 * osc.next(hz * 0.71, sr) * (-t / 0.01).exp()
        })
        .collect();
    fade(&mut out, sr, 0.0005, 0.01);
    out
}

/// Tape hiss: soft, bright noise with a little low rumble of the transport.
fn tape_hiss(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let mut noise = Noise::new(55);
    let (mut hp, mut lp, mut rumble) = (Svf::default(), Svf::default(), Svf::default());
    crossfaded(sr, 5.0, 1.0, |_| {
        let n = noise.next();
        let hiss = lp.run(hp.run(n, 2500.0, 0.6, sr).high, 12000.0, 0.7, sr).low;
        hiss + 0.3 * rumble.run(n, 90.0, 0.7, sr).low
    })
}

/// Heavy machinery deep in a ship: two great engines a little out of step, beating
/// slowly against each other, throbbing with each turn of the shaft, a knock at each
/// stroke, and a faint whine above. Every part repeats a whole number of times in the
/// loop, so it loops seamlessly without a crossfade.
fn engine(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 4.0;
    let n = len(sr, secs);
    // (Hz, level): whole numbers of cycles in four seconds
    const PARTS: [(f64, f64); 7] = [(41.0, 1.0), (41.5, 0.8), (82.0, 0.45), (123.25, 0.25), (164.0, 0.15), (205.25, 0.08), (246.0, 0.05)];
    // the shaft turns one and a half times a second: six strokes in the loop
    let throb_hz = 1.5;
    let mut noise = Noise::new(57);
    // one knock, laid at every stroke, so the loop repeats exactly
    let knock: Vec<f64> = {
        let mut bp = Svf::default();
        let mut v: Vec<f64> = (0..len(sr, 0.12))
            .map(|i| {
                let t = i as f64 / sr;
                bp.run(noise.next(), 180.0, 2.5, sr).band * (-t / 0.03).exp()
            })
            .collect();
        fade(&mut v, sr, 0.001, 0.02);
        v
    };
    let mut out: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / sr;
            let body: f64 = PARTS.iter().map(|(hz, a)| a * (TAU * hz * t).sin()).sum();
            // the stroke: a lopsided swell, quick to rise and slow to ebb
            let ph = (t * throb_hz).fract();
            let throb = 0.45 + 0.55 * if ph < 0.2 { (ph / 0.2 * PI / 2.0).sin() } else { (1.0 - (ph - 0.2) / 0.8).powf(1.6) };
            let whine = 0.03 * (TAU * 470.0 * t + 0.4 * (TAU * 0.25 * t).sin()).sin();
            drive(body * throb, 1.8) + whine
        })
        .collect();
    for k in 0..6 {
        let at = (k as f64 * sr / throb_hz).round() as usize % n;
        for (j, v) in knock.iter().enumerate() {
            out[(at + j) % n] += 1.4 * v;
        }
    }
    let guard: Vec<f64> = out[..8].to_vec();
    out.extend(guard);
    (out, (0, n))
}

/// A life-support pump: air drawn in with a rising hiss and a groan of the bellows, a
/// valve clanking shut, and the breath let out, falling away, then a short wait. One
/// cycle, silent at both ends, so it loops cleanly.
fn pump(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 3.6;
    let n = len(sr, secs);
    let mut noise = Noise::new(58);
    let (mut air, mut groan, mut clank, mut lp) = (Svf::default(), Svf::default(), Svf::default(), Svf::default());
    let mut bellows = Osc::default();
    let mut out: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / sr;
            let x = noise.next();
            // in (0-1.3 s), the valve (1.3 s), out (1.35-2.8 s), the wait
            let (inhale, exhale) = (
                if t < 1.3 { (t / 1.3).powf(1.5) * (1.0 - (-(1.3 - t) / 0.05).exp()) } else { 0.0 },
                if (1.35..2.8).contains(&t) { (1.0 - (-(t - 1.35) / 0.04).exp()) * (1.0 - (t - 1.35) / 1.45).powf(1.3) } else { 0.0 },
            );
            let hiss_hz = if t < 1.3 { 900.0 + 1600.0 * t / 1.3 } else { 2200.0 - 1200.0 * ((t - 1.35) / 1.45).min(1.0) };
            let hiss = air.run(x, hiss_hz, 1.2, sr).band * (inhale + 0.8 * exhale);
            let low = bellows.next(55.0 + 10.0 * inhale - 6.0 * exhale, sr) * 0.5 * (inhale + exhale);
            let g = groan.run(x, 140.0, 4.0, sr).band * (inhale + exhale) * 1.5;
            let c = if (1.3..1.6).contains(&t) { clank.run(x, 1300.0, 6.0, sr).band * (-(t - 1.3) / 0.025).exp() * 4.0 } else { 0.0 };
            lp.run(hiss + low + g + c, 5000.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.01, 0.3);
    let guard: Vec<f64> = out[..8].to_vec();
    out.extend(guard);
    (out, (0, n))
}

/// Metal dragged over metal: friction that sticks and slips, through the resonances of
/// the plates it grinds, drifting as it moves.
fn scrape(sr: f64) -> Vec<f64> {
    let mut noise = Noise::new(56);
    let mut res: Vec<Svf> = (0..3).map(|_| Svf::default()).collect();
    let mut lp = Svf::default();
    let base = [610.0, 1340.0, 2870.0];
    let secs = 5.0;
    let mut grip = 0.0f64;
    let mut out: Vec<f64> = (0..len(sr, secs))
        .map(|i| {
            let t = i as f64 / sr;
            // stick and slip: the grip jumps now and then and slides back
            if noise.unit() < 14.0 / sr {
                grip = 0.5 + 0.5 * noise.unit();
            }
            grip *= 1.0 - 1.0 / (0.09 * sr);
            let env = (1.0 - (-t / 0.4).exp()) * (-t / 2.2).exp();
            let n = noise.next();
            let drift = 1.0 + 0.06 * (TAU * 0.3 * t).sin();
            let ring: f64 = res.iter_mut().zip(base).map(|(f, hz)| f.run(n, hz * drift, 14.0, sr).band).sum();
            lp.run(ring * (0.3 + grip) * env, 4500.0, 0.7, sr).low
        })
        .collect();
    fade(&mut out, sr, 0.01, 0.8);
    out
}

/// Add `sound` into a loop of `out` at `at`, wrapping round its end, so the loop
/// repeats seamlessly whatever falls across it.
fn lay(out: &mut [f64], at: usize, sound: &[f64], gain: f64) {
    let n = out.len();
    for (j, v) in sound.iter().enumerate() {
        out[(at + j) % n] += gain * v;
    }
}

/// A loop of `n` samples, with the guard samples past its end for interpolation.
fn guarded(mut out: Vec<f64>) -> (Vec<f64>, (usize, usize)) {
    let n = out.len();
    let guard: Vec<f64> = out[..8].to_vec();
    out.extend(guard);
    (out, (0, n))
}

/// A radio far off between stations: band-limited static whose reception fades and
/// sputters, crackles of interference, and a heterodyne whistle drifting slowly
/// through it.
fn radio(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let mut noise = Noise::new(61);
    let (mut hp, mut lp, mut crack) = (Svf::default(), Svf::default(), Svf::default());
    let mut whistle = Osc::default();
    let mut pop = 0.0f64;
    let secs = 8.0;
    crossfaded(sr, secs, 1.5, |t| {
        let n = noise.next();
        let band = lp.run(hp.run(n, 350.0, 0.7, sr).high, 2800.0, 0.9, sr).low;
        // reception: two slow fades out of step, and a sputter now and then
        let fade = 0.55 + 0.25 * (TAU * 0.13 * t).sin() + 0.2 * (TAU * 0.31 * t + 1.0).sin();
        let sputter = 1.0 - 0.7 * (TAU * 11.0 * t).sin().max(0.0) * (TAU * 0.21 * t).sin().max(0.0);
        if noise.unit() < 9.0 / sr {
            pop = 0.5 + noise.unit();
        }
        pop *= 1.0 - 1.0 / (0.002 * sr);
        let crackle = crack.run(n, 1800.0, 2.0, sr).band * pop * 3.0;
        let hz = 1100.0 + 500.0 * (TAU * 0.07 * t).sin() + 30.0 * (TAU * 3.0 * t).sin();
        let tone = 0.05 * whistle.next(hz, sr) * (0.5 + 0.5 * (TAU * 0.09 * t).sin());
        band * fade * sputter + crackle + tone
    })
}

/// A worn record's surface: tiny ticks, now and then a louder pop, a faint hiss and the
/// thump of a warp once a turn (33 rpm: a turn in 1.8 s, four in the loop).
fn crackle(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 7.2;
    let n = len(sr, secs);
    let mut noise = Noise::new(62);
    let (mut hp, mut lp) = (Svf::default(), Svf::default());
    let mut out: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / sr;
            let hiss = lp.run(hp.run(noise.next(), 3000.0, 0.7, sr).high, 9000.0, 0.7, sr).low * 0.04;
            let warp = 0.05 * (TAU * t / 1.8).sin().powi(8) * (TAU * 30.0 * t).sin();
            hiss + warp
        })
        .collect();
    // the hiss's start and end don't meet: fade it across the seam
    let x = len(sr, 0.3);
    for k in 0..x {
        let w = k as f64 / x as f64;
        out[k] *= w;
        out[n - 1 - k] *= w;
    }
    let click = |noise: &mut Noise, hz: f64, decay: f64| -> Vec<f64> {
        let mut bp = Svf::default();
        (0..len(sr, decay * 6.0))
            .map(|j| {
                let t = j as f64 / sr;
                bp.run(noise.next(), hz, 1.2, sr).band * (-t / decay).exp()
            })
            .collect()
    };
    for _ in 0..(secs * 38.0) as usize {
        let at = (noise.unit() * n as f64) as usize;
        let hz = 2500.0 + 6000.0 * noise.unit();
        let c = click(&mut noise, hz, 0.0004);
        lay(&mut out, at, &c, 0.3 + 0.7 * noise.unit().powi(3));
    }
    for _ in 0..(secs * 1.5) as usize {
        let at = (noise.unit() * n as f64) as usize;
        let hz = 1200.0 + 1500.0 * noise.unit();
        let c = click(&mut noise, hz, 0.0015);
        lay(&mut out, at, &c, 2.0 + noise.unit());
    }
    guarded(out)
}

/// One bird's song, made at `hz`: kind 0 a run of falling chirps, 1 a warble, 2 a
/// two-note call, 3 a quick rising trill.
fn bird(sr: f64, kind: u32, hz: f64, noise: &mut Noise) -> Vec<f64> {
    let mut osc = Osc::default();
    let mut out = Vec::new();
    let mut tone = |out: &mut Vec<f64>, secs: f64, f0: f64, f1: f64, wobble: f64| {
        let m = len(sr, secs);
        for j in 0..m {
            let x = j as f64 / m as f64;
            let env = (x * std::f64::consts::PI).sin().powf(0.6);
            let f = f0 + (f1 - f0) * x + wobble * (TAU * 28.0 * j as f64 / sr).sin();
            out.push(osc.next(f, sr) * env);
        }
    };
    let gap = |out: &mut Vec<f64>, secs: f64| out.extend(std::iter::repeat_n(0.0, len(sr, secs)));
    match kind {
        0 => {
            for _ in 0..3 + (noise.unit() * 4.0) as usize {
                tone(&mut out, 0.045 + 0.03 * noise.unit(), hz * 1.25, hz * 0.8, 0.0);
                gap(&mut out, 0.06 + 0.05 * noise.unit());
            }
        }
        1 => tone(&mut out, 0.35 + 0.3 * noise.unit(), hz, hz * 1.1, hz * 0.08),
        2 => {
            tone(&mut out, 0.16, hz * 1.2, hz * 1.15, 0.0);
            gap(&mut out, 0.05);
            tone(&mut out, 0.22, hz * 0.95, hz * 0.85, 0.0);
        }
        _ => {
            for k in 0..8 {
                tone(&mut out, 0.025, hz * (0.9 + 0.04 * k as f64), hz * (1.0 + 0.04 * k as f64), 0.0);
                gap(&mut out, 0.018);
            }
        }
    }
    out
}

/// Birdsong in the trees: a handful of birds singing near and far, out of step, over a
/// soft breath of air.
fn birds(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 12.0;
    let mut noise = Noise::new(63);
    let mut air = Svf::default();
    let (mut out, _) = crossfaded(sr, secs, 1.0, |_| 0.0);
    out.truncate(len(sr, secs));
    let n = out.len();
    let mut breath = crossfaded(sr, secs, 1.0, |_| air.run(noise.next(), 600.0, 0.6, sr).low * 0.05).0;
    breath.truncate(n);
    for (o, b) in out.iter_mut().zip(&breath) {
        *o += b;
    }
    // each bird its own voice, singing a few times in the loop
    for b in 0..5u32 {
        let kind = b % 4;
        let hz = 2600.0 + 2400.0 * noise.unit();
        let near = 0.25 + 0.75 * noise.unit().powi(2);
        let times = 2 + (noise.unit() * 3.0) as usize;
        for _ in 0..times {
            let at = (noise.unit() * n as f64) as usize;
            let song = bird(sr, kind, hz * (0.97 + 0.06 * noise.unit()), &mut noise);
            lay(&mut out, at, &song, near);
        }
    }
    guarded(out)
}

/// A child's voice far off: a few syllables, each a vowel (its formants) sung on a
/// glide, quick and bright.
fn call(sr: f64, noise: &mut Noise) -> Vec<f64> {
    // a child's vowels: "ah", "oh", "eh", "ee", "oo" (formants in Hz)
    const VOWELS: [[f64; 3]; 5] =
        [[1000.0, 1700.0, 3200.0], [650.0, 1050.0, 3000.0], [650.0, 2400.0, 3300.0], [420.0, 3000.0, 3700.0], [450.0, 1000.0, 2900.0]];
    let laugh = noise.unit() < 0.3;
    let syllables = if laugh { 4 + (noise.unit() * 3.0) as usize } else { 1 + (noise.unit() * 3.0) as usize };
    let f0 = 290.0 + 160.0 * noise.unit();
    let mut saw = Saw::default();
    let mut f: [Svf; 3] = Default::default();
    let mut out = Vec::new();
    for k in 0..syllables {
        let v = if laugh { VOWELS[0] } else { VOWELS[(noise.unit() * 5.0) as usize % 5] };
        let secs = if laugh { 0.11 } else { 0.18 + 0.3 * noise.unit() };
        // a call rises and falls; a laugh falls a little each time
        let (p0, p1) = if laugh {
            (f0 * (1.25 - 0.05 * k as f64), f0 * (1.15 - 0.05 * k as f64))
        } else {
            (f0 * (0.9 + 0.3 * noise.unit()), f0 * (0.8 + 0.5 * noise.unit()))
        };
        let m = len(sr, secs);
        for j in 0..m {
            let x = j as f64 / m as f64;
            let env = (x * std::f64::consts::PI).sin().powf(0.5);
            let src = saw.next(p0 + (p1 - p0) * x, sr) + 0.15 * noise.next();
            let y: f64 = f.iter_mut().zip(v).zip([1.0, 0.6, 0.3]).map(|((s, hz), g)| s.run(src, hz, 6.0, sr).band * g).sum();
            out.push(y * env);
        }
        let rest = if laugh { 0.05 } else { 0.04 + 0.1 * noise.unit() };
        out.extend(std::iter::repeat_n(0.0, len(sr, rest)));
    }
    out
}

/// A playground across the field: a murmur of children at play, and now and then one
/// calling or laughing out over it, all muffled by the distance.
fn playground(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 10.0;
    let mut noise = Noise::new(64);
    let mut bands: [Svf; 3] = Default::default();
    // the murmur: voices too many and far to make out, chattering at the rate of speech
    let mut syll = [0.0f64; 3];
    let mut murmur = crossfaded(sr, secs, 1.5, |t| {
        let n = noise.next();
        let mut y = 0.0;
        for (k, (b, hz)) in bands.iter_mut().zip([700.0, 1300.0, 2600.0]).enumerate() {
            if noise.unit() < 5.0 / sr {
                syll[k] = 0.4 + 0.6 * noise.unit();
            }
            syll[k] *= 1.0 - 1.0 / (0.08 * sr);
            y += b.run(n, hz * (1.0 + 0.1 * (TAU * (0.3 + 0.1 * k as f64) * t).sin()), 3.0, sr).band * (0.2 + syll[k]);
        }
        y * 0.5
    })
    .0;
    let n = len(sr, secs);
    murmur.truncate(n);
    let mut out = murmur;
    for _ in 0..9 {
        let at = (noise.unit() * n as f64) as usize;
        let c = call(sr, &mut noise);
        lay(&mut out, at, &c, 0.25 + 0.6 * noise.unit());
    }
    // the distance: the top end gone, a little smear
    let mut lp = Svf::default();
    let mut lp2 = Svf::default();
    // (run it twice round so the filters have settled where the loop starts)
    for _ in 0..2 {
        for v in &out {
            let _ = lp2.run(lp.run(*v, 2600.0, 0.7, sr).low, 2600.0, 0.7, sr);
        }
    }
    let filtered: Vec<f64> = out.iter().map(|v| lp2.run(lp.run(*v, 2600.0, 0.7, sr).low, 2600.0, 0.7, sr).low).collect();
    guarded(filtered)
}

/// Crickets in the grass: each a chirp of three or four quick pulses of a high tone, again
/// and again at its own pace, some near and some far (duller and quieter), and a faint
/// breath of night air under them.
fn crickets(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let secs = 10.0;
    let n = len(sr, secs);
    let mut noise = Noise::new(65);
    let mut air = Svf::default();
    let mut out = crossfaded(sr, secs, 1.0, |_| air.run(noise.next(), 400.0, 0.6, sr).low * 0.03).0;
    out.truncate(n);
    for c in 0..7u32 {
        let hz = 3900.0 + 1400.0 * noise.unit();
        let near = 0.15 + 0.85 * noise.unit().powi(2);
        // pulses a chirp and how fast they come; chirps a second; how far off (duller)
        let pulses = 3 + (noise.unit() * 2.0) as usize;
        let pulse_secs = 1.0 / (24.0 + 14.0 * noise.unit());
        let every = 1.0 / (1.4 + 1.6 * noise.unit());
        let dull = 2500.0 + 6000.0 * near;
        let chirp: Vec<f64> = {
            let mut osc = Osc::default();
            let mut lp = Svf::default();
            let m = len(sr, pulse_secs * pulses as f64);
            (0..m)
                .map(|j| {
                    let t = j as f64 / sr;
                    let ph = (t / pulse_secs).fract();
                    // each pulse a quick rise and fall, a little apart from the next
                    let env = if ph < 0.6 { (ph / 0.6 * PI).sin().powi(2) } else { 0.0 };
                    lp.run(osc.next(hz * (1.0 + 0.01 * ph), sr) * env, dull, 0.7, sr).low
                })
                .collect()
        };
        // each cricket rests now and then, and starts wherever it likes in the loop
        let mut at = noise.unit() * every;
        let mut k = 0usize;
        while at < secs {
            if (k + c as usize) % 9 < 7 {
                lay(&mut out, len(sr, at), &chirp, near * (0.8 + 0.2 * noise.unit()));
            }
            at += every * (0.95 + 0.1 * noise.unit());
            k += 1;
        }
    }
    guarded(out)
}

/// A breeze through the trees: the air itself (low, soft noise) swelling in slow gusts,
/// and the leaves (a brighter band of noise, fluttering quickly) rustling with each gust.
fn breeze(sr: f64) -> (Vec<f64>, (usize, usize)) {
    let mut noise = Noise::new(66);
    let (mut low, mut leaf_hp, mut leaf_lp) = (Svf::default(), Svf::default(), Svf::default());
    let mut flutter = 0.0f64;
    crossfaded(sr, 14.0, 2.5, |t| {
        // gusts: slow sines out of step, never quite still
        let gust = (0.55 + 0.25 * (TAU * 0.071 * t).sin() + 0.2 * (TAU * 0.163 * t + 1.3).sin()).max(0.05);
        let n = noise.next();
        let air = low.run(n, 280.0 + 500.0 * gust, 0.9, sr).low * gust;
        // the leaves: a new flutter level every so often, eased towards
        if noise.unit() < 40.0 / sr {
            flutter = noise.unit();
        }
        let f = flutter * (1.0 - 1.0 / (0.03 * sr));
        flutter = f;
        let leaves = leaf_lp.run(leaf_hp.run(noise.next(), 2200.0, 0.7, sr).high, 6500.0, 0.7, sr).low;
        let rustle = leaves * gust.powi(3) * (0.3 + 0.7 * f) * 0.45;
        air + rustle
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_finite_and_ends_quietly() {
        for s in drums(44100.0).into_iter().chain(effects(44100.0)) {
            assert!(s.data.iter().all(|v| v.is_finite() && v.abs() <= 1.0), "{}", s.name);
            let peak = s.data.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            // (tape hiss is made faint on purpose, D36)
            assert!(peak > 0.03, "{} is silent", s.name);
            if s.looped.is_none() {
                assert!(s.data.last().unwrap().abs() < 1e-3, "{} ends with a click", s.name);
            }
            assert!((s.keys.0..=s.keys.1).contains(&s.root) || s.keys.0 == s.keys.1, "{}", s.name);
        }
    }

    #[test]
    fn the_drone_loops_seamlessly() {
        let fx = effects(48000.0);
        let d = fx.iter().find(|s| s.name == "Sub Drone").unwrap();
        let (a, b) = d.looped.unwrap();
        assert_eq!(d.data[b..b + 8], d.data[a..a + 8]);
        // its pitch: F#1 played on F#1
        assert_eq!(d.root, fx::DRONE + 6);
    }

    /// The ship's pitched sounds play their key's pitch class, and the held sounds loop
    /// cleanly.
    #[test]
    fn the_ships_sounds_are_tuned_and_loop() {
        let fx = effects(48000.0);
        for (name, base) in [("Hull Groan", fx::HULL), ("Pipe Clang", fx::PIPE)] {
            let s = fx.iter().find(|s| s.name == name).unwrap();
            assert_eq!((s.keys, s.root), ((base, base + 11), base + 6), "{name}");
            assert_eq!(base % 12, 0, "{name}");
        }
        for name in
            ["Tape Hiss", "Engine Throb", "Life Support", "Radio Static", "Vinyl Crackle", "Birdsong", "Playground", "Crickets", "Breeze"]
        {
            let s = fx.iter().find(|s| s.name == name).unwrap();
            let (a, b) = s.looped.unwrap();
            assert_eq!(s.data[b..b + 8], s.data[a..a + 8], "{name}");
        }
    }

    #[test]
    fn risers_end_at_their_peak() {
        let fx = effects(44100.0);
        for name in ["Riser", "Long Riser", "Reverse Cymbal"] {
            let s = fx.iter().find(|s| s.name == name).unwrap();
            let n = s.data.len();
            let rms = |a: usize, b: usize| (s.data[a..b].iter().map(|v| v * v).sum::<f32>() / (b - a) as f32).sqrt();
            let tenth = n / 10;
            assert!(rms(n - tenth, n) > 3.0 * rms(0, tenth), "{name} doesn't build");
        }
    }
}
