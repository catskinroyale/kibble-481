//! Roles and their alternatives: for each kind of part (brass, pad, bass…) the sounds
//! that can play it, synth patches and SoundFont presets alike. The composer chooses
//! from these, and the Sound tab offers them to swap in one click. Each carries a trim,
//! measured so that swapping keeps the part at about the same loudness.

use dd_dsp::patch::{Category, by_name};
use dd_dsp::sampler::KitKind;
use serde::{Deserialize, Serialize};

use crate::demo::{GM_FONT, SAX_FONT};
use crate::project::{Source, Track};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    Brass,
    Pad,
    Strings,
    Lead,
    Answer,
    Bass,
    Bells,
    Pluck,
    Keys,
    Drone,
    City,
    Drums,
}

impl Role {
    pub const ALL: [Role; 12] = [
        Role::Brass,
        Role::Pad,
        Role::Strings,
        Role::Lead,
        Role::Answer,
        Role::Bass,
        Role::Bells,
        Role::Pluck,
        Role::Keys,
        Role::Drone,
        Role::City,
        Role::Drums,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Role::Brass => "Brass",
            Role::Pad => "Pad",
            Role::Strings => "Strings",
            Role::Lead => "Lead",
            Role::Answer => "Answer",
            Role::Bass => "Bass",
            Role::Bells => "Bells",
            Role::Pluck => "Pluck",
            Role::Keys => "Keys",
            Role::Drone => "Drone",
            Role::City => "City",
            Role::Drums => "Drums",
        }
    }

    /// The role of a track: its own, or a guess from its name or sound.
    pub fn of(t: &Track) -> Option<Role> {
        if let Some(r) = t.role {
            return Some(r);
        }
        let name = t.name.to_lowercase();
        if let Some(r) = Role::ALL.iter().find(|r| name.contains(&r.label().to_lowercase())) {
            return Some(*r);
        }
        match &t.source {
            Source::Kit(KitKind::CityFx) => Some(Role::City),
            Source::Kit(KitKind::Drums) => Some(Role::Drums),
            Source::Synth(p) => match p.category {
                Category::Brass => Some(Role::Brass),
                Category::Pad | Category::Atmosphere => Some(Role::Pad),
                Category::Strings => Some(Role::Strings),
                Category::Lead => Some(Role::Lead),
                Category::Keys => Some(Role::Keys),
                Category::Bells => Some(Role::Bells),
                Category::Pluck => Some(Role::Pluck),
                Category::Bass => Some(Role::Bass),
                Category::Drone => Some(Role::Drone),
                Category::Init => None,
            },
            Source::SoundFont { .. } => alternatives_all().into_iter().find(|(_, a)| a.source == t.source).map(|(r, _)| r),
        }
    }
}

/// One sound that can play a role.
#[derive(Clone, Debug, PartialEq)]
pub struct Alt {
    pub label: &'static str,
    pub source: Source,
    /// dB to add to the track's fader so it sits like the role's first sound.
    pub trim_db: f32,
    /// In the app's own SoundFonts (not one fetched by tools/fetch_soundfonts.sh).
    pub bundled: bool,
}

fn synth(label: &'static str, trim_db: f32) -> Alt {
    Alt { label, source: Source::Synth(by_name(label)), trim_db, bundled: true }
}

fn gm(label: &'static str, program: u8, trim_db: f32) -> Alt {
    Alt { label, source: Source::SoundFont { font: GM_FONT.into(), bank: 0, program, name: label.into() }, trim_db, bundled: true }
}

fn font(label: &'static str, file: &str, trim_db: f32, bundled: bool) -> Alt {
    Alt { label, source: Source::SoundFont { font: file.into(), bank: 0, program: 0, name: label.into() }, trim_db, bundled }
}

/// A preset of a bundled font by bank and program.
fn preset(label: &'static str, file: &str, bank: u16, program: u8, trim_db: f32) -> Alt {
    Alt { label, source: Source::SoundFont { font: file.into(), bank, program, name: label.into() }, trim_db, bundled: true }
}

/// The app's own synthesised font (pads made by the Ambient MIDI Generator).
const AMBIENT_FONT: &str = "Ambient-Electronic.sf2";

/// The sounds that can play a role, the usual choice first.
pub fn alternatives(role: Role) -> Vec<Alt> {
    match role {
        Role::Brass => vec![
            synth("Neon Brass", 0.0),
            synth("Skyline Swell", -1.5),
            synth("Velvet Horns", 3.5),
            synth("Tidal Brass", -1.5),
            synth("Dark Stab", 6.0),
            synth("Chrome Fanfare", -0.1),
            synth("Ember Horns", 1.0),
            font("Synth Brass (FreePats)", "FreePats-SynthBrass1.sf2", -8.0, true),
            font("FM Brass (FreePats)", "FreePats-SynthBrass2.sf2", -11.0, true),
            gm("Brass Section", 61, 1.5),
            gm("French Horns", 60, 1.0),
            gm("Trombone", 57, -0.2),
            synth("Hollow Stab", 0.9),
        ],
        Role::Pad => vec![
            synth("Rain Pad", 0.0),
            synth("Orbital Haze", 5.0),
            synth("Vox Haze", 5.0),
            synth("Neon Mist", -0.5),
            synth("Cathedral Sweep", 3.5),
            synth("Night Choir", 1.0),
            font("Sweep Pad (FreePats)", "FreePats-SweepPad.sf2", -5.5, true),
            font("New Age (FreePats)", "FreePats-NewAge.sf2", -6.0, true),
            gm("Warm Pad", 89, 0.5),
            gm("Halo Pad", 94, 3.0),
            font("Synth Choir (FreePats)", "FreePats-SynthPadChoir.sf2", -4.0, false),
            gm("Soundtrack", 97, -2.4),
            gm("Metal Pad", 93, 4.7),
            gm("Space Voice", 91, 4.1),
            font("Synth Strings (FreePats)", "FreePats-SynthStrings1.sf2", -3.6, true),
            synth("Solar Wind", 7.9),
            synth("Ashen Pad", 2.0),
            gm("Voice Oohs", 53, 0.7),
            synth("Breath Choir", 6.9),
            synth("Amber Pad", 3.3),
            synth("Tape Flute Pad", 4.1),
            synth("Dark Glass Pad", 9.4),
            preset("Warm Analog Pad", AMBIENT_FONT, 0, 88, -0.6),
            preset("Airy Choir", AMBIENT_FONT, 0, 91, 0.8),
            preset("Glass Pad", AMBIENT_FONT, 0, 89, 1.3),
            preset("Orchestra Pad", GM_FONT, 8, 48, 2.4),
        ],
        Role::Strings => vec![
            synth("Memory Strings", 0.0),
            synth("Low Cloud Strings", 0.5),
            synth("Silk Strings", 2.3),
            gm("Strings", 48, -1.5),
            gm("Slow Strings", 49, -1.5),
            gm("Synth Strings", 50, -2.0),
            gm("Cello", 42, -6.0),
            gm("Tremolo Strings", 44, 0.4),
            gm("Viola", 41, 1.0),
            gm("Violin", 40, -4.6),
            synth("String Machine", 2.5),
            synth("Tape Strings", 4.5),
            synth("Dawn Strings", 3.9),
            preset("Synth Strings 3", GM_FONT, 8, 50, -2.4),
        ],
        Role::Lead => vec![
            synth("Smoky Lead", 0.0),
            font("Tenor Sax (FreePats)", SAX_FONT, -7.0, true),
            synth("Ribbon Lead", 3.5),
            synth("Glass Lead", 0.5),
            synth("Wide Saw Lead", 3.5),
            synth("Lonely Horn", 1.6),
            gm("Alto Sax", 65, 3.0),
            gm("Shakuhachi", 77, 1.0),
            gm("Flute", 73, -2.5),
            gm("Cor Anglais", 69, -0.3),
            gm("Solo Oboe", 68, -1.8),
            gm("Bassoon", 70, -0.1),
            gm("Clarinet", 71, 0.4),
            gm("French Horn", 60, 1.3),
            synth("Starlight Lead", 2.2),
            synth("Tape Flutes", 1.2),
            synth("Wobble Lead", -0.1),
        ],
        Role::Answer => vec![
            font("Tenor Sax (FreePats)", SAX_FONT, -6.0, true),
            gm("Shakuhachi", 77, 1.5),
            gm("Choir", 52, 3.0),
            gm("Koto", 107, 6.0),
            gm("Pan Flute", 75, -1.5),
            gm("Oboe", 68, -1.0),
            synth("Glass Lead", 1.5),
            synth("Lonely Horn", 2.4),
            gm("Muted Trumpet", 59, 9.7),
            gm("Baritone Sax", 67, 2.3),
        ],
        Role::Bass => vec![
            synth("Sub Pulse Bass", 0.0),
            synth("Undercity Bass", 3.0),
            synth("Rubber Bass", 3.0),
            synth("Pure Sub", -0.5),
            synth("Night Drive Bass", 1.5),
            synth("Brass Bass", -2.5),
            gm("Synth Bass", 38, -2.5),
            gm("Fretless", 35, -5.5),
            gm("Upright Bass", 32, -2.0),
            gm("Contrabass", 43, -1.0),
            gm("Finger Bass", 33, -2.0),
            synth("Round Pulse Bass", 6.1),
        ],
        Role::Bells => vec![
            synth("Night Bells", 0.0),
            synth("Glass Chimes", 4.0),
            synth("Celesta Glow", 2.5),
            synth("Music Box", 3.0),
            synth("Rain Vibes", 2.5),
            synth("Ring Bells", 1.3),
            gm("Celesta", 8, 0.5),
            gm("Glockenspiel", 9, 4.5),
            gm("Vibraphone", 11, 4.0),
            gm("Tubular Bells", 14, 2.0),
            font("Tubular Bells (FreePats)", "FreePats-TubularBells.sf2", -4.0, false),
            synth("Far Signal", -1.3),
        ],
        Role::Pluck => vec![
            gm("Koto", 107, 0.0),
            synth("Lantern Pluck", 0.0),
            synth("Rain Harp", 3.0),
            gm("Shamisen", 106, 1.5),
            gm("Harp", 46, -4.0),
            gm("Nylon Guitar", 24, -1.0),
            gm("Kalimba", 108, -5.0),
            gm("Pizzicato Strings", 45, 0.8),
            font("Concert Harp (FreePats)", "FreePats-ConcertHarp.sf2", -10.1, true),
            gm("Steel Guitar", 25, 9.6),
            synth("Bubble Drops", 0.7),
            synth("Cosmic Sequence", 5.0),
            gm("Grand Piano", 0, -4.3),
            synth("Sun Harp", -5.1),
        ],
        Role::Keys => vec![
            synth("Neon Tine Piano", 0.0),
            synth("Polysynth Keys", 0.5),
            synth("Neon Clav", 2.5),
            synth("Velour Organ", -2.0),
            gm("Grand Piano", 0, -3.5),
            gm("Electric Piano", 4, -1.0),
            gm("FM Piano", 5, -2.0),
            font("FM Piano (FreePats)", "FreePats-FM-Piano1.sf2", -4.0, false),
            font("Upright Piano (FreePats)", "FreePats-UprightPianoKW.sf2", -4.0, false),
            gm("Drawbar Organ", 16, -4.0),
            preset("Chorused EP", GM_FONT, 8, 4, 0.2),
            preset("Bell Tine EP", GM_FONT, 12, 4, 0.7),
        ],
        Role::Drone => vec![
            synth("Abyss Drone", 0.0),
            synth("Ozone Drone", 3.5),
            synth("Choir Drone", 5.0),
            synth("Glass Drone", 2.5),
            synth("Sodium Drone", -3.0),
            gm("Bowed Glass", 92, 3.0),
            gm("Goblin", 101, -1.3),
            synth("Modular Drone", 5.5),
            synth("Basalt Drone", 1.9),
            synth("Overtone Drone", 2.4),
            synth("Radiant Drone", -2.8),
            synth("Prism Drone", 4.3),
            synth("Buzz Drone", 1.3),
            synth("Meadow Drone", -0.5),
            synth("Loam Drone", 0.7),
            synth("Still Drone", -1.5),
            synth("Void Drone", 1.8),
            synth("Deep Hum", 8.8),
        ],
        Role::City => vec![Alt { label: "City FX", source: Source::Kit(KitKind::CityFx), trim_db: 0.0, bundled: true }],
        Role::Drums => vec![
            Alt { label: "Noir Drum Kit", source: Source::Kit(KitKind::Drums), trim_db: 0.0, bundled: true },
            Alt {
                label: "GM Standard Kit",
                source: Source::SoundFont { font: GM_FONT.into(), bank: 128, program: 0, name: "Standard".into() },
                trim_db: 8.0,
                bundled: true,
            },
            Alt {
                label: "GM Room Kit",
                source: Source::SoundFont { font: GM_FONT.into(), bank: 128, program: 8, name: "Room".into() },
                trim_db: 10.0,
                bundled: true,
            },
            Alt {
                label: "GM Brush Kit",
                source: Source::SoundFont { font: GM_FONT.into(), bank: 128, program: 40, name: "Brush".into() },
                trim_db: 10.0,
                bundled: true,
            },
        ],
    }
}

fn alternatives_all() -> Vec<(Role, Alt)> {
    Role::ALL.iter().flat_map(|r| alternatives(*r).into_iter().map(move |a| (*r, a))).collect()
}

/// Whether two sources are the same sound (synth patches by name, so a tweaked patch
/// still counts as itself).
pub fn same_sound(a: &Source, b: &Source) -> bool {
    match (a, b) {
        (Source::Synth(x), Source::Synth(y)) => x.name == y.name,
        (Source::SoundFont { font: f1, bank: b1, program: p1, .. }, Source::SoundFont { font: f2, bank: b2, program: p2, .. }) => {
            f1 == f2 && b1 == b2 && p1 == p2
        }
        _ => a == b,
    }
}

/// Where a track's sound sits among its role's alternatives.
pub fn position(role: Role, source: &Source) -> Option<usize> {
    alternatives(role).iter().position(|a| same_sound(&a.source, source))
}

/// Swap a track to another alternative, keeping its loudness by moving the fader by
/// the difference in trims.
pub fn apply(t: &mut Track, role: Role, alt: &Alt) {
    let old_trim = position(role, &t.source).map_or(0.0, |i| alternatives(role)[i].trim_db);
    t.strip.gain_db = (t.strip.gain_db - old_trim + alt.trim_db).clamp(-60.0, 12.0);
    t.source = alt.source.clone();
    t.role = Some(role);
}

/// Whether a sound can play with these fonts loaded.
fn can_play(s: &Source, fonts: &crate::fonts::FontBank) -> bool {
    match s {
        Source::SoundFont { font, .. } => fonts.get(font).is_some(),
        _ => true,
    }
}

/// Every track whose SoundFont isn't loaded (a font that was on another computer, or has
/// moved) given a sound that plays: the one the piece's style gives that part when it
/// writes it, else the role's usual sound, else a synth. The track keeps its volume, moved
/// by the difference between the two sounds' trims where both are the role's, so it sits
/// in the mix as it did. Returns (track, the sound it had, the sound it plays now).
pub fn fall_back(p: &mut crate::project::Project, fonts: &crate::fonts::FontBank) -> Vec<(String, String, String)> {
    let missing: Vec<usize> = (0..p.tracks.len()).filter(|&i| !can_play(&p.tracks[i].source, fonts)).collect();
    if missing.is_empty() {
        return Vec::new();
    }
    // the style's own choices, as it would write the piece now
    let styled = p.recipe.map(|r| crate::compose::compose(&r, p.bpm, p.meter, p.length_bars));
    let mut out = Vec::new();
    for i in missing {
        let t = &p.tracks[i];
        let role = Role::of(t);
        let from_style = styled.as_ref().and_then(|s| {
            let same_role = |x: &&Track| role.is_some() && Role::of(x) == role && !x.ambience;
            s.tracks.iter().find(|x| x.name == t.name && same_role(x)).or_else(|| s.tracks.iter().find(same_role))
        });
        let alt = |src: &Source| role.and_then(|r| alternatives(r).into_iter().find(|a| same_sound(&a.source, src)));
        let source = from_style
            .map(|x| x.source.clone())
            .filter(|s| can_play(s, fonts))
            .or_else(|| role.and_then(|r| alternatives(r).into_iter().map(|a| a.source).find(|s| can_play(s, fonts))))
            .unwrap_or_else(|| Source::Synth(by_name("Neon Brass")));
        let (had, now) = (t.source.label(), source.label());
        let t = &mut p.tracks[i];
        match (role, alt(&source)) {
            (Some(r), Some(a)) if position(r, &t.source).is_some() => apply(t, r, &a),
            _ => t.source = source,
        }
        out.push((t.name.clone(), had, now));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::{FontBank, make_instrument};

    /// A track on a SoundFont that isn't there plays the style's sound for its part
    /// instead, keeping its place; the rest are untouched.
    #[test]
    fn a_missing_font_falls_back_to_the_styles_sound() {
        let f = fonts();
        let r = crate::compose::Recipe::random(7);
        let mut p = crate::compose::compose(&r, 66.0, (4, 4), 16);
        let before = p.clone();
        let i = p.tracks.iter().position(|t| !t.ambience && Role::of(t).is_some()).unwrap();
        p.tracks[i].source = Source::SoundFont { font: "Gone.sf2".into(), bank: 0, program: 3, name: "Lost Piano".into() };
        let said = fall_back(&mut p, &f);
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].1, "Lost Piano");
        assert!(same_sound(&p.tracks[i].source, &before.tracks[i].source), "{:?}", p.tracks[i].source);
        for (a, b) in p.tracks.iter().zip(&before.tracks).enumerate().filter(|(k, _)| *k != i).map(|(_, x)| x) {
            assert_eq!(a, b);
        }
        assert!(fall_back(&mut p, &f).is_empty());
    }

    fn fonts() -> FontBank {
        let mut f = FontBank::default();
        f.load_dir(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../soundfonts"));
        f
    }

    /// Every bundled alternative exists: the synth patch, or the font and preset.
    #[test]
    fn every_bundled_alternative_exists() {
        let f = fonts();
        let names: Vec<String> = dd_dsp::patch::factory().into_iter().map(|p| p.name).collect();
        for (role, a) in alternatives_all() {
            match &a.source {
                Source::Synth(p) => assert!(names.contains(&p.name) && p.name == a.label, "{role:?}: no patch {}", a.label),
                Source::SoundFont { font, bank, program, .. } if a.bundled => {
                    let lf = f.get(font).unwrap_or_else(|| panic!("{font} isn't bundled"));
                    assert!(lf.find(*bank, *program).is_some(), "{role:?}: {font} has no {bank}:{program}");
                }
                _ => {}
            }
        }
    }

    /// The level of a sound playing what its role typically plays, in dB: its loudest
    /// 400 ms.
    fn level(role: Role, a: &Alt, f: &FontBank) -> f32 {
        let sr = 24000;
        let (mut inst, err) = make_instrument(&a.source, f, sr);
        assert!(err.is_none(), "{err:?}");
        let keys: &[u8] = match role {
            Role::Bass => &[40],
            Role::Drone => &[38, 45],
            Role::Lead | Role::Answer => &[67],
            Role::Bells | Role::Pluck => &[76],
            Role::Drums => &[36, 38, 42],
            Role::City => &[66],
            _ => &[60, 63, 67],
        };
        for k in keys {
            inst.note_on(*k, 100);
        }
        let secs = if role == Role::Drone { 8 } else { 3 };
        let (mut l, mut r) = (vec![0.0f32; sr as usize * secs], vec![0.0f32; sr as usize * secs]);
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            inst.render(a, b);
        }
        // the loudest 400 ms: how loud it strikes the ear, fair to hits and held sounds alike
        let w = sr as usize * 2 / 5;
        let e = (0..l.len() - w)
            .step_by(w / 4)
            .map(|i| (i..i + w).map(|j| (l[j] as f64).powi(2) + (r[j] as f64).powi(2)).sum::<f64>() / (2 * w) as f64)
            .fold(0.0f64, f64::max);
        (10.0 * e.max(1e-12).log10()) as f32
    }

    /// With their trims, a role's alternatives play within a few dB of each other.
    #[test]
    fn alternatives_are_level_matched() {
        let f = fonts();
        let mut report = String::new();
        let mut worst = (0.0f32, String::new());
        for role in Role::ALL {
            let alts: Vec<Alt> = alternatives(role).into_iter().filter(|a| a.bundled).collect();
            let base = level(role, &alts[0], &f) + alts[0].trim_db;
            for a in &alts {
                let d = level(role, a, &f) + a.trim_db - base;
                report += &format!("{:?} {:<26} {:+.1} dB (trim {:+.1})\n", role, a.label, d, a.trim_db);
                if d.abs() > worst.0.abs() {
                    worst = (d, format!("{role:?} {}", a.label));
                }
            }
        }
        println!("{report}");
        assert!(worst.0.abs() <= 3.0, "{} is {:+.1} dB from its role's usual sound\n{report}", worst.1, worst.0);
    }
}
