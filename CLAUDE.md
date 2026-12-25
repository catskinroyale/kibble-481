# Notes for Claude Code

Kibble-481 (formerly DDream; the crates keep the `dd-` names, `.ddream` files still open, D14): a neon-noir synthesiser + sequencer (Rust, egui). Read with `README.md` and the
decision log `docs/decisions.md` (record product and scope decisions there).

## Layout

| Path | What |
|---|---|
| `crates/dd-dsp` | `poly.rs` (16-voice two-layer synth: polyBLEP, ZDF SVF, envelopes at a 16-sample control rate), `patch.rs` (Patch + factory), `sampler.rs` (city kit player), `kit.rs`/`reverb.rs` (copied from midigen), `effects.rs` (echo, ensemble, worn tape, analogue `Warmth` D71, soft clip, the track cut filter and compressor, D60), `fx.rs` (effect types copied from midigen). Trait `Instrument`. |
| `crates/dd-seq` | `project.rs` (Project/Track/Note/Ctrl/Source/Strip, PPQ 960), `timeline.rs` (events + chase), `engine.rs` (transport, mixer, metronome; `Cmd`; `Shared` atomics; per-track note routes through `pachinko.rs` D32), `shape.rs` (track density/complexity, D31; scale-aware stages, `vary`, D36), `ambience.rs` (beds of ambience: `Track::ambience`, `adopt` splits City FX tracks, D36; `fit`: every bed the whole piece, D58), `fonts.rs` (rustysynth instruments, `soundfont_dir`), `record.rs` (Take, quantise), `midi_file.rs`, `render.rs` (48 kHz/24-bit WAV), `demo.rs` (Rain on Neon), `compose.rs` (the composer; styles Nocturne/Pursuit/Blackout/Momento/Noir/Overcity/Derelict/Homeward/Return/Chamber/Orbit/Nebula/Vigil/Cinder/Filmstrip/Strata/Lumen/Mantra/Canopy/Tarn/Glassmere/Quiet Hours/Deep Field/Sunreel/Mistlight/Haar/Fogline, D17, D18, D19, D21, D23, D24 (`homeward.rs`), D25 (`chamber.rs`), D26 (`orbit.rs`, 15/8: `Style::meter`), D27 (`nebula.rs`, synth only; `Style::settle` applies a style's key and mode) and D28 (`vigil.rs`: Overcity's notes re-voiced, `Style::base`; `fill.rs` writes added tracks a style doesn't) and D29 (`cinder.rs`, `filmstrip.rs`; worn tape `Fx::tape`; they share `nebula::envelopes`) and D30 (`strata.rs`, `lumen.rs`, `mantra.rs`: drone scores; `strata::Chord`, `DRONE_SOUNDS`) and D35 (`canopy.rs`, `tarn.rs`: pastoral scores, `Mode::Lydian`; `canopy::PASTORAL_SOUNDS`, `wobble`, `phrases`) and D44 (`glassmere.rs`, `quiet_hours.rs`: soft piano and drone) and D46 (`deep_field.rs`: ten minutes of space drone; `Style::bars`); `sunreel.rs` (golden, swung, `Mode::Major`, D50); `mistlight.rs` (fog at dawn, beatless and loop-friendly, D61; its variation Haar, sea fog, a `Mist` each, D63); `fogline.rs` (Fogline, a foundation shaped by its own controls in the recipe, `Recipe::controls`, `Dial`, `Arc`, D70); `mashup.rs` (two or three styles as one piece, `Recipe::with`, D47; `draw_turns`); `remix.rs` (the piece remixed by an amount, D67); `variety.rs` (the third dial, changing the notes themselves, `Track::variety`/`variant`, D66; `shape::shape_track` applies all three); parts Intro/Neon/Swell/Night shift/Fade; sections and added tracks D22). Tracks' bar volumes are `Track::levels` (D16) |
| `crates/dd-gallery` | `slideshow.rs`/`resolve.rs` (from midigen; the FCPXML timeline for Final Cut Pro or Resolve, `Editor`, D64), `shots.rs` (each photo's frames and fades, shared by the FCPXML and video, D33); images with the chords (`phrase_choices`, `Grid::of`, D37), `doc.rs` (`.kibble` = a zip of project, gallery, SoundFont paths and MIDI, D57; `restore_fonts`), `export.rs` (the gallery export, `export_for`, with a `.kibble` beside it, D64; no CSV or MIDI unless asked, `save_cues`, D71), `video.rs` (HD video via an installed ffmpeg, D33; shorts, 9:16, `Format`, `Crop`, D72) |
| `apps/dd-desktop` | `app.rs` (state, engine sync, transport, files, undo, the export timer `Job::timing`), `roll.rs` (ambience rows per bed, D71), `panels.rs`, `sound.rs` (the live `signal_flow`, D71), `mixer_ui.rs`, `live.rs` (MIDI in via midir, QWERTY), `audio.rs` (cpal), `widgets.rs` (dials, lamps for states, `push_button` for actions, D74; `within`, the drawer kept on screen, D75), `reorder.rs` (the pane reordering the gallery's photos, two rows: the timeline and those left out, D34, D69; Short mode's crops, `crop_ui`, D72), `menu.rs` (the macOS menu bar, muda, D42, D43), `prefs.rs` (Preferences, D42), `guide.rs` (the Guide: the README in the app, D43), `about.rs` + `assets/licences.json` (from `tools/gen_licenses.py`), `update.rs`, `opened.rs` (files opened from the Finder or Explorer: the Apple event, the argument, Windows file types, D65) |
| `apps/dd-cli` | `kibble-481-cli` |
| `packaging/`, `tools/` | the icons (`make_icons.swift` draws them, `make_icons.sh` makes the `.ico` files; results committed, D65), `bundle_macos.sh` (the .app, its document types), `bundle_windows.sh`, `gen_licenses.py` |

## Commands

```sh
source ~/.cargo/env
cargo fmt && cargo clippy --release --all-targets -- -D warnings
cargo test --release --workspace
KIBBLE_SCREENSHOT=/path/w.bmp KIBBLE_SCREENSHOT_SHOW=mixer,effects cargo run --release -p dd-desktop
./target/release/kibble-481-cli resolve x.kibble out/ --photos dir   # end-to-end export check (or finalcut)
ffmpeg -i out.wav -af ebur128=peak=true -f null -                 # loudness (demo ≈ -15 LUFS)
```

## Rules

- After changing dependencies run `./tools/gen_licenses.py` (a test checks the About list against `Cargo.lock`).
- Noir has no City track: no rain, weather or literal sound effects (D18).
- Licences: only bundle SoundFonts whose licence allows redistribution and commercial music
  (D4). Note provenance at the top of any file copied from another repo (D2).
- No film, character, composer or trademark names in patches, presets or branding (D3).
- The engine renders both live and offline: keep `render` deterministic and allocation-free
  in steady state; never block the audio thread (commands only via `Cmd`).
- Keep the demo mix between about -16 and -13 LUFS with peaks under 0.95 (a test checks peaks).
- egui 0.37: `ui.scope_id()`, `Id::unique`, `egui::Panel::{top,left,right,bottom}`.
