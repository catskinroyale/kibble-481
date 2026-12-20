//! kibble-481-cli: Kibble-481 without the window.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32};

use dd_gallery::doc::Document;
use dd_gallery::export::export_for;
use dd_gallery::resolve::{Editor, PhotoOrder};
use dd_gallery::slideshow::{Fit, Transition};
use dd_seq::fonts::{FontBank, soundfont_dir};

const USAGE: &str = "kibble-481-cli: Kibble-481 from the command line

  kibble-481-cli demo <out.kibble>                 write the hand-written scene, Rain on Neon
  kibble-481-cli compose <out.kibble> [--style nocturne|pursuit|blackout|momento|noir|overcity|derelict|homeward|return|chamber|orbit|nebula|vigil|cinder|filmstrip|strata|canopy|tarn|glassmere|quiet-hours|deep-field|sunreel|mistlight|haar|fogline] [--with <style>[,<style>]] [--seed <n>] [--bpm <n>] [--bars <n>] [--key <0-11>] [--remix <0-100>] [--controls <name=value,...>]
                                               compose a new piece (a random seed if none given);
                                               --with mashes up one or two more styles under it;
                                               --remix remixes it, slightly (1) to radically (100);
                                               --controls sets Fogline's: depth, warmth, drift, density,
                                               bright, tension, space, wetness, width, grain, organic
                                               (0 to 10, 0 the base), sections (1 to 8), contrast (0 to 10),
                                               arc (bloom, tide, descent, dawn, breathing)
  kibble-481-cli render <in.kibble|.mid> <out.wav> [--stem <track>]
                                               render the mix (24-bit, 48 kHz), or one track
  kibble-481-cli midi <in.kibble> <out.mid>        export a standard MIDI file
  kibble-481-cli import <in.mid> <out.kibble>      turn any MIDI file into a project
  kibble-481-cli resolve <in.kibble> <out-dir> [gallery options] [--stems]
  kibble-481-cli finalcut <in.kibble> <out-dir> [gallery options] [--stems]
                                               the soundtrack, an FCPXML timeline and the .kibble;
                                               for Resolve EDL markers, for Final Cut markers in the timeline
  kibble-481-cli video <in.kibble> <out.mp4|.mov> [gallery options]
                                               the photos over the soundtrack as a 1080p (or with
                                               --4k, 2160p; with --preview, a quick 480p to check the
                                               timing) H.264 video at the frame rate (needs ffmpeg); with
                                               --short, upright (9:16) for a YouTube short, each photo cut
                                               to its crop (set in Reorder images) or its middle; --original
                                               for the landscape video whatever the .kibble has
  kibble-481-cli patches                           list the synth's factory patches
  kibble-481-cli fonts                             list the loaded SoundFonts and their presets

Gallery options (else as the .kibble file has them):
  --photos <dir> [--by-date] [--fps 24|25|30|50|60] [--hold <secs>] [--bars-per-image <n>] [--with-chords]
  [--transition crossfade|black|cut|in|out|inout] [--fade <secs>] [--fade-in <secs>]
  [--fade-out <secs>] [--first-fade-in <secs>] [--stretch-final-fade] [--fit-track] [--4k | --preview]
  [--short | --original]

SoundFonts are read from $KIBBLE_SOUNDFONTS or the bundled soundfonts folder.";

fn fonts() -> FontBank {
    let mut f = FontBank::default();
    match soundfont_dir() {
        Some(d) => {
            for e in f.load_dir(&d) {
                eprintln!("warning: {e}");
            }
        }
        None => eprintln!("warning: no SoundFont folder found; SoundFont tracks will be silent"),
    }
    f
}

/// Open a project or MIDI file. A project's SoundFonts load from where it was saved
/// with them; a track whose font can't be found plays its style's sound (said on stderr).
fn open(path: &Path, fonts: &mut FontBank) -> Result<Document, String> {
    match path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()) {
        Some(e) if e == "mid" || e == "midi" => Ok(Document::new(dd_seq::midi_file::load(path, fonts)?)),
        _ => {
            let mut o = Document::open(path)?;
            for line in dd_gallery::doc::restore_fonts(&mut o.doc, &o.fonts, path.parent(), fonts) {
                eprintln!("warning: {line}");
            }
            Ok(o.doc)
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// The gallery's settings from the command line, over those in the document.
fn gallery_flags(args: &[String], doc: &mut Document) -> Result<(), String> {
    let g = &mut doc.gallery;
    if let Some(d) = flag(args, "--photos") {
        g.folder = Some(d.into());
    }
    if args.iter().any(|a| a == "--by-date") {
        g.order = PhotoOrder::Date;
    }
    if let Some(n) = flag(args, "--fps") {
        g.fps = n.parse().map_err(|_| "--fps takes a number")?;
        if !dd_gallery::resolve::FRAME_RATES.contains(&g.fps) {
            return Err("--fps takes 24, 25, 30, 50 or 60".into());
        }
    }
    if let Some(n) = flag(args, "--hold") {
        g.hold = n.parse().map_err(|_| "--hold takes seconds")?;
    }
    if let Some(n) = flag(args, "--bars-per-image") {
        g.image_bars = n.parse().map_err(|_| "--bars-per-image takes a whole number of bars")?;
        g.by_bars = true;
    }
    if args.iter().any(|a| a == "--with-chords") {
        (g.by_chords, g.by_bars, g.exact) = (true, false, false);
    }
    if let Some(n) = flag(args, "--transition") {
        g.transition = match n.to_ascii_lowercase().as_str() {
            "crossfade" => Transition::Crossfade,
            "black" => Transition::FadeToBlack,
            "cut" => Transition::Cut,
            "in" => Transition::FadeIn,
            "out" => Transition::FadeOut,
            "inout" => Transition::FadeInOut,
            _ => return Err("--transition takes crossfade, black, cut, in, out or inout".into()),
        };
    }
    let secs = |name: &str| -> Result<Option<f32>, String> {
        flag(args, name).map(|n| n.parse::<f32>().ok().filter(|v| *v >= 0.0).ok_or(format!("{name} takes seconds"))).transpose()
    };
    if let Some(v) = secs("--fade")? {
        g.fade = v;
    }
    if let Some(v) = secs("--fade-in")? {
        g.fade_in = v;
    }
    if let Some(v) = secs("--fade-out")? {
        g.fade_out = v;
    }
    if let Some(v) = secs("--first-fade-in")? {
        g.first_fade_in = v;
    }
    if args.iter().any(|a| a == "--4k") {
        g.video = dd_gallery::slideshow::VideoSize::Uhd;
    }
    if args.iter().any(|a| a == "--preview") {
        g.video = dd_gallery::slideshow::VideoSize::Preview;
    }
    if args.iter().any(|a| a == "--short") {
        g.format = dd_gallery::slideshow::Format::Short;
    }
    if args.iter().any(|a| a == "--original") {
        g.format = dd_gallery::slideshow::Format::Original;
    }
    if args.iter().any(|a| a == "--stretch-final-fade") {
        g.stretch_final_fade = true;
    }
    if args.iter().any(|a| a == "--fit-track") {
        // size the track to the photos
        let photos = g.photos()?;
        g.fit = Fit::TrackToImages;
        g.images = photos.len().max(1) as u32;
        let bars = doc.plan().bars();
        doc.project.length_bars = bars;
    }
    Ok(())
}

fn run(args: Vec<String>) -> Result<(), String> {
    let cmd = args.first().map(String::as_str).unwrap_or("");
    let arg = |i: usize| args.get(i).map(PathBuf::from).ok_or_else(|| USAGE.to_string());
    let (progress, cancel) = (AtomicU32::new(0), AtomicBool::new(false));
    match cmd {
        "demo" => {
            Document::new(dd_seq::demo::rain_on_neon()).save(&arg(1)?, &FontBank::default())?;
        }
        "compose" => {
            let entropy = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let mut r = dd_seq::compose::Recipe::random(entropy);
            if let Some(n) = flag(&args, "--seed") {
                r.seed = n.parse().map_err(|_| "--seed takes a number")?;
            }
            let style_named = |n: &str| {
                dd_seq::compose::Style::ALL
                    .iter()
                    .filter(|s| s.offered())
                    .find(|s| s.label().replace(' ', "-").eq_ignore_ascii_case(&n.trim().replace(' ', "-")))
                    .copied()
                    .ok_or("--style and --with take nocturne, pursuit, blackout, momento, noir, overcity, derelict, homeward, return, chamber, orbit, nebula, vigil, cinder, filmstrip, strata, canopy, tarn, glassmere, quiet-hours, deep-field, sunreel, mistlight, haar or fogline")
            };
            if let Some(n) = flag(&args, "--style") {
                r.style = style_named(&n)?;
                r.style.settle(&mut r);
            }
            // a mashup: one or two more styles, the --style one leading
            if let Some(n) = flag(&args, "--with") {
                let with: Vec<_> = n.split(',').map(style_named).collect::<Result<_, _>>()?;
                if with.len() > 2 {
                    return Err("--with takes one or two styles, separated by a comma".into());
                }
                r.with = [with.first().copied(), with.get(1).copied()];
            }
            if let Some(n) = flag(&args, "--key") {
                r.root = n.parse::<u8>().map_err(|_| "--key takes 0 (C) to 11 (B)")? % 12;
            }
            if let Some(n) = flag(&args, "--controls") {
                r.controls = dd_seq::fogline::Controls::parse(&n)?;
            }
            let bpm = flag(&args, "--bpm").map_or(Ok(r.style.tempo()), |n| n.parse::<f64>()).map_err(|_| "--bpm takes a number")?;
            let bars = flag(&args, "--bars")
                .map_or(Ok(r.style.bars().unwrap_or(24)), |n| n.parse::<u32>())
                .map_err(|_| "--bars takes a number")?;
            let mut p = dd_seq::compose::compose(&r, bpm, r.style.meter().unwrap_or((4, 4)), bars);
            // remixed by a percentage (D67), with the piece's seed
            if let Some(n) = flag(&args, "--remix") {
                let amount = n.trim_end_matches('%').parse::<f32>().map_err(|_| "--remix takes 0 to 100")?;
                let out = dd_seq::remix::remix(&mut p, (amount / 100.0).clamp(0.0, 1.0), r.seed);
                println!("Remixed {amount}%: {}", out.summary());
            }
            println!(
                "\"{}\": {}, seed {}, {}, {} bars at {} bpm, {} tracks",
                p.title,
                dd_seq::mashup::styles(&r).iter().map(|s| s.label()).collect::<Vec<_>>().join(" + "),
                r.seed,
                r.key_label(),
                p.bars(),
                p.bpm,
                p.tracks.len()
            );
            Document::new(p).save(&arg(1)?, &FontBank::default())?;
        }
        "render" => {
            let mut f = fonts();
            let doc = open(&arg(1)?, &mut f)?;
            let stem = match flag(&args, "--stem") {
                Some(s) => Some(
                    doc.project
                        .tracks
                        .iter()
                        .position(|t| t.name.eq_ignore_ascii_case(&s))
                        .or_else(|| s.parse::<usize>().ok().map(|n| n.saturating_sub(1)))
                        .ok_or(format!("No track {s}"))?,
                ),
                None => None,
            };
            let out = arg(2)?;
            dd_seq::render::render_wav(&doc.project, &f, stem, &out, &progress, &cancel)?;
            println!("{}", out.display());
        }
        "midi" => {
            let mut f = fonts();
            let doc = open(&arg(1)?, &mut f)?;
            dd_seq::midi_file::save(&doc.project, &arg(2)?).map_err(|e| e.to_string())?;
        }
        "import" => {
            let f = fonts();
            let p = dd_seq::midi_file::load(&arg(1)?, &f)?;
            println!("{} tracks, {} bars at {} bpm", p.tracks.len(), p.bars(), p.bpm);
            Document::new(p).save(&arg(2)?, &f)?;
        }
        "resolve" | "finalcut" => {
            let editor = if cmd == "finalcut" { Editor::FinalCut } else { Editor::Resolve };
            let mut f = fonts();
            let mut doc = open(&arg(1)?, &mut f)?;
            gallery_flags(&args, &mut doc)?;
            let plan = doc.plan();
            println!(
                "{} images, {:.1}–{:.1} s each, music {:.1} s ({} bars)",
                plan.images,
                plan.holds().0,
                plan.holds().1,
                plan.total,
                plan.bars()
            );
            let name = dd_gallery::export::version_name(&doc.project, std::time::SystemTime::now());
            let out = export_for(editor, &doc, &f, &arg(2)?, &name, args.iter().any(|a| a == "--stems"), &progress, &cancel)?;
            println!("{}", out.wav.display());
            if let Some(t) = &out.timeline {
                println!("{}", t.display());
            }
            if let Some(m) = &out.markers {
                println!("{}", m.display());
            }
            println!("{}", out.kibble.display());
            for s in &out.stems {
                println!("{}", s.display());
            }
        }
        "video" => {
            let mut f = fonts();
            let mut doc = open(&arg(1)?, &mut f)?;
            gallery_flags(&args, &mut doc)?;
            let out = arg(2)?;
            let made = dd_gallery::video::export_video(&doc, &f, &out, &progress, &cancel)?;
            println!(
                "{}: {}x{}, {} fps, {} frames ({:.3} s; soundtrack {:.3} s), {}",
                out.display(),
                made.dims.0,
                made.dims.1,
                made.fps,
                made.frames,
                made.secs,
                made.audio,
                doc.gallery.transition.label().to_lowercase()
            );
            for u in &made.unread {
                eprintln!("warning: couldn't read {u}; it shows as black");
            }
        }
        "patches" => {
            for p in dd_dsp::patch::factory() {
                println!("{:<12} {}", p.category.label(), p.name);
            }
        }
        "fonts" => {
            for font in fonts().fonts {
                println!("{}", font.name);
                for p in &font.presets {
                    println!("  {:>3}:{:<3} {}", p.bank, p.program, p.name);
                }
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
