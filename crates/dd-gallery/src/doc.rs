//! The `.kibble` document (D57): a zip archive holding everything needed to open the
//! piece again as it was saved:
//!
//! - `kibble.json`: the format, the app that wrote it, and the gallery's folder relative
//!   to the archive (for when the two travel together);
//! - `project.json`: the piece: its tracks, notes, instruments, mix, sections and recipe;
//! - `gallery.json`: the gallery: its photo folder, its order and timing;
//! - `soundfonts.json`: the SoundFonts the tracks play, where they were (and where
//!   relative to the archive), so they load as the piece opens;
//! - `score.mid`: the score as a standard MIDI file, for other software.
//!
//! Files saved before 0.15.5 are one JSON document; they open as before, as do `.ddream`
//! files. A zip opens on macOS, Windows and Linux alike.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use dd_seq::fonts::FontBank;
use dd_seq::project::{Project, Source};
use serde::{Deserialize, Serialize};

use crate::slideshow::{Accents, Fit, Grid, Plan, Slideshow};

pub const EXTENSION: &str = "kibble";
/// Projects saved before the rename; they open as before.
pub const OLD_EXTENSION: &str = "ddream";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    pub app: String,
    pub project: Project,
    pub gallery: Slideshow,
}

impl Default for Document {
    fn default() -> Self {
        Document { app: format!("kibble-481 {}", env!("CARGO_PKG_VERSION")), project: Project::default(), gallery: Slideshow::default() }
    }
}

/// The archive's format, in `kibble.json`.
pub const FORMAT: u32 = 2;

/// Where a SoundFont the piece plays was when it was saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FontRef {
    /// Its file name, which the tracks refer to it by.
    pub name: String,
    /// Where it was.
    pub path: Option<PathBuf>,
    /// Where it was relative to the archive's folder, if it was inside it.
    pub relative: Option<PathBuf>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Manifest {
    format: u32,
    app: String,
    /// The gallery's folder relative to the archive's, if it was inside it.
    gallery_relative: Option<PathBuf>,
}

/// A document as opened, with what it needs from the disk.
#[derive(Clone, Debug)]
pub struct Opened {
    pub doc: Document,
    /// The SoundFonts its tracks play, where they were saved from.
    pub fonts: Vec<FontRef>,
}

/// `path` relative to `dir`, if it is inside it, written with `/` between its parts so a
/// file saved on a Mac finds it on Windows and the other way round (both read `/`).
fn inside(path: &Path, dir: Option<&Path>) -> Option<PathBuf> {
    let rel = path.strip_prefix(dir?).ok()?;
    Some(PathBuf::from(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")))
}

impl Document {
    pub fn new(project: Project) -> Self {
        Document { project, ..Document::default() }
    }

    /// Save as a `.kibble` archive (written beside it first, then moved into place, so a
    /// failed save never leaves half a file). `fonts` says where its SoundFonts are.
    pub fn save(&self, path: &Path, fonts: &FontBank) -> Result<(), String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let dir = path.parent().filter(|d| !d.as_os_str().is_empty());
        let mut used: Vec<FontRef> = Vec::new();
        for t in &self.project.tracks {
            if let Source::SoundFont { font, .. } = &t.source
                && !used.iter().any(|f| &f.name == font)
            {
                let p = fonts.get(font).and_then(|f| f.path.clone());
                let relative = p.as_deref().and_then(|p| inside(p, dir));
                used.push(FontRef { name: font.clone(), path: p, relative });
            }
        }
        let manifest = Manifest {
            format: FORMAT,
            app: format!("kibble-481 {}", env!("CARGO_PKG_VERSION")),
            gallery_relative: self.gallery.folder.as_deref().and_then(|f| inside(f, dir)),
        };
        let json = |v: &dyn erased::Json| v.pretty().map_err(|e| err(&e));
        let midi = dd_seq::midi_file::to_bytes(&self.project).map_err(|e| err(&e))?;
        let entries: [(&str, Vec<u8>); 5] = [
            ("kibble.json", json(&manifest)?),
            ("project.json", json(&self.project)?),
            ("gallery.json", json(&self.gallery)?),
            ("soundfonts.json", json(&used)?),
            ("score.mid", midi),
        ];
        let tmp = path.with_extension("kibble-saving");
        let write = || -> Result<(), String> {
            let file = std::fs::File::create(&tmp).map_err(|e| err(&e))?;
            let mut z = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for (name, bytes) in &entries {
                z.start_file(*name, opts).map_err(|e| err(&e))?;
                z.write_all(bytes).map_err(|e| err(&e))?;
            }
            z.finish().map_err(|e| err(&e))?;
            std::fs::rename(&tmp, path).map_err(|e| err(&e))
        };
        let r = write();
        if r.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        r
    }

    /// Open a `.kibble` (or `.ddream`) file.
    pub fn load(path: &Path) -> Result<Document, String> {
        Self::open(path).map(|o| o.doc)
    }

    /// Open a `.kibble` archive, or a document saved as one JSON file before it, with
    /// where its SoundFonts were. The gallery's folder, if it isn't where it was but is
    /// where it was relative to the archive, is found there.
    pub fn open(path: &Path) -> Result<Opened, String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let bytes = std::fs::read(path).map_err(|e| err(&e))?;
        let dir = path.parent().filter(|d| !d.as_os_str().is_empty());
        let mut opened = if bytes.starts_with(b"PK\x03\x04") {
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| err(&e))?;
            let mut read = |name: &str| -> Result<Option<String>, String> {
                match z.by_name(name) {
                    Ok(mut f) => {
                        let mut s = String::new();
                        f.read_to_string(&mut s).map_err(|e| err(&e))?;
                        Ok(Some(s))
                    }
                    Err(zip::result::ZipError::FileNotFound) => Ok(None),
                    Err(e) => Err(err(&e)),
                }
            };
            let manifest: Manifest = match read("kibble.json")? {
                Some(s) => serde_json::from_str(&s).map_err(|e| err(&e))?,
                None => return Err(err(&"not a Kibble-481 file (no kibble.json inside)")),
            };
            if manifest.format > FORMAT {
                return Err(err(&format!("made by a newer Kibble-481 ({}): update to open it", manifest.app)));
            }
            let project =
                serde_json::from_str(&read("project.json")?.ok_or_else(|| err(&"no project.json inside"))?).map_err(|e| err(&e))?;
            let gallery = match read("gallery.json")? {
                Some(s) => serde_json::from_str(&s).map_err(|e| err(&e))?,
                None => Slideshow::default(),
            };
            let fonts = match read("soundfonts.json")? {
                Some(s) => serde_json::from_str(&s).map_err(|e| err(&e))?,
                None => Vec::new(),
            };
            let mut doc = Document { app: manifest.app, project, gallery };
            if let (Some(rel), Some(dir)) = (&manifest.gallery_relative, dir)
                && !doc.gallery.folder.as_deref().is_some_and(Path::is_dir)
                && dir.join(rel).is_dir()
            {
                doc.gallery.folder = Some(dir.join(rel));
            }
            Opened { doc, fonts }
        } else {
            let s = String::from_utf8(bytes).map_err(|e| err(&e))?;
            let doc: Document = serde_json::from_str(&s).map_err(|e| err(&e))?;
            Opened { doc, fonts: Vec::new() }
        };
        // (field sounds saved on City tracks open as beds of ambience, D36)
        dd_seq::ambience::adopt_opened(&mut opened.doc.project);
        Ok(opened)
    }

    /// Where the gallery's images fall in the music as it stands.
    pub fn plan(&self) -> Plan {
        plan(&self.project, &self.gallery, None)
    }

    /// The plan for this many photos: no more images than there are photos.
    pub fn plan_for(&self, photos: usize) -> Plan {
        plan(&self.project, &self.gallery, Some(photos))
    }
}

/// Serialising any of the archive's parts as pretty JSON.
mod erased {
    pub trait Json {
        fn pretty(&self) -> Result<Vec<u8>, serde_json::Error>;
    }
    impl<T: serde::Serialize> Json for T {
        fn pretty(&self) -> Result<Vec<u8>, serde_json::Error> {
            serde_json::to_vec_pretty(self)
        }
    }
}

/// Load the SoundFonts an opened document's tracks play that aren't loaded yet, from
/// where they were saved (or there relative to the archive's folder `dir`). Then any
/// track whose SoundFont still isn't loaded plays the sound its style gives that part
/// (or its role's usual sound), at the level that sound sits at. Returns a line for each
/// font that couldn't be found and each track that changed, to show the person.
pub fn restore_fonts(doc: &mut Document, wanted: &[FontRef], dir: Option<&Path>, fonts: &mut FontBank) -> Vec<String> {
    let mut said = Vec::new();
    for f in wanted {
        if fonts.get(&f.name).is_some() {
            continue;
        }
        let places = [f.path.clone(), f.relative.as_ref().and_then(|r| dir.map(|d| d.join(r)))];
        let found = places.into_iter().flatten().find(|p| p.is_file() && fonts.add(p).is_ok());
        if found.is_none() {
            let at = f.path.as_ref().map(|p| format!(" (it was at {})", p.display())).unwrap_or_default();
            said.push(format!("The SoundFont {} isn't available{at}.", f.name));
        }
    }
    for (track, from, to) in dd_seq::palette::fall_back(&mut doc.project, fonts) {
        said.push(format!("{track}: {from} isn't available, so it plays {to}."));
    }
    said
}

/// The gallery's plan for a project: the images the score as it stands holds (exactly
/// `hold` seconds each, or on bar lines, moved onto the music's accents if asked), no
/// more than there are photos when that's known.
pub fn plan(p: &Project, g: &Slideshow, photos: Option<usize>) -> Plan {
    let grid = Grid::of(p);
    // (older documents may ask to size the track; the calculator does that now)
    let g = Slideshow { fit: Fit::ImagesToTrack, ..g.clone() };
    let plan = Plan::for_track(&g, grid, p.music_secs());
    let follow = g.follow_music && !g.exact && !g.even_bars();
    match photos {
        // the score holds them all: as many images as photos, the accents only moving
        // where each change falls (else following the music could hold fewer than the
        // calculator promised)
        Some(n) if n > 0 && follow && plan.images >= n as u32 => {
            let g = Slideshow { fit: Fit::TrackToImages, ..g };
            plan.limit(n as u32).follow(&g, &Accents::of(p))
        }
        Some(n) if n > 0 => if follow { plan.follow(&g, &Accents::of(p)) } else { plan }.limit(n as u32),
        _ if follow => plan.follow(&g, &Accents::of(p)),
        _ => plan,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slideshow::Calc;
    use dd_seq::compose::{Recipe, compose};

    /// With the chords, on composed pieces in every style and at several tempos, each
    /// image starts on a chord change (or halfway through a chord), never three bars
    /// into four; in square phrases, every 2, 4 or 8 bars.
    #[test]
    fn images_change_with_the_chords() {
        use dd_seq::compose::{Style, chord_bars_at};
        for (k, style) in Style::ALL.into_iter().enumerate() {
            for bpm in [48.0, 66.0, 90.0, 124.0] {
                for square in [false, true] {
                    let r = Recipe { style, square, ..Recipe::random(k as u64) };
                    let p = compose(&r, bpm, style.meter_from((4, 4)), 32);
                    let cb = chord_bars_at(&p, p.bpm);
                    if square {
                        assert!(cb.is_power_of_two(), "{} at {bpm}: {cb} bars a chord", style.label());
                    }
                    let g = Slideshow { hold: 12.0, ..Slideshow::default() };
                    let plan = plan(&p, &g, None);
                    let grid = Grid::of(&p);
                    let n = crate::slideshow::phrase_bars(&g, &grid);
                    for t in plan.starts() {
                        let bar = (t / grid.bar()).round() as u32;
                        assert_eq!(bar % n.min(cb), 0, "{} at {bpm}: image at bar {bar}, {cb} bars a chord", style.label());
                    }
                }
            }
        }
    }

    /// A `.kibble` is a zip of the piece, the gallery, its SoundFonts and a MIDI file, and
    /// opens as it was saved; a document saved as JSON before it still opens.
    #[test]
    fn a_kibble_is_an_archive_that_opens_as_saved() {
        let dir = std::env::temp_dir().join(format!("kibble-archive-{}", std::process::id()));
        let photos = dir.join("photos");
        std::fs::create_dir_all(&photos).unwrap();
        let mut doc = Document::new(compose(&Recipe::random(11), 70.0, (4, 4), 16));
        doc.gallery.folder = Some(photos.clone());
        doc.gallery.hold = 7.5;
        doc.project.tracks[0].strip.gain_db = -9.5;
        // a short, with a crop set by hand
        doc.gallery.format = crate::slideshow::Format::Short;
        doc.gallery.crops.insert("a.jpg".into(), crate::slideshow::Crop { x: 0.1, y: 0.0, w: 0.3164, h: 1.0 });
        let path = dir.join("piece.kibble");
        doc.save(&path, &FontBank::default()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"PK"));
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        for name in ["kibble.json", "project.json", "gallery.json", "soundfonts.json", "score.mid"] {
            assert!(z.by_name(name).is_ok(), "{name}");
        }
        let o = Document::open(&path).unwrap();
        assert_eq!(o.doc.project, doc.project);
        assert_eq!(o.doc.gallery, doc.gallery);
        assert!(!o.fonts.is_empty(), "the fonts its tracks play are listed");
        assert!(!path.with_extension("kibble-saving").exists());
        // the old form: one JSON document
        let old = dir.join("old.kibble");
        std::fs::write(&old, serde_json::to_string(&doc).unwrap()).unwrap();
        assert_eq!(Document::load(&old).unwrap().project, doc.project);
        // the folder moved with the archive: found where it is relative to it
        let moved = std::env::temp_dir().join(format!("kibble-archive-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&moved);
        std::fs::rename(&dir, &moved).unwrap();
        let o = Document::open(&moved.join("piece.kibble")).unwrap();
        assert_eq!(o.doc.gallery.folder, Some(moved.join("photos")));
        let _ = std::fs::remove_dir_all(&moved);
    }

    /// Every setting of a synth track's patch, both layers and the voice, is kept in the
    /// `.kibble`, as are the effects (warmth among them): an edited patch opens as it was.
    #[test]
    fn a_kibble_keeps_every_synth_setting() {
        use dd_dsp::patch::{LfoShape, Patch};
        use dd_seq::project::Source;
        let dir = std::env::temp_dir().join(format!("kibble-synth-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut doc = Document::new(compose(&Recipe::random(5), 70.0, (4, 4), 8));
        let mut p = Patch {
            name: "Edited".into(),
            mono: true,
            glide: 0.31,
            sag: -37.0,
            sag_time: 1.7,
            bend_range: 7.0,
            drift: 4.5,
            spread: 0.23,
            ring: 0.41,
            gain_db: -3.5,
            ..Patch::default()
        };
        p.lfo_shape = LfoShape::ALL[LfoShape::ALL.len() - 1];
        (p.lfo_rate, p.lfo_delay, p.vibrato, p.lfo_to_filter, p.tremolo, p.wheel_vibrato) = (3.3, 0.7, 12.0, 0.9, 0.2, 55.0);
        (p.touch_filter, p.touch_vibrato, p.touch_bend) = (1.1, 21.0, -40.0);
        for (k, l) in p.layers.iter_mut().enumerate() {
            let f = k as f32 + 1.0;
            l.on = true;
            (l.level, l.octave, l.detune, l.pan) = (0.61 / f, -1 + k as i8, 7.5 * f, -0.3 * f);
            (l.saw, l.pulse, l.width, l.pwm, l.sine, l.noise) = (0.2 * f, 0.33, 0.27, 0.15, 0.44, 0.05 * f);
            (l.fm_ratio, l.fm_depth, l.fm_decay, l.drive) = (3.5, 0.3, 1.25, 0.12);
            (l.hpf, l.hpf_res, l.lpf, l.lpf_res, l.env_amount, l.key_track) = (88.0, 0.2, 2345.0, 0.37, 2.2, 0.6);
            (l.filter_env.attack, l.filter_env.decay, l.filter_env.sustain, l.filter_env.release) = (0.02, 0.9, 0.4, 1.6);
            (l.amp_env.attack, l.amp_env.decay, l.amp_env.sustain, l.amp_env.release) = (0.3, 0.5, 0.8, 2.4);
            (l.vel_to_filter, l.vel_to_amp) = (1.3, 0.55);
        }
        doc.project.tracks[0].source = Source::Synth(p.clone());
        doc.project.fx.warmth_on = true;
        doc.project.fx.warmth = 0.72;
        let path = dir.join("synth.kibble");
        doc.save(&path, &FontBank::default()).unwrap();
        let o = Document::open(&path).unwrap();
        assert_eq!(o.doc.project.tracks[0].source, Source::Synth(p));
        assert_eq!(o.doc.project.fx, doc.project.fx);
        assert_eq!(o.doc.project, doc.project);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A SoundFont saved beside the archive loads as it opens; one that's gone leaves its
    /// track on the style's sound for its part, and says so.
    #[test]
    fn its_soundfonts_load_or_fall_back() {
        let bundled = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../soundfonts");
        let dir = std::env::temp_dir().join(format!("kibble-fonts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let custom = dir.join("My-Custom.sf2");
        std::fs::copy(bundled.join("FreePats-SynthBrass2.sf2"), &custom).unwrap();
        let mut fonts = FontBank::default();
        fonts.load_dir(&bundled);
        fonts.add(&custom).unwrap();
        let mut doc = Document::new(compose(&Recipe::random(12), 70.0, (4, 4), 16));
        let i = doc.project.tracks.iter().position(|t| !t.ambience && dd_seq::palette::Role::of(t).is_some()).unwrap();
        let styled = doc.project.tracks[i].source.clone();
        doc.project.tracks[i].source = Source::SoundFont { font: "My-Custom.sf2".into(), bank: 0, program: 0, name: "Custom Brass".into() };
        let path = dir.join("piece.kibble");
        doc.save(&path, &fonts).unwrap();
        // opened where the font isn't loaded yet: it loads, nothing changes
        let mut fresh = FontBank::default();
        fresh.load_dir(&bundled);
        let mut o = Document::open(&path).unwrap();
        assert!(restore_fonts(&mut o.doc, &o.fonts, Some(&dir), &mut fresh).is_empty());
        assert!(fresh.get("My-Custom.sf2").is_some());
        assert_eq!(o.doc.project, doc.project);
        // the font gone: the track plays the style's sound, and the person is told
        std::fs::remove_file(&custom).unwrap();
        let mut fresh = FontBank::default();
        fresh.load_dir(&bundled);
        let mut o = Document::open(&path).unwrap();
        let said = restore_fonts(&mut o.doc, &o.fonts, Some(&dir), &mut fresh);
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(said[0].contains("My-Custom.sf2") && said[1].contains("Custom Brass"), "{said:?}");
        assert!(dd_seq::palette::same_sound(&o.doc.project.tracks[i].source, &styled));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Set to the calculator's length, the score holds every photo, following the music
    /// or not.
    #[test]
    fn the_calculators_length_holds_every_photo() {
        for (seed, photos, hold, follow) in [(1u64, 30u32, 12.0f32, true), (2, 30, 12.0, false), (3, 12, 8.0, true), (4, 50, 6.0, true)] {
            let g = Slideshow { hold, follow_music: follow, ..Slideshow::default() };
            let r = Recipe::random(seed);
            let p = compose(&r, 66.0, (4, 4), 24);
            let grid = Grid::new(p.bpm, p.meter);
            let c = Calc::new(&g, grid, p.music_secs(), photos);
            let p = compose(&r, 66.0, (4, 4), c.needed_bars);
            let plan = plan(&p, &g, Some(photos as usize));
            assert_eq!(plan.images, photos, "seed {seed}, {photos} photos, follow {follow}");
            assert!(plan.starts.windows(2).all(|w| w[1] > w[0]));
            assert!(plan.end <= p.music_secs() + 1e-6);
        }
    }
}
