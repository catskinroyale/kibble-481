//! The audio output: the engine runs inside cpal's callback and takes commands
//! through a channel. Adapted from Ambient MIDI Generator's player (MIT).
//!
//! A running output keeps a Mac from sleeping (Core Audio holds a sleep assertion while
//! any stream runs), so after `IDLE_SECS` of silence with the transport stopped the
//! stream is paused, and any command starts it again (D41); the Sleep priority preference
//! turns this off (D42).

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use dd_seq::engine::{Cmd, Engine, Shared};

/// Seconds of silence, stopped, before the output pauses.
pub const IDLE_SECS: f64 = 10.0;

/// When the output was last heard or asked for something, and whether it's wanted again.
pub struct Idle {
    start: Instant,
    last: AtomicU64,
    wake: AtomicBool,
}

impl Idle {
    fn new() -> Arc<Idle> {
        Arc::new(Idle { start: Instant::now(), last: AtomicU64::new(0), wake: AtomicBool::new(false) })
    }

    fn touch(&self) {
        self.last.store(self.start.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }

    fn quiet_for(&self) -> f64 {
        self.start.elapsed().as_secs_f64() - self.last.load(Ordering::Relaxed) as f64 * 1e-9
    }
}

/// Commands to the engine from any thread: each one wakes the output if it's paused
/// (the window's next frame starts it).
#[derive(Clone)]
pub struct Tx {
    tx: Sender<Cmd>,
    idle: Arc<Idle>,
}

impl Tx {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
        self.idle.touch();
        self.idle.wake.store(true, Ordering::Relaxed);
    }
}

pub struct Audio {
    tx: Tx,
    pub shared: Arc<Shared>,
    pub sample_rate: u32,
    stream: cpal::Stream,
    paused: Cell<bool>,
}

struct State {
    engine: Engine,
    rx: Receiver<Cmd>,
    shared: Arc<Shared>,
    idle: Arc<Idle>,
    left: Vec<f32>,
    right: Vec<f32>,
}

impl State {
    fn fill<T: Copy>(&mut self, data: &mut [T], channels: usize, conv: impl Fn(f32) -> T) {
        while let Ok(cmd) = self.rx.try_recv() {
            self.engine.handle(cmd);
        }
        let frames = data.len() / channels.max(1);
        self.shared.set_latency(frames as f64 / self.engine.sample_rate() as f64);
        if self.left.len() < frames {
            self.left.resize(frames, 0.0);
            self.right.resize(frames, 0.0);
        }
        let (l, r) = (&mut self.left[..frames], &mut self.right[..frames]);
        self.engine.render(l, r);
        // heard: playing, or anything above silence (a tail, a held note, a bed)
        if self.shared.is_playing() || l.iter().chain(r.iter()).any(|x| x.abs() > 1e-5) {
            self.idle.touch();
        }
        for (i, frame) in data.chunks_mut(channels.max(1)).enumerate() {
            for (c, s) in frame.iter_mut().enumerate() {
                *s = conv(if c % 2 == 0 { l[i] } else { r[i] });
            }
        }
    }
}

impl Audio {
    pub fn start() -> Result<Audio, String> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("No audio output device found")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let sample_rate = config.sample_rate;
        let channels = config.channels as usize;
        let (tx, rx) = channel::<Cmd>();
        let shared = Shared::new();
        let idle = Idle::new();
        idle.touch();
        let mut state = State {
            engine: Engine::new(sample_rate, shared.clone()),
            rx,
            shared: shared.clone(),
            idle: idle.clone(),
            left: vec![0.0; 4096],
            right: vec![0.0; 4096],
        };
        let err_fn = |e| eprintln!("audio stream error: {e}");
        let stream = match format {
            cpal::SampleFormat::F32 => device.build_output_stream(
                config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| state.fill(data, channels, |x| x),
                err_fn,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                config,
                move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                    state.fill(data, channels, |x| (x.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                },
                err_fn,
                None,
            ),
            other => return Err(format!("Unsupported output sample format {other:?}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio { tx: Tx { tx, idle }, shared, sample_rate, stream, paused: Cell::new(false) })
    }

    pub fn send(&self, cmd: Cmd) {
        self.tx.send(cmd);
        // wakes it; whether it may pause again is the next frame's to say
        self.tick(true);
    }

    pub fn sender(&self) -> Tx {
        self.tx.clone()
    }

    /// Each frame: start the output if something wants it, pause it once it has been
    /// silent and stopped for `IDLE_SECS` (only if `may_pause`: the Sleep priority
    /// preference). Returns when to look again while it runs.
    pub fn tick(&self, may_pause: bool) -> Option<Duration> {
        use cpal::traits::StreamTrait;
        let idle = &self.tx.idle;
        let wanted = idle.wake.swap(false, Ordering::Relaxed) || !may_pause;
        if wanted && self.paused.get() && self.stream.play().is_ok() {
            self.paused.set(false);
        }
        if self.paused.get() {
            return None;
        }
        let quiet = idle.quiet_for();
        if !may_pause {
            return None;
        }
        if !self.shared.is_playing() && quiet >= IDLE_SECS && self.stream.pause().is_ok() {
            self.paused.set(true);
            return None;
        }
        Some(Duration::from_secs_f64((IDLE_SECS - quiet).max(0.0) + 0.1))
    }
}
