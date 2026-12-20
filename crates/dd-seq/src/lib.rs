//! Kibble-481's sequencer: the project (tracks, notes, sections, mix), its timeline, the
//! engine that plays and mixes it live or offline, SoundFont instruments, recording,
//! and MIDI and WAV files.

pub mod ambience;
mod canopy;
mod chamber;
mod cinder;
pub mod city;
pub mod compose;
mod deep_field;
pub mod demo;
pub mod engine;
mod fill;
mod filmstrip;
pub mod fogline;
pub mod fonts;
mod glassmere;
mod homeward;
mod lumen;
mod mantra;
pub mod mashup;
pub mod midi_file;
mod mistlight;
mod nebula;
mod orbit;
pub mod pachinko;
pub mod palette;
pub mod project;
mod quiet_hours;
pub mod record;
pub mod remix;
pub mod render;
pub mod rng;
pub mod shape;
mod strata;
mod sunreel;
mod tarn;
pub mod timeline;
pub mod variety;
mod vigil;

#[cfg(test)]
mod tests;
