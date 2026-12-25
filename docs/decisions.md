# Decisions

Product and scope decisions, newest last. Reference them as D1, D2…

## D1 — An instrument you play, not a generator (2026-11-10)

Ambient MIDI Generator already writes neon-noir pieces (Neon Noir, Megacity Rain, Neon
Glide). DDream is its complement: a hands-on synth, sequencer and recorder for writing a
score yourself. Generated pieces come in through MIDI import (D6) rather than by porting
the 5,000-line generator.

## D2 — Reuse by copying, laid out for a later merge (2026-11-10)

Code from Ambient MIDI Generator is copied with a provenance line rather than shared as a
dependency, since neither repo publishes crates. Copied as is: `reverb.rs`, `kit.rs`,
`resolve.rs` (one change: the soundtrack's audio rate), the effect types in `dd-dsp/fx.rs`,
`theme.rs`/`widgets.rs` (palette changed), `snapshot.rs`. Adapted: the mixer (strips per
track), the slideshow's `Accents` (read from a project), the player (now the engine).

The workspace uses Film Darkroom's `crates/` + `apps/` layout and `dd-` prefixes. When the
repos merge, `dd-dsp` (reverb, kit, effects) should become the shared audio crate that the
generator also depends on, `dd-gallery` its slideshow crate, and `fx.rs` the single home of
the effect types. Keep the copies in step until then.

## D3 — The synth is CS-80-shaped, and its sounds are original (2026-11-10)

Two complete layers per voice, 12 dB/octave high- and low-pass per layer, initial and
second touch, ribbon, sag. These are the architecture's ideas, not anyone's patches. Patch
names avoid film titles, characters, composers and trademarks; the README and About say so.

## D4 — SoundFonts: bundled, optional, rejected (2026-11-10)

Bundled (all redistributable, commercial use of music allowed): GeneralUser GS v2.0.3, Ambient
Electronic (MIT, ours), and FreePats CC0 banks: SynthBrass1 (archive SHA-256
`ce2876f93f7c3aded4a163dfa787cb708025023f80aeb01d178799a09f750e8e`), SynthBrass2
(`d094cd3067efd057fdbba0cc9ca831496fa9331580544ae943cb1dca9da476b1`), SweepPad
(`2a2eb595b47e780fc633391f756e972e87512d61adcb9564c3c27b9ffca3fb63`), NewAge
(`016c4b1c3053cdf1067dbe4a0c3a4a8ceb1ae5de31433edde27785f35c3387f4`), TenorSaxophone
(`f7640cf2039662b15b4521bb5615e1ddc426731559b4c31079cb5e9f50e16fa0`). About 58 MB for the
five, committed like the midigen fonts.

Added for Homeward (D23), bundled, CC0: FreePats Concert Harp 2020-07-02 (Versilian
VCSL samples; archive `ConcertHarp-SF2-20200702.tar.xz`, SHA-256
`a328faa1996369154f20f960dde2e255b96e823574d5cf80eb9e7f00aed6a150`, 19 MB unpacked) and
Synth Strings 1 2020-05-28 (`SynthStrings1-SF2-20200528.7z`,
`1fed457941efbd6e1deca6937d1859db7920946709732265426785e9e11bcf55`, 6 MB). FreePats has
no CC0 cello, viola, double bass, flute, clarinet or horn; GeneralUser GS plays those.

Optional, by `tools/fetch_soundfonts.sh` (hashes in the script): FreePats FM-Piano1,
TubularBells, Timpani, SynthPadChoir, UprightPianoKW (CC0); MuseScore_General (MIT, 216 MB;
size-checked only, as it wasn't downloaded while this was written; pin its hash when it is).

Rejected: Timbres of Heaven (no redistribution, non-commercial), Arachno and SGM (unclear
licence and sample origin), Sonatina (SFZ, CC Sampling Plus), all SF3 (rustysynth reads SF2
only), Salamander SF2 (296 MB).

## D5 — One engine for listening and export (2026-11-10)

The real-time engine and the WAV export are the same code, so the export is what you heard.
Exports run at 48 kHz/24-bit, Resolve's native format, whatever the device rate. Rendering is
deterministic (tested). An export rings on after the music until its tail has been below -50 dBFS
for two seconds (at most a minute), fading out over those two seconds, so long halls aren't cut off
(at first the limit was -84 dBFS, which left up to half a minute of near-silence; see D56).

## D6 — MIDI is the interchange format (2026-11-10)

Export carries GM programs so files play anywhere, the kit on the Ambient Electronic font's
Trailer Kit/FX slots (which share the kit's keys), and the full project as embedded JSON
(`ddream-project:`) for an exact round trip. Import recognises Ambient MIDI Generator files.

## D7 — Recording timestamps what was heard (2026-11-10)

Live input goes from the MIDI thread straight to the audio thread. Takes are stamped by
extrapolating the engine's last block position with the wall clock, less one output buffer,
so notes land where they were heard rather than where the next block will be. The timeline is
not swapped during a take (a swap releases held notes).

## D8 — A composer after all, and pieces that follow their shape (2026-11-10)

Asked for: a randomising regenerate button, and pieces that respond to tempo and length.
So D1 is relaxed: `dd-seq/compose.rs` writes a cue from a `Recipe` (seed, key, mode,
density) at the project's tempo, metre and length. It is small and DDream's own rather
than a port of midigen's generator, but it uses midigen's seeded streams (`rng.rs`).
A piece is "untouched" while its notes' fingerprint matches the one taken when it was
composed; untouched pieces are rewritten when the tempo, metre or length change, and
edited ones are kept (tick-based notes follow tempo; `resize` handles length). Changes
wait for the mouse to be released, and every rewrite is one undo step.

## D9 — Rain is real recordings, played as recorded (2026-11-10)

The synthesised rain loop sounded like noise, and a first granular version (short,
re-pitched grains) didn't convince either. Rain is now eight CC0 field recordings
(Freesound and Wikimedia Commons; `assets/samples/README.md`) played without processing,
moving between random 6–14 s stretches with 1.5 s equal-power crossfades. Ogg Vorbis keeps
them to 5.3 MB in the binary (decoded with `lewton`, MIT/Apache); they're decoded in the
background when a City FX track is made. Stereo files whose sides barely differ are folded
to mono and given independent stretches per side. The Ambient Electronic SoundFont still
has the synthesised rain, so exported MIDI on that font plays that one.

## D10 — Roles and alternatives (2026-11-10)

Each part has a role, and `dd-seq/palette.rs` lists the sounds that can play it, synth and
SoundFont alike, with trims measured by the loudest 400 ms (fair to hits and held sounds)
so that every alternative sits within 3 dB of its role's usual sound (a test holds this).
Swapping moves the fader by the trim difference, so the mix keeps its balance. The composer
picks from the same lists (never the stab for held chords). Fetched-only fonts are offered
but greyed out until present.

## D11 — Bells are tuned, echoes barely wow (2026-11-10)

Bells sounded detuned: non-integer FM ratios (3.5, 1.41, 7.07) put partials off the
harmonic series, and layer detune, drift and the echo's tape wow (0.35) bent them further.
Bell patches now use whole-number ratios and no detune, drift or vibrato; the house echo's
wow is 0.08. `poly::tests::tuned_percussion_is_on_pitch` checks every bell and key patch is
strongly periodic within 4 cents of A440, and that an inharmonic bell fails.

## D12 — Sections are an arrangement of four parts (2026-11-10)

Asked for: build a score from the sections Neon, Swell, Night shift and Fade in any order,
repeated, ordered in the side panel, with lengths set by dragging in the roll. So a
section has a `Part`, and the sections tile the piece (each lasts until the next). The
composer writes each part its own way wherever it falls (`compose_plan`): Neon is rain,
pad, drone and bells; Swell adds brass, bass and a heartbeat; Night shift adds the lead,
plucks and drums, with thunder and a braam into it; Fade drops brass and bass for the
answer. The arrangement is part of a piece's shape (D8): it's left out of the edit
fingerprint, and changing it rewrites an untouched piece; an edited one keeps its notes.
Changing the length shares the change among the sections in proportion. Older pieces'
section names (Rain, Brass, Lone lead, Recede and the other sets) read as the four parts;
MIDI markers with other names stay plain markers, and a piece with any of those is
written in the default arrangement.

## D13 — Kibble-481, and a look from the mood board (2026-11-10)

The app is renamed Kibble-481 (at first user-facing only; D14 renames the rest). The look
follows the mood board: each palette is one ground, one panel tone, two supporting colours
and a lead accent, and every colour in the interface is derived from them (`theme.rs`);
tracks keep their stored colour and show it in the palette's tones. The board's palette
names refer to a film and a novel, so under D3 they are renamed for what they look like:
Sodium Amber, Rain on Neon, Rust and Verdigris, Paperback, Phosphor. A test holds text,
labels and text on the accent to WCAG contrast in all five. Typefaces as the board
suggests, all SIL OFL and bundled: Michroma, Share Tech Mono, VT323, Jost, Sorts Mill Goudy,
Cutive Mono (OCR-A isn't bundled: its free builds' licences vary).

## D14 — The old name goes from everything but the crates (2026-11-10)

DDream is gone from the binaries (`kibble-481`, `kibble-481-cli`), the project extension
(`.kibble`), the MIDI file's embedded project (`kibble-481-project:`), the settings storage
(`Kibble-481`), the MIDI input's client name and the environment variables (`KIBBLE_*`).
Nothing saved is lost: `.ddream` projects open, MIDI files with the old marker open
exactly, `$DDREAM_SOUNDFONTS` is still read, and the settings stored under DDream are
copied across the first time the app runs. The crates keep their short `dd-` names
(internal, and renaming them would churn every `use`).

## D15 — No adding tracks, for now (2026-11-11; reversed by D22)

The track list's **+ Add** menu is hidden: a piece comes with its tracks (the composer's
roles, the city and the drums), and the sounds are changed from each track's dropdown. The
menu's code stays behind `ADD_TRACKS` in `panels.rs`, to bring back when it is wanted.
Duplicate (the track's right-click menu) and File › Add tracks from a MIDI file still add
tracks.

## D16 — Volume bar by bar (2026-11-11)

Each track has a list of bar levels (`Track::levels`: a bar and a value, 100 = the fader),
kept apart from its notes and controllers so writing a piece again doesn't touch them and
setting them doesn't count as editing the notes. Between two set bars the volume ramps; it
holds before the first and after the last, so a new section's bars follow their
neighbours without being set. The engine scales each strip by the level at the position
(the timeline carries them), so live, offline and stems agree. Rearranging the sections
moves each section's levels with it (`Project::rearrange`); a shortened section keeps its
last level at its new end. The MIDI file carries them as CC7, the fader times the level, a
step a beat through ramps. Rejected: writing CC7 or CC11 events into the track's
controllers (the composer rewrites those, and instruments treat them differently).

## D17 — Composer styles (2026-11-11)

The composer has styles that play the same four parts their own way, so arrangements,
sections and the Score tab work alike for all of them: Nocturne (as before, note for note
for every recipe), Pursuit (driven), Blackout (dark, drone-led) and Momento (romantic,
after the feel of Ambient MIDI Generator's swaying neon cue, not any one piece). New
styles use only the bundled synth patches, kits and SoundFonts, to keep the download from
growing. Choosing a style sets its tempo; New piece keeps the style. Momento adds a Keys
track (electric piano), only to its own pieces, so the other styles' tracks and colours
are unchanged. Its name was the user's choice: an ordinary Italian and Spanish word,
noted here because it is one letter from a film title (D3).

## D18 — Noir, intros, track cuts and About (2026-11-12)

Noir was written to the user's brief: the melancholy of walking alone in the rain at
night, evoked by harmony, melody, texture, space and pacing alone, with no rain recordings,
weather or other literal sound effects, for YouTube video under voice-over. So a Noir piece
has no City track at all (no rain, hum, neon buzz or thunder), and a composer test checks
it. The visual references (neon reflections, alleys, taxis, crossings, lanterns,
flickering tubes, a figure under an umbrella) shape the music only: the flicker is an
arpeggio missing notes, the unease a faint tritone under the night shift. The tone
references (late-70s/80s analogue sci-fi scores, synthwave and darkwave, ambient jazz noir)
are for feel only; no melody or piece is copied, and none is named in the code (D3). To sit
under a voice it is mixed at about -20 LUFS (the other styles -13 to -18), the lead pulled
back and resting every other phrase, the pad's and arpeggio's tops cut. Its length is the
project's, as for every style. Its brushes are GeneralUser GS's Brush kit (bank 128,
program 40), already bundled.

The Intro is a part like the others, so the Score tab, arrangements and stretching handle
it unchanged. It draws from its own random streams ("intro", "intro-form"), so a piece with
no Intro is written exactly as before (checked against the 72-piece Nocturne fingerprint).

The track cuts are a filter on the track's output in the engine, not a message to the
instrument: SoundFonts have no high-pass, and their low-pass is per voice and moved by
CC74 only in some presets, so filtering the output is the one way that works the same for
every source. They aren't written to MIDI files (no standard message); the embedded project
keeps them.

About now follows Ambient MIDI Generator's (and Film Darkroom's): build commit, licence
texts, the full crate list (`tools/gen_licenses.py`) and an update check. The check contacts
only GitHub's public releases API with a generic user agent and is on at startup by
default, as in the other apps; it can be turned off in About.

## D19 — Overcity (2026-11-13)

A sixth style written to the user's brief: a slow, vast synthesizer cue of a rain-soaked,
neon-lit city seen from above at night, cold, melancholic and faintly sacred, as an
evocative homage to a classic early-80s analogue film score and not a copy of it. Per D3
the score, film and composer the brief names appear nowhere in the code, patches, titles or
docs; the name, "Overcity", is our own. No melody is copied: the theme is generated each
time from the brief's shape (a rising leap of a fifth or sixth, a stepwise fall in the
minor scale to a held note, long silences, each statement higher), not from any tune.

The brief's form maps onto the five parts: Intro (near-silence, a low drone, horns rising
on an open fifth), Neon (the theme), Swell (development: heartbeat, rippling glass, a high
choir), Night shift (the great swell) and Fade (dissolving to the drone and a last bell).
The horn swells are written as expression (CC11) and brightness (CC74) curves, which the
built-in synth and the SoundFonts both follow. Unlike Noir, the brief asks for wind, rumble,
thunder and a wash of rain, so Overcity keeps the City track, quieter. Its pieces measure
about -15 to -18 LUFS with a loudness range of 9 to 12 LU (large dynamics, as asked). The
other styles are written exactly as before (each style's recipes recomposed and compared
note for note with 0.4.0).

## D20 — Gallery timing, calculator and transitions (2026-11-16)

The gallery used to plan either the images a track holds or a track for a number of
images, and in the second case it sized the plan to a length the score might not have (it
set the length only sometimes, and never shrank an edited piece), so the export and the
music could disagree. Now the plan always follows the score as it stands, capped at the
number of photos (the time the rest would have had goes to the outro), and the reverse sum
lives in a **calculator** that changes nothing until asked: the images the score holds and
the time over; the music a number of photos needs (intro + photos × time + outro, rounded
up to whole bars); and how many bars to trim or add, with a button that sets the length
(a composed piece is written again; an edited one is trimmed or extended).

**Exact seconds** makes every image the same length, off the bar grid if need be, for an
even pace; the bar-line timing (and following the music's accents) stays as the other
choice. **Transitions**: crossfade (as before), fade to black, or cut. Fade to black is
written into the FCPXML as each photo ending one fade early, a black gap in its place,
and cross dissolves out to the gap and in from it, so each change still centres on its
beat; this relies on Resolve treating a dissolve against a gap as a fade to black, which
is how it handles an edit next to empty track. It is not yet checked in Resolve itself.

## D21 — Derelict (2026-11-16)

A seventh style written to the user's brief: an instrumental deep-space drone score,
1970s analogue sci-fi horror meeting industrial noir. Dread, isolation, claustrophobia
and awe; free tempo or very slow; very little melody; long silences and sudden swells; no
vocals, no drum beat, nothing of modern EDM. The tone references are for feel only: no
film, score or composer is named in the code, sounds or docs (D3), and the name,
"Derelict", is an ordinary word. No melody is copied; the few fragments there are come
from the brief's shape (a horn call turning on a semitone, a reed phrase that never
resolves, a ghost's blues phrase), not from any tune.

The brief's arc maps onto the five parts: Intro (the quiet void), Neon (creeping
tension), Swell (its tightening), Night shift (the brief orchestral eruption, about a
sixth of the piece, never longer than the collapse) and Fade (the collapse back into the
drone). The sounds it asks for are met from what is bundled, with no new downloads:
GeneralUser GS's tremolo strings, contrabass, cor anglais, oboe, muted trumpet, French
horns, celesta and harp (the first five added to the palette), the synth's drones and
pads, and new synthesised sounds in the city kit for the ship (hull groan, pipe clang,
steam hiss, metal scrape, ticking, tape hiss); `kit.rs`'s provenance note says so. The
pitched ship sounds sit on keys 0–23, where their octaves line up with pitch classes; the
others on 116–119, past the rain. "Free tempo" is written as a slow 48 bpm with most
entries placed a little off the beat and nothing that marks one; the tape is the
master's drift, detune and echo wow.

To keep every other style's recipes as they were, the new palette sounds are left out of
their choosing (`DERELICT_SOUNDS`), and the shared swell curve was only moved into a
function: all six were recomposed for 40 seeds at five tempos and lengths, default and
random arrangements, and compared with 0.6.0, identical. Derelict's pieces measure about
-18 to -21 LUFS with a loudness range of 12 to 16 LU and peaks around -0.5 dBFS: quiet and
wide, like Noir's level, for a cue with a void in it. The City track stays (the ship's
sounds live there) but has no rain or thunder; there is no Drums track.

The swells breathe from a floor rather than from silence. At first the pad (and the
double bass) climbed from nothing to nearly full on every chord, 25 to 40 dB over six
seconds, every fifteen: heard as one sound coming back louder each time, like a reverb
running backwards. Now they swell a few dB from a steady level, the pad's sudden swell
comes once in each tightening, and Derelict's expression curves are written finely
enough (an eighth of a beat apart) to climb smoothly instead of in stairs. The reverb was
shortened (size 0.8, about a 30 s tail in the black hole) so the tail doesn't pile up.

After listening, the user found koto and shakuhachi in it and the bed too much like
noisy tape hiss. So Derelict now chooses only from its own sounds (no weight at all for
the rest), more of them 1970s orchestral and synth (trombone, bassoon, baritone sax,
pizzicato, tubular and ring-modulated bells, GeneralUser's soundtrack, metal and
space-voice pads; the bassoon and baritone written an octave and a half or an octave
lower); the mains hum is gone and the tape hiss far down, and the bed is two new
synthesised loops, an engine throbbing at a stroke and a half a second with a knock on
each stroke, and a life-support pump that breathes and clanks, both failing in the
collapse. And choosing a style now always brings its own sounds, Keep sounds or not:
the koto had come from the previous style's piece through Keep sounds.

The brass plays without the ensemble chorus or the echo: on sampled horns and
trombones the chorus's wavering copies (and an echo a quaver behind) sounded like a
second player doubling, slightly out of tune. The pad goes without it too, and the
master ensemble is off in Derelict. Its swells (written finely) now move the brightness
(CC74) step by step with the expression rather than in three jumps: a filter thrown two
octaves open at a swell's peak was heard as a stab. A swell that peaks at its end holds
there, and the eruption takes up the brass and strings where the build left them,
instead of dropping and kicking back. The other styles' three-point curves are unchanged.

## D22 — Sections by name, moving with their notes; adding tracks again (2026-11-17)

Sections show as their part and a number within it (Intro 1, Intro 2) unless given a name
of their own (`Block::own_name`, `block_labels`); a numbered name reads back as its part,
so MIDI markers round-trip. A section's menu (its name in the Score tab, or right-click on
the Sections strip) renames it, changes its part, writes new notes for it or for one track
in it, and duplicates it.

Rearranging an edited piece used to move the bar levels but not the notes: a section made
longer showed empty bars, and the sections after it slid out from under their notes. Now
(`Project::rearrange_with_notes`) the notes and controllers go with their sections, and in
a composed piece a section that is new, another part or another length is written again on
its own (`compose::rewrite_sections`), with the seed it was last written with
(`Section::seed`, set by New notes for a section), the rest kept as they are. An untouched
composed piece is still written again whole. A piece that wasn't composed fills a longer
section by playing its notes again. Notes held right through (the rain, held drones) stay
held through copies, deletions and rewritten sections instead of being cut.

**+ Add** is back (reversing D15): a track of any role gets the sound and notes the piece's
style writes for it (`compose::add_track`); a second track of a role the piece has is
written with a seed of its own (from its name), so it plays something else; a role the
style never writes comes empty; Noir offers no City (D18). Added tracks are marked
(`Track::added`) and written again for their roles by a new piece; adding one to an
untouched piece leaves it untouched.

## D23 — Homeward (2026-11-17)

An eighth style written to the user's brief: an instrumental cinematic score, slow, warm,
melodic and serious, built around one memorable theme that returns in varied forms;
66–72 bpm in a soft, felt pulse; reflective, dignified, quietly hopeful; nothing sudden.
It lives in `homeward.rs`, called from `compose_plan` like Derelict's writer.

The seed writes an eight-bar theme in the piece's mode: rhythms from gentle patterns per
metre (the second phrase repeats the first's, to be remembered), a first phrase rising
and resting on the dominant (or the second), a second lifting towards the relative major,
peaking and falling home (to the octave when the way down starts high, the leading tone
rising to it), never a leap past a fifth. A chord a bar holds each bar's main note, with
a major dominant at the cadences, and a reharmonisation (other chords holding the same
notes, with sevenths, the cadences kept) for the middle statement.

Each section states the theme in whole statements from its start, and what is left over
its last bars, so every section ends on its cadence (an Intro, or a section opening the
piece, too short for a statement opens the theme instead). Intro: the piano alone. Neon:
the cellos (or violas), with soft piano chords, harp, bowed bass, sub, a soft string bed.
Swell: the lead (flute, clarinet or horn) varied with passing notes, the cellos' contrary
countermelody, the reharmonised chords. Night shift: a build (a beat-by-beat pulse in
cellos, bass and piano, strings adding voices, the pad entering, expression rising, the
dominant just before the peak) to a peak of up to eight bars, the theme in the strings in
octaves over the cellos. Fade: the theme on the piano again, then a held tonic chord with
a ninth above, everything gliding down. The usual arrangement is Intro, Neon, Swell,
Night shift, Fade in eight-bar units (four or two when short); new pieces always open
with an Intro.

Sounds: the bundled GM cello, viola, strings, contrabass, flute, clarinet, horn, grand and
electric piano, plus two new CC0 FreePats banks (D4): Concert Harp and Synth Strings (the
analogue pad). The new alternatives are left out of the other styles' choosing
(`HOMEWARD_SOUNDS`), so every earlier recipe sounds as before (checked: identical
fingerprints, titles and sounds across 168 pieces). Mix: a natural hall, no ensemble,
the piano high-cut like felt, the sub low-passed and quiet; about -21 LUFS, LRA 11–12 LU,
peaks under -2 dBFS.

## D24 — Return (2026-11-18)

A ninth style from the user's brief "Homeward (Dawn Return)": Homeward's form and theme
with the instrumentation fixed: a soft electric piano for the Intro, violas for the
Neon's theme, a clarinet for the Swell answered by cellos, full strings at the peak, the
solo piano home; E minor at 66 bpm. Asked for as a style of its own after a first
attempt changed Homeward's harmony and split one piece's tracks by hand; that change
was reversed, so Homeward writes exactly as in 0.8.0 (identical fingerprints, sounds,
levels and titles across 288 pieces of the eight earlier styles).

It is written by `homeward.rs` with two extra tracks (`Tracks::ep`, `Tracks::counter`):
the electric piano takes the Intro, and the cellos, apart from the theme's violas, take
the countermelody, the build's pulse, the peak's low octave and the Fade's held notes
(the violas join the peak in octaves). Its theme is Homeward's for the same seed, but the
peak bar prefers the III chord, so the lift reaches the relative major where the note
allows. Its plan shares 8:8:8:16:12 bars in proportion (`share_bars`), so the build and
peak keep their sixteen and the Fade holds its last chord; under 20 bars it takes
Homeward's. Its sounds are named, not drawn (its own stream, `return-strings`), and it
always uses the concert hall. `Style::key` gives it E minor, set when it's chosen, on each
new piece in it, and by the command line unless `--key` says otherwise; the other styles
have none and keep their keys.

Played with grace (2026-11-19, after "the piano and viola are a little plonky"): in Return
only, the theme on the electric piano, the violas and the piano is phrased: velocity
follows the theme's arc through each bar, short notes lighter, a gentle downbeat, the
cadences sighing; the peak's first note and a cadence's last arrive a sixteenth of a
beat late; notes are legato. The violas are bowed: each long note swells (CC11) and its
vibrato (CC1) blooms as it's held. The pianos' block chords become the bass on the
downbeat and the chord broken gently up and back in quavers, legato-pedalled (CC64
lifted at each chord, down just after; up for the build's pulse), and the last chord
rolled slowly. Homeward writes exactly as before (identical fingerprints and titles
for every other style across 1,080 pieces); Return stays about -20 LUFS with peaks under
-2.5 dBFS, its range a little wider.

## D25 — Chamber (2026-11-18)

A tenth style from the brief "a chamber orchestra score style with a sci-fi dark noir
twist". A small orchestra of named sounds: a solo violin (a new Strings alternative,
GM 40, trimmed -4.6 dB; left out of the other styles' choosing, `CHAMBER_SOUNDS`),
violas, cellos, contrabass, pizzicato, tremolo strings, a clarinet (or cor anglais), a
bassoon, a horn, a harp, a celesta and a grand piano. The twist sits under them, not in
place of them: a glass drone (tonic and fifth, breathing with each section), and a dry
sub that beats like a heart (two thumps a bar) and at the climax like an engine (quavers).

Harmony is its own (`chamber.rs`), two bars a chord, eight-bar progressions that always
turn on V7: i–♭VI–iv–V7, i–♭VImaj7–♭II–V7 (Neapolitan, preferred in Phrygian),
i–♭vi–i–V7 (the uncanny chromatic mediant), imaj7–iv–♭VI–V7, i–III–iv–V7 and
i–♭VII–♭VI–V7. Melody notes come from a chord scale: the mode's, with notes a
semitone from the chord's giving way to them. The theme is a motif (a leap, then steps
against it), its answer, the motif sequenced on the second chord, raised to a climax
(sometimes inverted), a fall on the dominant and the leading tone (or the dominant's
fifth) held; no bar leaps more than a sixth from the last.

Sections: Intro the void (heartbeat, motif on the celesta, a far violin harmonic, low
cellos); Neon the clarinet's theme over a ticking pizzicato ostinato; Swell the solo
violin, violas in contrary motion, a bassoon line (a semitone into each new root), horn
swells, celesta echoes, low piano octaves; Night shift a build (tremolo layering, the
engine, low piano clusters with a minor ninth, the horn calling the motif) to the theme
in violin, violas and cellos in octaves; Fade the clarinet then the cellos, thinning.
The last section ends on a held i(maj7, 9) chord, the clarinet home on the tonic and the
motif once more on the celesta. Default plan 4:8:8:16:10 shared to the length.

Mix: a hall (or the Noir hall), no ensemble, orchestral seating (violin left, low
strings right); about -19 LUFS, LRA about 15 LU, peaks around -2 dBFS. Checked: the
other nine styles write identical fingerprints, titles, sounds and levels across 1,440
pieces.

## D26 — Orbit (2026-11-19)

An eleventh style from a brief for a minimalist score: eerie, hypnotic and serious, a
steady pulse in 15/8 felt as seven and eight, A minor with a relative-major ambiguity,
soft felt piano, glockenspiel, a Hammond-style organ, bass guitar, clean acoustic guitar
and tubular bells, built on one short repeating piano figure with layers entering one at
a time, a peak with the bells, and the layers dropping away back to the piano. Nothing
from the brief's references is copied: the figure, the patterns and the bell melody are
written by the seed.

- **A style can have a metre** (`Style::meter`, like `Style::key`): choosing Orbit sets
  15/8 as well as 92 bpm and A minor, and choosing a style without one from a style's own
  metre goes back to 4/4 (`Style::meter_from`). 15/8 is in the Metre list. The CLI writes
  a style in its metre. Orbit works in any metre: its pulse is the quaver, and a bar is
  felt as two groups (fifteen as seven and eight).
- **The loop**: the figure is a quaver on every pulse for two bars, each group cut into
  cells of two and three, each cell a small shape on the tonic triad plus one colour (the
  ninth or the seventh), the second bar answering the first in its last group. It plays
  unchanged from the first bar to the last (a test checks two-bar cycles match).
  Under it the harmony moves two bars a chord: i, ♭VI, III, iv and ♭VII suspended
  (no leading note), and ♭VII never goes to III, so the relative major is heard but
  never arrived at. The other loops: the bass on each group, the glockenspiel's five-note
  cell in dotted crotchets (five to a bar of fifteen, across the seven and eight), the
  organ's chords voiced close to the last, the guitar's counter-line a fixed shape on the
  current chord's notes.
- **Accumulation, no jumps**: each layer's presence is a curve over its sections (bass,
  then glockenspiel in the Neon; organ, then guitar in the Swell; all at the peak; out in
  the same order through the Fade), written as expression (CC11) a step a quaver, so
  layers fade in and out; velocities follow an intensity that rises section by section
  and falls through the Fade. Both are worked out a quaver at a time over the whole
  piece first and slew-limited (a full fade takes about four seconds at least), so any
  arrangement of sections flows without a jump (0.9.1; a test checks orders and random
  plans). The bells are never faded, so their last note rings on past the peak. The tubular bells play only in the Night shift, a slow
  arc on the chord's notes, a note a group (some held over), the loudest notes in the
  piece. The last bar is the piano's figure gathered into a rolled A minor seventh (also
  C major's sixth), held.
- Sounds: GeneralUser GS (bundled) Grand Piano with its top cut at 2.6 kHz and a soft
  touch for the felt piano, Glockenspiel, Tubular Bells, and three new alternatives
  left out of the other styles' choosing (`ORBIT_SOUNDS`): Drawbar Organ (GM 16, Keys),
  Finger Bass (GM 33, Bass) and Steel Guitar (GM 25, Pluck, trimmed +9.6 dB to match the
  koto). A concert hall, dark reverb, a little tape drift and echo wow, no ensemble, no
  drums or city. About -20 LUFS, LRA about 12 LU, peaks -2 to -4 dBFS; short-term
  loudness climbs steadily from about -28 to -16 LUFS at the bells and falls away.
  Checked: the other ten styles write identical fingerprints and titles across 1,200
  pieces.

## D27 — Nebula (2026-11-19)

A twelfth style from a brief for a 1970s analogue electronic ambient score: dreamy,
spacious and cosmic, about 90-100 bpm in 4/4, vintage analogue synthesisers only (a
modular synth, string-machine pads, a vintage organ, a tape keyboard), opening on
filtered-noise wind and breath, water-like blips and a sweeping resonant filter over a
drone; a rolling sequencer and a soft round bass; a simple, naive melody in long notes,
repeating and evolving; string-machine pads swelling between a few warm minor and major
chords; whooshes, sparkling arpeggios and echoing blips across the stereo field;
building in density and brightness, then dissolving back into the wind. No drums. No
named instrument, piece or artist is imitated: the patches and the melody are our own.

- **Synth only.** Eight new factory patches (`patch.rs`, D27 section), each also a
  palette alternative trimmed to its role (and left out of the other styles' choosing,
  `NEBULA_SOUNDS`): Solar Wind (noise through a key-tracked resonant low-pass swept by
  a slow LFO, a breathier band above), Bubble Drops (a resonant low-pass snapping shut
  on a soft pulse), Cosmic Sequence (saw and pulse, resonant, short filter envelope),
  Round Pulse Bass, Starlight Lead (narrow pulse and sine, gliding, late vibrato), Tape
  Flutes (breathy sines with tape wow), String Machine (thin detuned saws through the
  ensemble) and Modular Drone (resonant, swept). With Velour Organ, Glass Chimes and
  Hover Sweep from the factory. The only sample is the tape hiss (the City FX kit's,
  held faint, as in Derelict).
- **Filters move with brightness (CC74)**: the drone sweeps on a sixteen-bar sine, the
  sequencer on eight, both opening as the piece builds; the whooshes sweep up and down;
  the lead and strings brighten with the build.
- **Harmony** four bars a chord, sixteen-bar progressions from i, ♭VI(maj7), III, iv
  and ♭VII; the final four bars return to i. Always natural minor (`Style::mode`,
  applied with the key by `Style::settle` wherever a style is chosen or a piece drawn).
- **Melody**: four four-bar segments A B A' C, one to a chord; long notes (rhythms in
  sixteenths of a segment, the shortest a beat, mean at least three beats), A' the same
  rhythm and steps as A from a note of its own chord, long notes resting on the chord.
  Each time round it evolves: from the second, the longest notes of B and C lean a step
  up on their last beat; from the third, B's peak is a step higher; at the build the tape
  flutes double it an octave up.
- **Build**: per-layer presence and intensity curves by part, a quaver at a time over the
  piece and slew-limited (as Orbit's, 0.9.1), the expression itself never stepping more
  than 8 a quaver, so any arrangement flows; the sequencer plays quavers, fills seeded
  semiquavers past half intensity and all of them near the peak; sparkles every four bars,
  every two at the build; blips more often in the air.
- Mix: a plate for the spring reverb, a long dotted-crotchet ping-pong tape echo (0.55
  feedback, wow 0.25), tape drift 0.2, the ensemble on strings, flutes and organ; about
  -19 LUFS, LRA about 9-10 LU, peaks around -4 dBFS; short-term loudness climbing from
  about -26 to -15 LUFS and dissolving to about -34. Checked: the older styles write
  identical fingerprints and titles across 1,200 pieces.

## D28 — Vigil, filled tracks, bars per image, section moves (2026-11-23)

Asked for: a score based on Overcity with a gentle brass instrument, the strings swapped
for a drone (two drone tracks in all) and the pluck replaced by a grand piano; images set
to a number of bars on the gallery timeline, the calculator considering a tempo change as
well as changing sections; added tracks always populated; zoom on the piano roll; a
transport control to skip to the next or previous section; sections reordered by dragging.

- **Vigil is Overcity re-voiced, not a new composer** (`vigil.rs`): `compose_plan` writes
  the piece as Overcity and `adapt` changes the instruments, so a seed plays the same
  theme and form in both, and every Overcity fix reaches Vigil. `Style::base` maps it to
  Overcity for the plan and chord length. Its own stream (`vigil`) picks only the second
  drone, so the Overcity draws are untouched.
- **Gentle brass: sampled French Horns** (GM 60), played at 85% velocity with the
  swells' expression at 90%, no ensemble or echo (which doubled sampled brass in
  Derelict), a 3.5 kHz high cut; the fader 5 dB up from the trim, as the sampled horns
  under Overcity's swells measured 10 dB under the synth brass. Stem about -28 LUFS,
  against Overcity's brass at -25.
- **The second drone follows the chords**: each chord's lowest note and its fifth (else
  its next note) moved together into the octave from D3, held on through chords that keep
  them. One of Glass Drone, Choir Drone, Ozone Drone or Bowed Glass, never the first
  drone's sound, each with its own fader measured in that register (the drones' trims are
  measured two octaves lower, and differ by up to 10 dB up there). Stem about -26 LUFS,
  where Overcity's pad was about -20.
- **Grand Piano as a Pluck** (trim -4.3 dB, level-matched), left out of every other
  style's choosing (`VIGIL_SOUNDS`), so their pieces are unchanged; struck 10 velocity
  harder and 8 dB up, as the soft glass velocities are far quieter on a sampled piano.
- Measured over five seeds at 48 bars: -16 to -19.6 LUFS, peaks under -0.4 dBFS (Overcity
  -15 to -18); the master left as Overcity's. The ten older styles write identical
  fingerprints and titles across 1,200 pieces.
- **Added tracks always have notes** (`fill.rs`): when neither the style nor its next 15
  seeds write a role (or the piece wasn't composed), a part is written over the piece's
  own harmony, read bar by bar by matching triads to the notes sounding (the low notes
  weighted, staying on the last chord on a tie), and the key's tonic minor where nothing
  plays. Each role in its own way: held voicings (pad, strings, horn swells), roots
  (bass), the commonest root held a section at a time (drone), a rolled chord a half bar
  (keys), sparse chord tones (bells), an arpeggio (pluck), two-bar phrases on chord tones
  (lead, the answer in the gaps), a soft kit groove, and rain for the city; quieter in an
  Intro or Fade. "New notes for one track" on such a track writes it the same way.
- **Bars per image** (`Slideshow::by_bars`, `image_bars`, default 4): every image the same
  whole number of bars, whatever the tempo; following accents is off in it. The tempo
  then only sets the time on screen and the sections only the count, so the calculator
  offers both: `tempo_for` (the tempo at which N bars last the time aimed for; 30-220
  bpm), a table of 2-16 bars, and the existing section shares. In seconds and on bar
  lines, `tempo_to_fit` searches tenths of a bpm outward from the current tempo for one at
  which the score's bars hold every photo, offered beside the section shares. A tempo
  change follows the app's rules: an untouched piece is written again, an edited one
  keeps its notes.
- **Roll zoom buttons** (− + and whole piece) beside the tracks' + Add, zooming about the
  middle; ⌘-scroll and pinch stay. Not over the roll (where they hid notes and a missed
  click added one), and not ⌘= and ⌘−, which egui uses to scale the window.
- **The playhead's own strip** (16 px) above the Sections strip, with a larger handle:
  click or drag there to move or scrub it. Dragging on the sections had moved or resized
  them instead; scrubbing on the bar numbers still works.
- **Section buttons in a row of their own** (Edit, 19 px) between the playhead strip and
  the section names, shown for every section wide enough (a narrow one while the pointer
  is over it). Drawn over the names, they lost their clicks to the drag that moves a
  section. From the top: playhead, Edit, Sections, Bars.
- **Skip by section**: ⏮ ⏭ in the transport, **[** and **]** on the keyboard; back goes
  to this section's start, or the one before when already there (or playing within a
  second of it); the roll scrolls to show it.
- **Section moves by dragging** a section's body on the Sections strip (its end still
  resizes it): a ghost follows the pointer, a line marks the gap; on release it goes
  through `apply_arrangement` like any reordering, so an untouched piece is written again
  in the new order and an edited one keeps every section's notes. A lead-in stays first.
- **Doubled keys and stepped swells (0.10.1, then after)**: a key struck twice at once on a
  track plays as one note (the timeline merges them; Overcity's Night shift no longer
  writes them). Expression and brightness glide between their written points in
  playback, a unit at a time at most every 20 ms, so the composer's few-point swells don't
  snap the filter open or step the level: chosen in the timeline, not the composer, so
  saved pieces and drawn curves are heard the same way and the fingerprints don't change.
  Other controllers (pedal, bank, etc.) still switch at once.

## D29 — Cinder and Filmstrip, worn tape, four new field sounds (2026-11-24)

Two styles from two briefs. **Cinder**: dark ambient electronica, post-apocalyptic,
desolate and cinematic, about 80 bpm; a sparse half-time broken beat with a dry, muffled
snare and deep sub-bass; wide detuned analogue pads, hollow brass-like synth stabs, long
minor drones; worn tape (saturation, wow and flutter, hiss); distant processed voices and
faint radio static; minimal melody, lots of empty space, slow-evolving, ominous but
quiet. **Filmstrip**: nostalgic downtempo electronica, warm and hazy, a 1970s children's
educational film heard through a worn video tape; a lazy, swung hip-hop-influenced beat
about 90 bpm with soft dusty drums; detuned analogue melodies with wobbly, drifting pitch;
mellotron-style pads, glockenspiel and music-box accents, soft electric piano;
children's voices, filtered and pitch-warped; tape degradation, vinyl crackle, field
recordings of playgrounds and birdsong; bittersweet, innocent, slightly eerie. No named
film, programme, artist or instrument maker is imitated or named: the patches, sounds,
tunes and titles are our own.

- **Worn tape** (`effects.rs` `Tape`, `Fx::tape`, the Effects tab's Tape dial beside
  Ensemble): over the whole mix, before the master gain: one transport for both sides,
  so the pitch wows (0.43 Hz), flutters (6.3 Hz) and drags (a random wander) together,
  about ±12, ±1.5 and ±6 cents at full; saturation untouched below a knee that falls to
  0.55 of full scale, rounded above it, never past full scale (a first try normalised
  `tanh`, which raised quiet signals by 8 dB: rejected); the top dulled from 20 kHz to
  7 kHz. It fades in from the dry signal, and 0 (the default, so every saved piece and
  every other style) bypasses it entirely. Cinder uses 0.45, Filmstrip 0.7. (`Fx::drift`
  and `Fx::detune`, inherited from midigen, are still stored and still do nothing.)
- **Field sounds** in the City FX kit (`kit.rs`, synthesised, looping seamlessly): Radio
  Static (122: band-limited static whose reception fades and sputters, interference
  crackles, a heterodyne whistle drifting), Vinyl Crackle (123: ticks, pops, faint hiss,
  a warp's thump once a turn at 33 rpm), Birdsong (124: five birds of four kinds of song,
  near and far) and Playground (125: a murmur of children at play from formant-filtered
  noise, and calls and laughs sung on a sawtooth through children's vowel formants, all
  muffled by distance). They restart on a seek, as rain does (and now tape hiss too).
- **New patches**, each a palette alternative trimmed to its role and left out of the
  other styles' choosing (`CINDER_SOUNDS`, `FILMSTRIP_SOUNDS`): Ashen Pad (two saws ±14
  cents apart, panned wide, slow), Hollow Stab (a square with a brassy filter blat and a
  saw an octave down, gone in a second or two), Wobble Lead (a saw and pulse ±9 cents,
  16 cents of drift and a 0.9 Hz sway, gliding), Tape Strings (each key's tape runs out
  after about nine seconds, wavering). And from the GM font, Voice Oohs (Pad).
- **Cinder** (`cinder.rs`): natural minor, four bars a chord from i, ♭III, iv, v, ♭VI,
  ♭VII (no leading note). Layers fade in and out by section as Nebula's do (the shared
  `nebula::envelopes`, at most 0.06 a quaver). The beat: the dull kick on the downbeat
  and a broken pattern held four bars; the big snare on the bar's middle beat, its top
  cut to 2.2 kHz and nearly dry; ticks only as it fills; the sub (Pure Sub) under each
  kick. Stabs: root, fifth and octave, on a new chord (and again two bars on at the
  fullest). Voices: the GM choir thinned to 350 Hz-2.4 kHz, deep in reverb and echo,
  bending down about a third of a semitone through each. Melody (Glass Lead): three or
  four long notes over five of eight bars, rising and sighing onto the next chord, played
  every other phrase only.
- **Filmstrip** (`filmstrip.rs`): Dorian, two bars a chord from i9, IV9 (the mode's
  major sixth), ♭IIImaj7, ♭VIImaj7, v7, ii7 and the half-diminished vi. The beat (GM Room
  kit, top cut to 4.5 kHz): semiquaver offbeats swung 24% of a semiquaver late, the
  snare laid back 18 ticks on two and four, everything else up to 14 ticks late, never
  early (a jitter either side put a kick into the section before). The tune: A B A C over
  four chords, on the music box at the start and the end, the lead between (resting every
  third time round in the Swell), the glockenspiel doubling its long notes at the
  fullest. The children's chant is the playground's sol-mi-la-sol-mi, set on the tonic's
  seventh, fifth and octave so it sits in the mode; the voices sway ±900 in bend and now
  and then sink. At the end the music box, strings and piano bend down two semitones
  over the last bar: the tape winding down.
- **Titles** avoid well-known titles and names (a first list made "Secret Garden",
  "Paper Kites" and "Last Shelter" possible: changed).
- **Level**: Cinder about -17.5 LUFS, Filmstrip about -16.5, peaks about -0.5 to
  -1 dBFS. The other thirteen styles' notes are unchanged (fingerprints of 1,560 pieces
  identical to 0.10.2's).

## D30 — Strata, Lumen and Mantra: three drone scores, five new drones (2026-11-24)

Asked for three new drone-based scores with new synth drone sounds. Three different
answers to "drone": one deep and dark with no beat, one bright, one rhythmic. Each is
written by its own module in the manner of Cinder (layers fading in and out by section
through the shared `nebula::envelopes`, CC11 at most 8 a quaver, the `Writer`), four
bars a chord over a drone that holds the tonic (and fifth) through every section and a
bar into the next, so in any order of sections the drone never stops.

- **New patches** (`patch.rs`, category Drone; palette Drone alternatives, trimmed to
  within ±3 dB; left out of the other styles' choosing as `strata::DRONE_SOUNDS`):
  Basalt Drone (saw and 30% pulse an octave down into a 260 Hz low-pass at 0.45
  resonance, driven, a sine two octaves down; LFO 0.03 Hz on the filter), Overtone Drone
  (a saw through a 700 Hz low-pass at 0.86 resonance tracking the keyboard fully, so CC74
  (±3 octaves) moves a whistling peak across the harmonics; a soft saw an octave down
  under it), Radiant Drone (sine and soft square ±5 cents, FM sines an octave up, 15%
  tremolo at 0.12 Hz), Prism Drone (FM sines at ratios 3.5 and 1.5, one and two octaves
  up, 30% tremolo) and Buzz Drone (a 12% pulse and a saw, plucked: the filter envelope
  closes over 2.8 s onto a resonant, driven buzz that sustains at 35%).
- **Strata** (`strata.rs`): Phrygian (i, ♭II, iv, ♭VI, ♭vii), no drums at all. The
  Overtone Drone's brightness is two slow sine waves (7 and 3 bars) against each other,
  reaching ±18 to ±44 as intensity rises, so the harmonic it sings wanders without
  repeating. One riser into the first Night shift and a boom as it lands; hull groans
  (tuned to the tonic) and distant metal or scrapes now and then; the bell every four
  bars from the Night shift. The Black Hole reverb, a half-note echo, no tape.
  The choir of drones was first the loudest layer (-20 LUFS of a -19 mix): turned down
  5 dB and the bedrock and overtones up, so the drones lead.
- **Lumen** (`lumen.rs`): Dorian, the tonic voiced as a suspended ninth (no third) with
  IV, ♭III and ♭VII major. The pulse is a four-note figure of chord degrees in quavers,
  every other quaver while quiet; chimes are 3-5 note falling runs on the minor
  pentatonic; the melody (Starlight Lead) four or five long notes over six of eight bars,
  an octave up every other time in the Night shift. The Shimmer reverb at 0.35.
- **Mantra** (`mantra.rs`): harmonic minor (i, iv, ♭VI, V). The cycle is a pluck every
  beat for the whole piece, the fifth below, the tonic twice, the tonic an octave down,
  as a drone lute is tuned and played (the repeated tonic cuts the one before, as a
  re-pluck does). Drums (kit): a frame drum on the low tom with the sub under it, the
  low and high tabla strokes, a shaker in semiquavers past 0.6 intensity; one of four
  loops per seed. The voice (Ribbon Lead, mono with a 0.28 s glide) holds each note a
  semiquaver into the next so it slides; every phrase ends on the tonic, fifth or octave,
  and in the Night shift begins a step higher each time (at most four).
- **Titles** avoid well-known names (a first list made "Molten Core", "Clear Sky" and
  "Burning Wheel" possible, and repeated the style name Vigil: changed).
- **Level**: Strata about -18 LUFS (its weight is low, where loudness counts least;
  peaks about -0.7 to -1.4 dBFS), Lumen about -16.3 (peaks about -2.5), Mantra about
  -16.7 (peaks about -0.7 to -1.4). The other fifteen styles' notes are unchanged
  (fingerprints of 1,800 pieces identical to 0.11.0's).

## D31 — Track density and complexity; Lumen and Mantra withdrawn; the ruler's menu (2026-11-24)

- **Lumen and Mantra** were heard and not liked; Strata stays. Their code, tests and
  sounds stay (`Style::offered` is false for them): the Score tab, the CLI and the
  screenshot names no longer offer them, and a piece already in one still opens, plays
  and shows its style while it's chosen. Their drones (Radiant, Prism, Buzz) stay in the
  palette.
- **Density and complexity** (`shape.rs`, `Track::density`/`complexity`, 0..1, 0.5 =
  as written, left out of the saved file at 0.5 so every saved piece and fingerprint is
  unchanged): applied when the timeline is built and when MIDI is exported, never to the
  written notes, so turning a dial back restores exactly what was there and editing still
  edits what's written. Chosen over rewriting notes because the dials then work on any
  track (composed, recorded, drawn, imported) and need nothing from the styles. Which
  notes go or come is decided by a hash of their tick and key, not a random stream, so
  one edit never reshuffles the rest. Density down ranks each chord (notes within 40
  ticks) by its beat (downbeat, beat, quaver, semiquaver), length, velocity and a little
  hash, keeping 15% to 100%; up strikes each chord again in the gap to the next on the
  semiquaver grid, quavers up to halfway and semiquavers beyond, each strike softer.
  Complexity down keeps `round(n × share)` notes of a chord (bass, top, then inner from
  the bottom) and of the distinct notes struck alone in each bar (where there are three
  or more: the lowest, then the most played); up adds the top an octave up, then the
  bass an octave down (single notes: some doubled an octave up). On a drum kit the same
  "lowest first" keeps kick and snare; up adds ghosts a semiquaver before hits; city
  effects are never changed by complexity (their keys are different sounds).
- **The ruler's sections**: making a section's name draggable (0.10.0) put a drag-only
  widget over it that took every button, so the ruler's right-click menu never opened
  there and a right-drag moved the section. Now the name takes left-drags (move), clicks
  (the playhead, as elsewhere on the ruler) and right-clicks (the same menu as the ruler:
  the section's name, part, new notes, copies and delete, then the loop).

## D32 — Pachinko: a routed note gate; per-track note routing in the engine (2026-11-24)

Asked for an effect, taking inspiration from a eurorack Pachinko module, that a track is
routed to and that decides whether each note plays, with the engine changed to route
per track for it (the reverb and echo routing left as they are). The Pachinko modules
sold are clones of a well-known random sampler whose gate section drops a ball left or
right each clock tick (its bias setting the odds) and whose déjà vu control loops recent
random values. Only that idea is taken; nothing is named after the original.

- **Model** (`pachinko.rs`): two units (`Project::pachinko`, `UNITS` = 2). Each step (a
  semiquaver, quaver, crotchet or bar in ticks: no tempo changes, so steps are even in
  seconds too) one ball u in [0, 1) falls; left if u < chance. `Track::route` names a
  unit and a side; a note is heard if its step's ball fell its side, so L and R of one
  unit are exact complements, and every note struck in a step (a chord) shares a ball.
  Déjà vu: a loop of `length` (1-16) balls; each step draws keep and fresh; if keep ≥
  déjà vu the loop slot takes fresh. So 0 is always new, 1 a locked loop, and the chance
  compares at play time, so turning it over a locked loop thins or fills that pattern
  (as the module's bias does).
- **Deterministic**: the balls are a function of the step number, seed, déjà vu and
  length only, worked out from step 0 (`Balls`, xorshift64*, allocation-free, fixed
  16-slot memory, moved forward as the engine plays and recomputed from 0 after a jump
  back or a change: thousands of steps take microseconds). Live, after a seek, a WAV and
  the exported MIDI (`pachinko::passed`) agree; the roll uses the same.
- **Engine routing**: `MixSettings` carries each track's route and the units (sent like
  the mix, so turning a dial or rerouting takes effect at once, without rebuilding the
  timeline); `Engine::play` sends a timeline note-on through its unit (offs, controllers
  and unrouted tracks pass straight through; a note-off for a note never struck is
  harmless). Notes picked up on a seek go through the gate at their own start time
  (`Timeline::chase` now returns it). Live input and auditions aren't gated (they're the
  player's, not the score's). The reverb and echo sends are unchanged.
- **Order**: a track's density and complexity (D31) shape its notes first; Pachinko
  gates what they leave and add.
- **Saved files**: units at their defaults and unrouted tracks are left out, so every
  saved piece, and every style's fingerprint, is unchanged.

## D33 — Fade-in/out transitions and an HD video export (2026-11-25)

Asked for transitions where every image just fades in, just fades out, or fades in and
out, each with its own timing; and a video export, in HD, with the gallery's timings and
frame rate honoured.

- **Transitions**: `Transition::{FadeIn, FadeOut, FadeInOut}` with `Slideshow::fade_in`
  and `fade_out` (seconds, default 1). Unlike the crossfade and the dip to black (centred
  on the change), these are each image's own: the fade in starts on the image's first
  frame from black, the fade out ends on its last. If both together are longer than the
  shortest image they shrink in proportion to fit it. Older documents open unchanged
  (the fields default).
- **One schedule** (`shots.rs`): each photo's place and fades in whole frames, every
  fade an even number of frames so it centres on a frame. The FCPXML (dissolves to and
  from black gaps, as the dip to black already did) and the video both follow it, so the
  timeline, the markers and the video agree to the frame. The existing transitions'
  timelines are unchanged (their tests pass as before).
- **Video** (`video.rs`): 1920×1080, H.264 (x264 at CRF 17, tuned for stills; else the
  system's encoder), yuv420p tagged Rec. 709, AAC 320k at 48 kHz, `.mp4` or `.mov`,
  constant frame rate at the gallery's fps. Every frame is composited here (frame `n` is
  the picture at `n / fps` s; linear fades; later images over earlier over black) and
  piped raw to ffmpeg, so timing is ours, not the encoder's. Its length is the
  soundtrack's (the music and its rung-out tail) rounded up to a whole frame. Photos are
  read and scaled to fit (black bars) by ffmpeg, which also reads HEIC; one it can't
  read shows as black and is reported.
- **ffmpeg isn't bundled**: an H.264 encoder can't be shipped under the project's
  licence terms without patent and GPL questions (D4's spirit), and the Resolve package
  remains the no-dependency route. It's found via `KIBBLE_FFMPEG`, beside the app, the
  `PATH`, or the usual install folders; without it, the export says how to get it. A
  test encodes a short gallery and checks the size, rate, frame count and fades on given
  frames (skipped where there's no ffmpeg).

- **First image fade in and stretched final fade** (0.13.1, asked for): with Fade out
  only, `Slideshow::first_fade_in` fades the first image up from black (within its time,
  after its fade out); 0 is none. `stretch_final_fade` (Fade out, Fade in and out) makes
  the last image's fade out start where it would have and end on the soundtrack's last
  frame (the WAV's, tail included), so `shots::shots` now takes that end frame: the
  video's frame count, or the FCPXML's soundtrack length. The picture then reaches black
  as the reverb dies away rather than sitting black through the outro.

## D34 — Photos in an order set by hand (2026-11-25)

Asked for a way to set the photos' order for the exports (a strongest image first, not
the folder's listing): a Reorder images step in Plan and export opening a pane of
thumbnails to drag into order, saved on closing; no removing photos yet.

- **Stored by file name** (`Slideshow::arranged`, with `PhotoOrder::Custom`), so the
  order survives the folder being copied or moved, and a `.kibble` stays readable.
  `Slideshow::photos` is the one listing every export and the calculator use: the
  folder's photos in the names' order, any it doesn't name (added since) after, by name;
  names of photos gone are passed over. Choosing another folder clears it. Older
  documents open as before (empty is left out of the file).
- **Thumbnails** (`reorder.rs`): decoded on up to four background threads to 320 px (512 since D69) at
  most, turned as the camera's EXIF says, by the `image` crate (already in the build
  through eframe; JPEG, PNG, TIFF, WebP, BMP, GIF), or ffmpeg where it's there for the
  rest (HEIC, raw). The pane opens at once and fills in.
- **The pane** is a modal: tiles in rows (each tile a drag source; a line shows where a
  drop lands), a right-click menu and buttons for to the front or the end, arrow keys
  for the selected tile, Folder order to start again, Cancel or Save and close.

## D35 — Canopy and Tarn: two pastoral scores, new pads, drones and field sounds (2026-11-26)

Two briefs. **Canopy**: pastoral ambient electronica, serene and hopeful, beatless, about
60 bpm, D major or Lydian; warm analogue string-style pads with a slow four-second attack,
chorus and gentle detune; a soft low sine and triangle drone on the root and fifth,
slowly breathing; sparse electric piano and celesta phrases with long decay and plenty of
space; now and then a tape-wobbled glockenspiel; faint birdsong and wind; light tape,
soft reverb; sunrise in a forest. **Tarn**: warm pastoral ambient, nostalgic and
reflective, beatless, about 54 bpm, A Dorian; tape-keyboard breathy pads and a warm
filtered saw pad with long attack and tape wobble; a deep analogue drone on the root with
slight pitch drift; a soft felt piano playing sparse, simple motifs with long pauses;
distant reverb-soaked nylon guitar; faint crickets and breeze; tape, vinyl dust, wide
reverb; golden hour over a lake. Both: no drums, percussion or voices. Asked also to find
new pads and drones, synthesised or from SoundFonts. No instrument maker is named (the
brief's tape keyboard is "Breath Choir", "Tape Choir").

- **Lydian** (`Mode::Lydian`): added for Canopy, but not to `Mode::ALL`, so no other
  style, random recipe or test sweep meets it; the Score tab lists it after the four
  minor modes only while the chosen style is written in it. Canopy and Tarn set their
  keys as Return and Orbit do (`Style::key`: D Lydian, A Dorian); the key can be changed
  after.
- **New patches** (`patch.rs`): Dawn Strings (saws ±8-9 cents and a soft pulse an octave
  up, 4-4.5 s attack, filter opening with it; played through the ensemble), Breath Choir
  (a hollow pulse-and-sine tone with a layer of noise through a resonant, fully tracking
  low-pass, 7 cents of 0.55 Hz wobble and 7 of drift), Amber Pad (two saws ±11-12 cents
  behind a 520-600 Hz low-pass whose envelope takes five or six seconds to open, 6 cents of
  0.42 Hz wobble), Meadow Drone (a sine, and an octave down a sine and square through a
  380 Hz low-pass: a rounded, triangle-like tone; 25% tremolo at 0.08 Hz) and Loam Drone
  (saw and pulse into a 240 Hz low-pass, a sine an octave down, 14 cents of drift).
- **Found in the bundled fonts** and never offered before: the Ambient Electronic font's
  Warm Analog Pad, Airy Choir and Glass Pad (programs 88, 91, 89), and GeneralUser GS's
  variation banks: Orchestra Pad (8:48), Synth Strings 3 (8:50), Chorused Tine EP (8:4,
  offered as Chorused EP) and Bell Tine EP (12:4). No new font was added: these were
  already shipped and licensed (D4), and searching further afield for a font would need
  its licence checked and its checksum pinned first.
- All twelve are palette alternatives, trimmed to their roles (the slow-attack pads are
  measured in the level test's three seconds, so they read low there and carry larger
  trims), and left out of the other styles' choosing as `canopy::PASTORAL_SOUNDS`.
- **Field sounds** (City FX kit, synthesised, looping seamlessly, restarting on a seek):
  Crickets (126: seven crickets, each a chirp of three or four 24-38 Hz pulses of a
  3.9-5.3 kHz tone, repeated at its own rate, resting now and then; the far ones duller
  and quieter) and Breeze (127: low noise swelling in two slow gusts out of step, and a
  2.2-6.5 kHz band of leaves rustling with the cube of the gust).
- **Canopy** (`canopy.rs`): four bars a chord, every progression with the major II (the
  Lydian colour), the tonic as an add9 or major seventh, iii7, V add9, vi7. The drone
  holds root and fifth through every section and a bar into the next; its expression
  breathes on a three-bar sine. The piano's and celesta's phrases are drawn from three
  per seed (two to four notes, stepping, the last on the chord), so a piece's phrases are
  kin; the piano plays in a chord's first bar, the celesta answers in its third, each
  note gated by the layer's presence. The glockenspiel plays one or two notes in a
  chord's last bar; its wobble is pitch bend every demisemiquaver while it rings (a
  0.45 Hz sway and a 0.11 Hz drag, 15 cents at most): the tape over the mix (0.3) wobbles
  everything a little, this the glockenspiel much more. `canopy::wobble`, `phrases` and
  `realise` are shared with Tarn.
- **Tarn** (`tarn.rs`): i add9, IV add9, ♭III maj7, ♭VII, v7, four bars a chord. The
  felt piano is the GM grand cut at 1.9 kHz, played softly; it plays one motif (three
  times in four) or another, its second note now and then a step away, then rests
  through the chord. The guitar's broken chords (root, fifth, octave and the chord's own
  third, three-quarters of a beat apart) are far off: low and high cut, 0.85 reverb.
  The Cloud reverb, a half-note echo with wow, tape at 0.5.
- **Level**: Canopy about -16 LUFS (peaks -1.2 to -3.6 dBFS), Tarn about -16.8 (peaks
  -1.1 to -2.7) over six seeds at 48 bars. The pads were first 12 dB over the piano:
  turned down and the keys, bells and field sounds up. The other eighteen styles' notes
  are unchanged (fingerprints of 1,800 pieces identical to 0.13.2's).

## D36 — Ambience as beds, more from the dials, a panic button, VU meters (2026-11-26)

Asked (after hearing Canopy and Tarn): the tape hiss far too present, to be very subtle;
the field sounds (hiss, crickets, birds, rain…) not tracks but options with their own
levels, a separate kind of track for background ambience, per score; more variety from
New notes and much more from the density and complexity dials (changing intervals or the
scale's use), so more than one or two settings of each score are useful, rather than more
scores; the panic button at the far left with the transport, red, an exclamation mark;
the level controls to look like VU meters, red over 0 dB, amber under, green under that,
after a standard.

- **Beds** (`ambience.rs`, `Track::ambience`): each bed is a track holding one sound of
  the City FX kit, so the engine, timeline, render and MIDI export need nothing new. Chosen
  over a separate list of sounds in the project (which would have needed its own mixer
  channel, meter and chase in the engine). The fourteen kinds (`BEDS`): rain (any of the
  nine), thunder, machinery hum, neon buzz, tape hiss, vinyl crackle, radio static,
  birdsong, playground, crickets, breeze, engine throb, life support, ticking. Score
  effects (risers, booms, braams, metal, grains, drones, hull groans, pipes, timpani, steam,
  scrapes) stay music.
- **No style was rewritten**: `compose::finish` calls `ambience::adopt`, which splits each
  City FX track by bed (a copy of its strip, expression and bar levels for each, so the sum
  is the same), leaves the effects on the track (named Effects if it was City) and puts the
  beds after the music. A test compared 1,080 pieces of every style with 0.13.2's: every
  music track's notes, controllers, strip and sound identical, and the City notes the same
  set. (It found that Momento and Noir could choose the electric pianos added in D35 for
  their keys: they're now left out of that choice too, so D35's claim that no other style
  changed now holds for sounds as well as notes.)
- **Opening older files** (`Document::load` → `adopt_opened`): the same split; a piece that
  was unedited is still unedited (its fingerprint taken again). `fingerprint` leaves the
  beds out, so switching one on or off or adding one isn't an edit.
- **Kept through new notes**: a new piece in the same style (New notes, New piece, a new
  key, Write again, a tempo change) keeps the beds as set: the same set, each at its level
  and switch (`ambience::keep`). Another style brings its own. Section rewrites leave the
  beds alone. Callers now say whether the style is the same, since the Score tab writes
  the new style into the recipe before the piece is written again.
- **In the app**: the track list, the roll's overview, its ghosts, the section menu's
  tracks and the mixer leave the beds out; the selection never rests on one. Under the
  track list (always in view) an Ambience panel: each bed's lamp (on/off), name (rain: a
  menu of the nine), level slider (-40 to +6 dB), small meter and ×; **+ Add** with the
  kinds not there (none in Noir, D18). The City role leaves the + Add menu for tracks. The
  Effects track shows "Score effects" where the rain menu was.
- **Tape hiss** made 10.5 dB quieter in the kit itself (0.2 to 0.06 of the kit's level),
  so every style that uses it (Derelict, Nebula, Cinder, Filmstrip, Tarn) gets the faint
  version; the kit test's "not silent" floor moved from 0.1 to 0.03 for it.
- **The dials** (`shape.rs`), now knowing the piece's scale (`scale_of`: the recipe's key
  and mode, else the seven pitch classes most used):
  - complexity below 0.3 bares chords to their bass and the fifth above it in the top's
    octave (all chords by 0), as well as thinning them;
  - above about 0.62 it colours chords with the scale's next third above the top (a
    seventh or ninth, every chord at 1); above 0.6, a melody (single notes, median at or
    above A3) gets a third below in the scale on some notes (never a bass line); above 0.7,
    passing notes of the scale halfway through leaps of a third or more with a beat or more
    between, as well as the octaves as before;
  - density below 0.3 lets what's left ring on to the next note kept (up to two bars);
  - above 0.5 more and more of a chord's restrikes are an arpeggio (up, down, or up and
    down, chosen per chord) instead of the whole chord.
  All decided by hashes of where the notes are, as before. A test checks seven settings of
  one Canopy piece all play different notes.
- **Vary dials** (Score tab, on by default; `shape::vary`): New notes and New piece turn
  each track's dials somewhere new (a third of the time straight up, else 0.15 to 0.88),
  leaving drones, effects and beds straight up. Off, a new seed keeps the dials as set; a
  piece written again in the same style keeps them anyway (`keep_dials`; they used to
  return to straight up).
- **Panic**: the first control of the transport, a red rounded button with a white "!";
  it now stops playback (or ends a take) as well as silencing every voice and clearing the
  reverb, echo, ensemble and tape (`App::panic_stop`).
- **Meters**: no IEC or EBU document found defines colour zones for a digital meter
  (IEC TR 60268-18 sets the scale, 0 = full scale, not colours; the K-system puts green
  below its 0 and yellow above); the zones follow EBU R68's alignment: green below
  -18 dBFS (0 VU), amber from there, red at 0 dB, taken as -0.5 dBFS since nothing here
  passes full scale (the mixes' ceiling is 0.95). Drawn as lamps (a gap every 3 points),
  each zone faint beyond the level so the scale reads in silence; the same on the
  mixer, the track list and the beds. Faders' grooves carry the zones: red over 0 dB.
- **Level**: the demo -14.7 LUFS, Tarn -16.9 (about the same without the hiss), Tarn with
  every dial at an extreme -17.4; peaks -1.2 to -2.9 dBFS.

## D37 — Images with the chords; compact ambience rows (2026-11-27)

- **The problem**: on bar lines the gallery chose the nearest whole bars to the time asked,
  often three (12.9 s at 56 bpm), and following the accents could pick any count; three-bar
  images over four-bar chords and phrases feel like a waltz across the beat. Some
  styles also change chord every three bars at some tempos (`chord_bars` rounds seconds
  to bars), so even four-bar images could cut across them.
- **With the chords** (`Slideshow::by_chords`, the default for a new gallery; older
  documents, without the field, keep their mode): each image is the score's chord length
  (`compose::chord_bars_at`: the styles with their own modules keep theirs; a piece not
  composed counts a chord a bar) times 1, 2, 4, 8 or 16, or a half or quarter of a long
  chord (`phrase_choices`), the one chosen if it keeps to the chords, else the nearest the
  time aimed for (the longer on a tie). The intro rounds up to whole chords (or whole
  images, if shorter) so every change lands on a chord change or halfway through one.
  Exact seconds or bars per image, if set, come first (`Slideshow::chords`). The tempo
  offered for the time aimed for is one at which the chords still fit the images
  (`Grid::at`).
- **Square phrases** (`Recipe::square`, off by default and left out of files when off, so
  every piece written before is unchanged): `chord_bars` takes the nearest of 1, 2 or 4
  bars (log scale, no more than the style's most). The gallery offers it when the chords
  come in threes or sixes; the piece is written again with its sections moved to whole
  chords (`snap_plan`), sounds, dials and beds kept; ⌘Z undoes it.
- **Ambience rows**: M to mute (the lamp read as decoration); short rain names
  (`RainKind::short`); a long name scrolls slowly to its end and back while hovered
  (`mixer_ui::marquee`); the slider and its dB readout replaced by the mixer's fader lying
  down (`mixer_ui::hfader`): the zones in the groove, the level as a thin VU strip along
  the top, marks at -40, -18, -6, 0 and +6, down to silence at the far left.
- **CLI**: `--with-chords`.

## D38 — A new tempo keeps every note in its place (2026-11-27)

- **The bug**: setting the tempo (from the gallery's calculator, or anywhere) writes an
  unedited piece again at the new tempo, and the composer chooses some things in seconds:
  the chords' length in bars (`chord_bars`), the bells', bass's and plucks' subdivisions,
  an ending's last swell. Nocturne from 66 to 46 bpm: its brass and strings went from two
  bars a chord to one, 40% busier, while every other part slowed by 30%; heard as the
  instruments slowing at different rates.
- **Fix**: `Recipe::written_at`, the tempo a piece is written for (0: the one it plays
  at; left out of files when 0). When only the tempo changes on an unedited piece, the
  app keeps it (`compose::at_any_tempo`), and `compose_plan` writes the notes at that
  tempo and plays them at the new one: the same notes and controllers in ticks, every
  part slowing or quickening together, the piece still unedited. Plans and
  `chord_bars_at` read the same tempo, so the gallery's chords stay true. A new style,
  New notes, New piece and square phrases start again from the tempo played at. An
  edited piece already kept its notes.
- **Playhead**: at a new tempo the engine is moved to the same beat, not the same second
  (it used to jump to another bar mid-play).
- A test writes every style again at 0.62×, 0.8×, 1.25× and 1.5× its tempo and finds
  every note and controller unchanged.

## Open

- Bake the factory patches into a `Kibble-481-Synths.sf2` (as midigen's `make_soundfont.rs` does)
  so exported MIDI sounds like the app in any DAW.
- Tempo changes within a piece; per-note pitch curves (MPE); automation of synth parameters.
- Ken Burns moves on gallery stills in the FCPXML.

## D39 — First fade in for in and out; the video's companions; no outro (2026-11-28)

- **First image fade in** applies to Fade in and out too: the first photo's own fade up
  from black, in place of the others' fade in. `first_fade_in` 0 means "as the others"
  in both modes (fading out only, the others cut in), so older documents are unchanged.
- **The HD video saves its MIDI file and cue list** beside it (`video::companions`:
  `<name>.mid`, `<name>-cues.csv`, the Resolve export's cue format), so a finished video
  can be traced back and its score imported again. Only after the video is made; a
  failure to write either is reported, the video kept.
- When the fades are longer than an image they're shortened alike, but the first image's
  own fade in comes first, in full, up to its length less a quarter of it (or the others'
  fade out if shorter); its fade out takes what's left. The Timing panel warns when the
  fades don't fit, giving the lengths they become.
- **The outro can be 0 bars**: the last photo runs to the music's end. The reverb tail
  still follows (in black, or under a stretched final fade); the shortest generated piece
  stays five bars.

## D40 — 4K video (2026-11-28)

- The video export comes in two sizes, `VideoSize::{Hd, Uhd}` (1920×1080, 3840×2160),
  kept as the gallery's `video` so a document remembers its last; both buttons (Export
  menu, Plan and export) set it and export. Same schedule (`shots`), so timings are the
  same at either size; Rec. 709 SDR, H.264 (x264 at CRF 17, or the system encoder at
  60 Mb/s for 4K, 16 Mb/s for HD). The Resolve FCPXML stays a 1080p timeline (Resolve
  scales it to any project).

## D41 — The output pauses when idle, so the Mac can sleep (2026-11-29)

- Core Audio holds a PreventUserIdleSystemSleep assertion while any output stream runs,
  and the engine's stream ran from launch to quit, so an open Kibble-481 stopped the Mac
  idle-sleeping. `audio::Audio::tick` (each frame) pauses the cpal stream after
  `IDLE_SECS` (10 s) with the transport stopped and nothing above -100 dBFS out (the
  callback marks the last audible block); every command, through `Audio::send` or the
  live `Tx` the MIDI thread uses, marks it wanted and starts it on the next frame. The
  first note after a pause may come a frame late; nothing else changes.

## D42 — A macOS menu bar: Preferences and About (2026-11-29)

- The app menu is our own (`menu.rs`, the muda crate, macOS only): About Kibble-481,
  Preferences… (⌘,; macOS retitles it Settings…), Services, Hide, Quit, and a Window
  menu. Its events reach the window through a channel and a repaint. On other systems
  the File menu carries Preferences… and About.
- About leaves the top bar's ⓘ button for the menu, as Mac apps do.
- Preferences (`prefs.rs`) holds app-wide settings in `Settings`. The first, **Sleep
  priority** (`sleep_priority`, on by default, since a Mac kept awake was the complaint),
  allows D41's idle pause; off, the output never pauses.

## D43 — The Guide, and a File menu in the macOS menu bar (2026-11-29)

- The Guide (`guide.rs`, Help › Kibble-481 Guide, ⇧⌘?; the File menu elsewhere) shows
  the README's sections about using the app, read at build time: one text to keep, so the
  guide can't drift from the README. A small reader turns paragraphs, list items,
  subheadings, **bold** and `code` into egui text; code blocks are left out. A test fails
  if a section it wants is renamed.
- The macOS menu bar gains File: what the window's File and Export menus hold, plus
  choosing the gallery's photos, with Open Recent rebuilt when the recent files change.
  ⌘O, ⌘S and ⇧⌘S belong to the menu there (the window's own handling of them is off on
  macOS, so nothing happens twice). The window's File and Export menus stay for now; what
  to keep in both is a later decision.
- The roll takes scroll and zoom only when its layer is the one under the pointer, so a
  window (About, the Guide) or a menu over it scrolls alone.

## D44 — Glassmere and Quiet Hours: two soft piano and drone scores (2026-12-01)

Two briefs, both sparse and beatless around a single piano line over a drone, with no
percussion, no field recordings and very little ornament. **Open Water**: calm, spacious,
quietly cinematic, a slow aerial shot over still water at first light; about 58 bpm, E♭
major or F Lydian; one soft warm string-machine pad (4 s attack, long release, light
chorus, low, no shimmer); a pure low sine-and-triangle drone on the root with the fifth now
and then, its filter breathing over about 40 s; a close, felted solo piano in slow single
notes and the odd open fifth or octave, two- or three-note motifs repeating with small
changes and long silences; heavy airy reverb with a long pre-delay; optionally a far-off
high note once or twice; notes ringing and overlapping, no regular rhythm, phrases
drifting rather than resolving. **Quiet Hours**: intimate, reflective, a lamp-lit room
late at night; about 50-54 bpm, D minor or A Dorian; a breathy tape-flute pad slightly
uneven in pitch, very long attack and release, low-passed; a deep warm analogue drone
on the root with slow pitch drift, a touch more present; a very close upright or felt
piano, slow simple intervals and a lone line in the middle register, tape wobble and
saturation; optionally a low cello swell once or twice; phrases trailing off, a few
notes late.

- **Names**: the first is called **Glassmere**, since "Open Water" is a film's title
  (D3). Quiet Hours keeps its name.
- **Keys**: F Lydian (the Lydian Canopy brought in; there is no major mode) and D minor
  (A Dorian is Tarn's key, so the minor keeps them apart). Set by `Style::key`, as
  Canopy's and Tarn's are.
- **New patches**: Still Drone (a sine, and a rounded pulse-and-sine through 420 Hz, on
  the same note, no tremolo, slow 7-9 s attack; the 40 s breath is CC74 from the score)
  and Tape Flute Pad (sine and a hollow pulse through 1.1 kHz, a resonant band of
  breath, 5.5-6 s attack, 7 s release, 9 cents of 0.37 Hz vibrato and 9 of drift; the
  older Tape Flutes is a lead). Both are palette alternatives, level-matched (trims
  -1.5 and +4.1 dB), and in `canopy::PASTORAL_SOUNDS`, so no other style chooses them.
- **Glassmere** (`glassmere.rs`): four bars a chord over I add9 or maj7, the major II,
  vi7, iii7, V add9. The piano plays one of the seed's three phrases (`canopy::phrases`),
  one most often, a note moved a step or the last left off now and then; nearly half
  end a scale step above the chord; each note 1/8 beat early to 1/6 late; after each,
  two to four bars of silence. The glass (GM Bowed Glass) is one or two three-bar notes
  in the Night shift, swelling in and out on CC11. Cloud reverb at 0.9 with pre-delay
  0.45 (about 110 ms extra), tape at 0.12.
- **Quiet Hours** (`quiet_hours.rs`): four bars a chord over i add9, VI maj7, III, VII,
  iv7, v. A third of the piano's turns are an interval, the rest a phrase whose last note
  is often dropped; a quarter of notes are 1/8 to 1/3 of a beat late; the piano wobbles by
  pitch bend while it rings (`canopy::wobble`, 9 cents) under tape at 0.5. The cello
  (GM) swells once or twice, three bars, in the Swell or Night shift. A smaller, dark
  hall.
- **Not done**: the brief's audible hammer and pedal sounds; the bundled grand piano
  has none, so the piano is the grand, cut and played softly.
- **Level**: Glassmere about -18 LUFS (peaks -1.2 to -2.6 dBFS) and Quiet Hours about
  -20 (peaks -0.6 to -4.0) over six to eight seeds at 48 bars; a soft piano has a high
  crest factor, so they sit lower than Tarn rather than clip. The other twenty styles
  are unchanged: 600 pieces' fingerprints and sounds identical to 0.14.5's.

## D45 — The styles in groups (2026-12-01)

- Twenty styles in one list had grown long. `Style::FAMILIES` puts each in one of six
  groups, by what they share rather than when they were added: **City noir** (Nocturne,
  Pursuit, Blackout, Momento, Noir, Overcity, Vigil), **Orchestral** (Homeward, Return,
  Chamber, Derelict: a theme carried by an orchestra), **Electronic** (Nebula, Orbit,
  Cinder, Filmstrip), **Drone** (Strata, and Lumen and Mantra when a piece is in one),
  **Pastoral** (Canopy, Tarn) and **Piano & drone** (Glassmere, Quiet Hours). A test
  keeps every style in exactly one group.
- The Score tab's Style strip takes the panel's full width, the groups in order in as
  many columns as fit (two to four, about 118 points each), balanced by height
  (`panels::style_columns`); the Key strip moves under it, full width too.

## D46 — Deep Field: a space drone score, ten minutes long (2026-12-03)

The brief: floating in the dark between stars, quiet and weightless, something vast just
out of view, soothing rather than frightening, well away from the noir end; as long as
the generator allows (8-12 minutes or more), change over minutes, nothing sudden, layers
appearing and fading almost unnoticed; no perceptible tempo (about 40 bpm, no pulse); D
Aeolian or Phrygian, suspended and unresolved, mostly root and fifth; a slow-attack
glassy analogue pad (heavily low-passed, softly detuned saws, 6-10 s attack, very long
release) with an airy choir or bowed-glass layer very low above it; a deep sub drone,
sine under a filtered triangle or saw, a filter sweep over 60 s or more, the fifth fading
in and out; sparse single notes or intervals from a soft bell or sine, far apart; a slow,
wide, smooth shimmer and gentle granular dust; a low breathy hum; optionally a slowly
rising or falling tone no more than once every few minutes; no attack, everything legato,
no repetition that implies a beat.

- **Length**: `Style::bars` sets it on choosing the style (100 bars, ten minutes at 40
  bpm), in the app and as the CLI's default; the length can be changed after, up to 400
  bars (40 minutes).
- **Time**: chords of eight bars (48 s), counted through the piece rather than the
  sections, each held two bars into the next. The drone, its fifth (Depth) and the hum
  are each one note from first to last, so nothing in them starts again; the fifth fades
  in and out on a 230-second wave, the drone's filter sweeps on a 70-second one, the
  hum's wanders on two. Expression moves at most 4 a quaver (the other styles allow 8).
  The signals come 20 to 70 seconds apart, in seconds, not beats, so they fall on no grid;
  the transmission first after 150-210 s, then every 180-300 s, gliding two semitones
  into its note (pitch bend) over 24-32 s.
- **Harmony**: D Aeolian (`Style::key`), on open chords: the bare fifth, sus2, sus4, ♭VII
  sus2, ♭VI with its fifth and third high, the bare fourth; it opens and closes on the
  bare fifth. Most notes are the root or fifth (a test).
- **New patches**: Void Drone (a sine an octave down under a pulse-and-saw through 300 Hz;
  9-11 s attack, 9 s release), Dark Glass Pad (two saws ±7 cents behind 480-560 Hz
  low-passes, 8-9 s attack, 9 s release: the synth's tests want every patch silent 12 s after
  its notes end; the reverb carries the tail on), Far Signal (a sine with a faint,
  harmonic FM overtone an octave up, in tune for the bells' test; 2.5 s attack, 9 s
  release) and Deep Hum (noise through a resonant 260 Hz
  low-pass over a sine). Level-matched in the palette; kept out of the other styles'
  choosing (`deep_field::DEEP_FIELD_SOUNDS`). The starlight is the Ambient Electronic
  font's Airy Choir, 15 dB down; the dust is the City FX kit's Glass Grains, dulled to
  3 kHz and drowned in reverb, a cloud or two a chord.
- **Space**: the Black Hole reverb at 0.95, shimmer 0.3 an octave up, slightly detuned,
  dark (tone 0.35), slow motion; a little echo; no tape.
- **Grouped** with the drone scores (D45).
- **Level**: about -16.8 LUFS (peaks -1.6 to -2.5 dBFS, loudness range about 5.4 LU) over six
  seeds at 100 bars (after shortening the releases, seed 1 measured again: -16.8, -1.4).
  The twenty styles 0.14.5 had are unchanged (fingerprints and sounds
  of 600 pieces identical to 0.14.5's).

## D47 — Mashups: two or three styles as one piece (2026-12-03)

Asked for a mashup feature: switched on in the Score tab, pick two or three scores and
generate a mashup of them; mashups saved in a new pane under the styles.

- **In the recipe**: `Recipe::with` holds one or two more styles (none for a single
  style; left out of saved files then, so older files and pieces are unchanged), the
  lead staying `style`. So a mashup is a composed piece like any other: saved in
  `.kibble` files, written again at a new tempo, length or sections, given new notes
  (each style its own seed, from the piece's) and fingerprinted as untouched.
- **Writing** (`mashup.rs`): the lead is written as it would be alone, note for note;
  each other style is written to the lead's sections, tempo and metre, in the tonic
  nearest the lead's whose scale shares the most of its notes (the lead's own tonic if
  they differ by at most one note), since the styles' own modes are fixed: so two
  diatonic styles always share all seven notes or six. Its tracks get " · Style" after
  their names; its beds of ambience join unless the lead has one of the same name. Its
  tracks keep their own level against the lead's master (strip gain moved by the
  difference of the two styles' master levels), and the whole is 1.5 dB down per
  extra style. Six mashups measured -16.6 to -19.0 LUFS, peaks -1.1 to -3.5 dBFS.
- **Turns**: each section has a leader, the lead for the first and last and the others in
  turn between; a style leading plays at full level, the lead under another at 72 (about
  -5.7 dB), the others at 56 (about -10 dB), with two-bar crossfades: all drawn as the
  tracks' bar levels (D16), so they can be edited. Chosen over layering everything at
  once (a muddle with drums, two drones and two pads) and over cutting between styles
  (abrupt).
- **The app**: a **Mashup** switch at the top of the Style pane; while on, the styles are
  picked in order (numbered) instead of chosen, and **Make mashup** writes them. Changing
  the set of styles counts as a change of style (new sounds, the chord length from the
  tempo again) and draws the turns afresh: bar levels are kept by track name only while
  the styles stay the same and, for a mashup, the sections too. New piece keeps the
  styles. The **Mashups** pane (under Style, above Key) saves the current mashup by its
  title (the same name replaces it) with its recipe, tempo, metre and length, kept in
  the app's settings; clicking one makes it again. The command line: `--with`.

## D48 — The settings drawer; many mashups saved (2026-12-03)

- Asked: the right-hand panel as a drawer that slides in and out from the side, its
  control on the vertical edge. The inspector is egui's collapsible side panel
  (`show_collapsible`: it slides toward the window's edge; dragged narrower than its
  330-point minimum it closes), and a 16-point full-height strip beside it
  (`widgets::drawer_handle`) is the handle: a grip and a chevron pointing the way it will
  go, highlighted on hover, a click toggling it. The strip stays when the drawer is
  away, at the window's right edge. `Settings::drawer_open`, on by default, is
  remembered.
- Asked: multiple mashups saved and recalled. Saving replaced a saved mashup of the same
  name (the piece's title, which New notes can keep); now every save adds one, the name
  numbered if taken (`app::save_mashup`), and only the same mashup (recipe, tempo, metre
  and length) is refused, naming the one it matches. A saved mashup is lit while the
  piece is it.

## D49 — The command line in the Guide (2026-12-03)

- Asked whether the docs have good command-line examples: the README had a list of
  commands and options, no more. Its Command line section is now worked examples, each
  checked against the tool (the sample output is a real run), with every option the
  help lists, where the tool lives on each system, and a batch loop for zsh/bash and
  PowerShell.
- The Guide shows that section, and the settings drawer's: code blocks are now shown
  (monospace, selectable, scrolling sideways when long) rather than left out; the
  opening's build commands are still left out, being for developers.

## D50 — Sunreel: golden, swung, in a major key (2026-12-03)

The brief: bright, golden, uplifting, a late-summer morning drive or sunlit montage, rich
but never crowded, hopeful and gently nostalgic, with a worn, analogue warble; 84-90 bpm,
a relaxed, slightly swung half-time feel; E♭ or F major with major sevenths and ninths,
one or two chords a bar; two electric pianos (a warm Rhodes-style lead in wide maj7,
add9 and sus2 voicings with gentle tremolo, a softer Wurlitzer- or DX-style piano under it,
panned apart); an electric harp's short rising and falling arpeggios and glissandos as
highlights, with chorus and delay; a Juno- or Solina-style string pad with a faint airy
layer; a round bass on the root and fifth, walking now and then; soft, dusty, sampled
drums (kick on one and three, a muted snare or rim behind the beat, brushed hats or
shaker swung, no fills); a few cents of tape warble on the pianos, pads and harp, tape,
vinyl dust, a medium hall; loose, behind the beat, phrases rising and resolving upward.

- **Name**: none was given; Sunreel (a sunlit reel of film).
- **Major**: `Mode::Major`, added as Lydian was (not in `Mode::ALL`, so no other style or
  random recipe meets it; the Score tab shows it with the style). E♭ major by `Style::key`.
- **Chords**: I maj9, IV maj9, vi9, ii9, iii7, V9sus and V add9, four bars round, a chord a
  bar; in a phrase's last bar, half the time, the fifth lifts it home on beat three
  (`chord_secs` 2.8 s, one bar). It ends on I maj9.
- **Sounds**: the tine piano is GeneralUser GS's Chorused Tine EP (8:4), its chorus the
  motion in place of tremolo (a SoundFont can't add one, and controller tremolo would be
  too coarse); the glass piano is its FM electric piano (0:5); the drums its Brush kit
  (128:40: kick 36, side stick 37, brush 38, hat 42, shaker 82); the bass its finger bass;
  the pad Dawn Strings (D35); the air the Ambient Electronic font's Airy Choir. New: **Sun
  Harp** (a sine and a soft saw with a closing filter, 12 ms attack, 3 s decay, a faint FM
  overtone an octave up), level-matched (-5.1 dB) and kept to Sunreel
  (`sunreel::SUNREEL_SOUNDS`).
- **Playing**: the tine chords are voiced wide (the root low, then seventh, third, ninth
  and fifth at least a third apart), rolled 14 ticks a note, held a beat into the next
  bar; in the groove, struck again softly on the and of three. In most phrases' last bar
  three notes step up the scale into the next chord's top voice (the upward lift). The
  glass piano holds the third, seventh and ninth; the pad holds the root, fifth, third and
  seventh, a note the last chord shared ringing on rather than struck again. The harp's
  flourishes (a rising arpeggio of five to seven chord tones in semiquavers, a quarter of
  them falling, or a nine-note glissando in demisemiquavers) come two to four bars apart.
  Everything is 4 to 30 ticks behind the beat; the swung quaver falls three-fifths of the
  way through the beat; the backbeat 24 to 40 ticks late. The beat stops two-fifths of the
  way into the last section. The warble is `canopy::wobble`: 5 to 7 cents.
- **Level**: about -16.6 LUFS, peaks -0.6 to -1.4 dBFS over six seeds at 48 bars (before
  the master came down half a dB). The twenty-three styles before it are unchanged (690
  pieces' fingerprints and sounds identical to 0.15.0's).

## D51 — A random mashup (2026-12-03)

- Asked: a randomiser on the mashup button. **🎲 Random mashup**, above Make mashup while
  Mashup is on, picks two styles (65%) or three, all different and all offered
  (`mashup::random_styles`), sets them as the numbered picks, and writes them with a new
  seed: the lead sets its tempo, key and (for Deep Field) length as Make mashup does. Any
  styles may meet, a fast beat with a drone included: the turns (D47) keep one leading at
  a time, and the picks are left showing to change by hand.

## D52 — Tidier gallery and score panels (2026-12-04)

- **Fades in half seconds**: Fade in, First image fade in and Fade out move in half
  seconds, like Aim for, and stop half a second short of it (a fade can't outlast the time
  an image is aimed to be on screen). Values saved finer are rounded to the half second.
- **Plan and export said things twice**: the calculator keeps the photos, each image's
  time, what the score holds and what the photos need; the plan keeps only where the
  images fall (the transition, intro, images' end, outro, the soundtrack). The plan counts
  its images only when the score can't hold every photo, and the calculator's "Lengthen
  the score" says how many photos would go unused.
- **Leave mashup**: a button under the Mashup switch, whenever it is on or the piece is a
  mashup, writes the piece again as Nocturne at Nocturne's tempo. Switching Mashup off
  and choosing a style still works; this is the evident way out.
- **Landscape**: the style group Pastoral (D35) is now called Landscape, for now. Its
  styles, Canopy and Tarn, and `canopy::PASTORAL_SOUNDS` keep their names.
- **Write again stays**: asked whether it was redundant. It is the only way to throw away
  hand edits and get the piece as composed back, with the same seed, tempo and sections
  (New notes changes the seed; undo only goes back step by step), so it stays. It is
  greyed out until the piece is edited.
- **Pachinko is one module**: units A and B and their routing sit in one outlined box
  headed Pachinko, rather than looking like three separate effects.

## D53 — Taking a section out never silences the rest (2026-12-04)

- Seen: in Deep Field, taking the intro out took the drones out of every other section.
  A drone is one long note struck in the intro and held to the end, and every way of
  taking out or rewriting a section dropped the notes *struck* in it, however long they
  were held.
- Now, in every style, a note struck in a section and held on past its end keeps the
  part after it, starting where that section was: when a section is taken out
  (`Project::delete_section`, or × in the arrangement of an edited piece), when it is
  shortened (`rearrange_with_notes`: one struck in the bars cut off sounds from the next
  section's start), and when it is written again (`Track::replace_span`: the tail joins
  the new section's note of the same key, so the drone isn't struck again). The rest of
  the score stays as it was, so an intro can be trimmed to two bars or taken out.
- A note held over a shortened section's end now ends the same distance into what
  follows (before, it kept its length and so ran further into the next section).

## D54 — A quick preview video (2026-12-04)

- Asked: a very quick video export, to see what the full render will look like, the
  soundtrack's quality unchanged. `VideoSize::Preview` is 854×480 (16:9 at VGA's
  height), encoded by x264 at `veryfast`, CRF 23 (3 Mb/s with the system encoders),
  at the gallery's frame rate, so every change and fade lands on the frame it will in
  HD. The soundtrack is rendered and muxed exactly as for HD and 4K.
- In the app: **Export quick preview video…** in Plan and export, beside HD and 4K, and
  **Gallery as a Quick Preview Video (480p)…** in the Export menu; the file is named
  "… preview.mp4". The gallery keeps HD or 4K as its choice (a preview isn't saved in
  the document, so the command line's `video` without a flag still makes the real one).
  From the command line: `video … --preview`.
- Measured, 12 photos of 4000×3000 over a 130 s piece with crossfades: 18.7 s for HD,
  8.4 s for the preview, of which about 4 s is the soundtrack (the same for both).
- (2026-12-04) The three sizes sit together under **Export video** at the foot of Plan and
  export, apart from the Resolve export: each a tile with a badge as on video gear, **SD**
  (PREVIEW), **1080** (FULL HD) and **4K** (ULTRA HD), smallest first, with what it is for
  and its pixels under it.

## D55 — Help text lives in the Guide (2026-12-06)

- Explanations of how things work belong in the README, which the Guide shows (D43), not
  as paragraphs in the panels. The panels show state and short labels; hover help stays
  as it is.
- Moved: the score's Composed / Edited by hand explanation (now a one-word status,
  hover pointing to the Guide), the Resolve import steps, the tracks list's
  how-to, the drum kit note, the Reorder pane's instructions and Sleep priority's
  paragraph in Preferences. Kept: messages that report numbers or state for this piece
  (the calculator, the plan, the gallery's chord and intro notes, mashup picking).

## D56 — The tail ends when it can't be heard (2026-12-06)

- A soundtrack, its stems and a video (as long as its soundtrack) used to ring on until the
  tail fell below -84 dBFS: in the long halls of the drone and space styles that was up to
  half a minute of near-silence (Deep Field: 32 s after the music, below -40 dBFS after 3 s).
- Now the tail ends two seconds after its last sample above -50 dBFS, faded over those two
  seconds with a smooth curve. The music itself is never shortened.

## D57 — A .kibble is a zip archive (2026-12-06)

- A `.kibble` was one JSON document. It is now a zip holding `kibble.json` (the format, 2;
  the app; the gallery's folder relative to the archive), `project.json`, `gallery.json`,
  `soundfonts.json` (each font the tracks play: its name, where it was, and where relative
  to the archive) and `score.mid` (for other software; opening reads `project.json`, which
  holds what MIDI can't). It is written beside the target and moved into place, so a failed
  save never leaves half a file. A zip because every system opens one, the app reads it as
  one file, and anyone can look inside.
- Opening loads the SoundFonts the tracks play that aren't loaded, from where they were or
  relative to the archive. A track whose font still can't be found plays the sound the
  piece's style gives that part (the role's usual sound if there's no style or it is also
  missing; a synth last), keeping its volume, and a message with **OK** lists the fonts and
  tracks. The document counts as changed then, so saving keeps the new sounds.
- Relative paths are written with `/`, which macOS and Windows both read, so a folder of
  photos and fonts beside the `.kibble` travels between them. Absolute paths from one
  system don't resolve on the other.
- JSON documents (before 0.15.5) and `.ddream` files open as before. A newer format than the
  app knows is refused with a message to update.

## D58 — Every bed of ambience runs the whole piece (2026-12-06)

- Beds were the notes the style wrote (Derelict's ticking only in the Intro, Neon and part
  of the Fade; its engines and pump winding down; the neon from the second section) or,
  when added, held to the end as the piece was then, so they stopped early once it grew.
- Now `ambience::fit` makes every bed one note from the first beat to the music's last bar
  (worked out without the beds, so one never holds a shortened piece open), at the loudest
  the style had it; the level and switch are the person's. It runs after composing, on
  opening, when a bed is added, and in the app whenever the piece changes. Thunder keeps
  its claps (inside the piece); a second kind of rain the style added stays as written.
- The ticking is a one-shot tick played on every quarter note (the bpm shown), counted
  again from each bar line so odd metres don't drift, the beat after softer (a tock), in
  place of a four-second loop ticking at 120 a minute whatever the tempo.

## D59 — Tick tock and tick tick (2026-12-06)

- 0.15.5 put the ticking on the beat but lost the tock: every beat was the same 3.1 kHz
  tick, the next only softer. The tock (2.3 kHz, as the old loop had it) is back, and the
  even tick is kept as a second bed: **Tick tock** and **Tick tick**.
- Every key of the City FX kit is taken (rain kinds fill 108–115, the pitched sounds whole
  octaves), so the tock is a velocity layer of the ticking's key, as samplers do: a note
  at velocity 64 or more plays the tick, a softer one the tock. The ambience plays ticks at
  100 and tocks at 56; the two samples are levelled so each sounds as loud as the old loop
  did, the tock a little softer.
- A ticking track is a tick tick when every note is a short, firm tick; anything else (a
  tock, or the held notes a style writes, or a file from before) is a tick tock, so
  Derelict and older files have their tock again. Keys in MIDI files are unchanged.

## D60 — A compressor on every track (2026-12-09)

- Asked for: a compressor per track, against a mixing checklist (vocal 2–4:1, 3–6 dB off,
  10–30 ms attack, 50–150 ms release; bass 4:1; kick and snare 4:1 with a slow 20–30 ms
  attack; never more than about 6 dB of gain reduction).
- Each strip has one (`Strip::comp`, `effects::Compressor`), after the cuts (the
  checklist's order: high-pass, then compression) and before the fader, the bar levels
  and the sends, so automation and reverb follow the compressed sound. Stereo-linked on
  the louder side's peak, a 6 dB soft knee, the level rising at once and falling at the
  release, the reduction coming in at the attack; make-up after.
- The 6 dB limit is built in (`MAX_REDUCTION_DB`): the reduction stops there however far
  over the threshold the level goes, rather than being a warning to act on.
- Off by default, so every style's mix and the demo's loudness are as they were; turned
  on, it starts from its role's settings (`Comp::for_role`: lead and answer 3:1, bass 4:1,
  drums 4:1 slow attack, the rest 2:1), each at -20 or -18 dB threshold. The dials point
  straight up at those settings. Styles don't turn it on yet.
- A meter by the switch shows the reduction (`Shared::take_reduction`). Saved in the
  project (left out of the file while unused, so older versions read it); not in MIDI.
- The rest of the checklist (gain staging to -18 dBFS RMS, a mud cut at 200–400 Hz,
  de-essing, sends with pre-delay and filtered returns, group buses with bus compression,
  mono and A/B checks) is outside this change.

## D61 — Mistlight (2026-12-16)

- Asked for: a calm, comforting ambient drone for a gallery of black-and-white, foggy
  landscape photographs: warm, slowly evolving pads and deep drones under soft bowed
  textures and faint, distant shimmer; mist at dawn, soft-edged, spacious and quiet, long
  reverb tails, a faint tape haze; no rhythm, percussion or melody; change over many
  seconds through filter swells and layers fading; nothing sudden, bright or harsh; 5 to
  8 minutes, seamless and loop-friendly.
- `mistlight.rs`, in the Drone group: 48 bpm with nothing on the beat, 80 bars (6:40,
  `Style::bars`), F major (warm, and major for comfort), soft chords only (open
  tenths, add2, IVmaj7, minor tenths, a suspended V), eight bars (40 s) each, a power of two so images can change
  with them in square phrases,, overlapping by
  a bar and a half. Built from existing sounds (Loam Drone, Still Drone, Amber Pad, Tape
  Flute Pad, GM Slow Strings and Cello, the Ambient font's Airy Choir, Tape hiss), so no
  palette change; worn tape at 0.3 and a dark cathedral with a faint shimmer.
- Changes go through `nebula::envelopes` (no layer moves faster than a full fade in four
  seconds), expression at most 3 and filter at most 2 a quaver; every note is two bars
  or longer. Nothing above about 4 kHz to speak of.
- Loop-friendly: the tonic first and last; the drones and pad at the same resting level
  at both ends (`REST`); every slow wave a whole number of turns over the piece, so the
  expression and filters end where they started (a test checks within 10 of 127); and,
  as choosing a style keeps the piece's sections (it may have no Intro or Fade), every
  layer also settles to that resting level over the first and last 40 seconds whatever
  the arrangement (`edge`, finishing 4 s before the end so the smoothing keeps up). The
  synths' own attack (several seconds) means the very first seconds still swell from
  silence: the seam is a soft breath, about 7 dB, not a cut.

## D62 — Beds fade out with the music (2026-12-16)

Beds of ambience held their full level to the last beat and stopped there with a short
release, while the instruments sank away through the Fade and rang on in the reverb.
Now the timeline gives every bed a fade to nothing over the closing seconds of the music
(`timeline::bed_fade_secs`: two bars, 6 to 15 seconds, at most a quarter of the piece),
on top of any bar levels the listener set. It lives in the timeline rather than in the
track's bar levels, so it applies to every piece, old ones included, stays right when the
piece grows or shrinks, and can't be undone by accident in the levels lane. Bar levels
scale a track's sends too, so the reverb the bed fed dies away with the instruments'.


## D63 — Haar, Mistlight's variation (2026-12-17)

Asked for "another variation of Mistlight", kept to the same brief: calm, beatless,
no melody, change over many seconds, loop-friendly, 5 to 8 minutes.

- Named for the sea fog of the North Sea coast: the same mist at dawn, by the water.
- E♭ Lydian at 44 bpm, 80 bars (7:16). Lydian's raised fourth, heard in the major
  chord on the second, gives a pale, open light where Mistlight's F major is warm.
- The chords are the same kinds: open and minor tenths, an add-two, the dominant with
  its second.
- The same writer, not a copy. `mistlight.rs` describes each variation as a `Mist`:
  - its chords and the register of each layer;
  - its instruments and its space.

  Mistlight is unchanged note for note: its random streams keep their names. Haar's
  are its own.
- Haar's instruments:
  - Basalt Drone, with Choir Drone on the fifth;
  - Ashen Pad and Breath Choir;
  - GM Slow Strings, voiced as violas;
  - a GM French Horn far off: high cut 1.6 kHz, 0.9 reverb, playing only where the
    cello would;
  - Dark Glass Pad;
  - beds of tape hiss and a sea breeze.
- The cathedral is larger and darker than Mistlight's, with its shimmer a fifth up.
  About -16 LUFS, peaks -0.5 dBFS.
- The French Horn is one of Homeward's reserved sounds (D24). Haar names it itself and
  is new, so no older recipe changes; the reservation test exempts it.

## D64 — Gallery export for Final Cut Pro or Resolve; a .kibble with every export (2026-12-17)

- The gallery export was "for DaVinci Resolve", but its timeline is Final Cut Pro XML.
  It is now **Export** with two choices, **Final Cut Pro** and **DaVinci Resolve**,
  which write the same timeline (`resolve::Editor`).
  - Final Cut gets a marker at each image change inside the timeline (on the
    soundtrack clip) and its own Cross Dissolve effect by uid. It can't read the EDL.
  - Resolve keeps the EDL of markers it reads best.
  - CLI: `finalcut` beside `resolve`.
- Checking against Apple's FCPXML 1.9 DTD showed that the timeline named its files
  with a `src` on each asset. 1.9 wants a `<media-rep>`, and Final Cut validates.
  - Both editors now get `<media-rep kind="original-media">`: Resolve writes it so
    itself.
  - All six transitions validate for both editors.
- Every gallery export and every video export saves the piece beside what it wrote, as
  `<name>.kibble`, so what made a video can always be opened again.
- **File › New from Rain on Neon** is gone. It was the first, hand-written score, from
  before the composer, and new pieces open composed. `kibble-481-cli demo` still writes
  it, and the tests still use it.

## D65 — A logo, the .kibble document icon, and opening from the Finder (2026-12-17)

- The app icon still showed DDream's "DD". It is now type: **KIBBLE** in neon cyan
  over a large magenta **481**, with a neon rule between.
  - Set in Michroma, the app's own wordmark face (OFL).
  - Over the night-and-violet sky with rain the old icon had.
  - macOS gets the rounded square inset on Apple's grid; Windows a near full-bleed
    square.
- `.kibble` (and `.ddream`) files have a document icon: a dark page with its corner
  folded, the logo small and `.KIBBLE` on a band at the foot.
- How the icons are made:
  - drawn by `tools/make_icons.swift` (CoreGraphics);
  - `tools/make_icons.sh` makes the Windows `.ico` files;
  - the PNGs and `.ico` files are committed under `packaging/`.
- macOS:
  - The bundle declares the type: `com.local.kibble481.project`, with
    `CFBundleDocumentTypes` and `UTExportedTypeDeclarations`.
  - A double-clicked file arrives as an "open documents" Apple event, which neither
    winit nor eframe passes on.
  - `opened.rs` installs a handler when the app will finish launching (AppKit replaces
    any installed earlier). Tested with the bundled app, both for a cold start and for
    one already running.
- Windows:
  - The `.exe` embeds both icons (`winresource` in `build.rs`; the document's as
    resource 2).
  - With no installer, the app registers the type under HKEY_CURRENT_USER when it
    starts from a new place, then tells Explorer. No administrator is needed.
  - The file then arrives as the first argument.
  - Not yet tried on a Windows machine.

## D66 — Variety: a third dial that changes the notes (2026-12-18)

- Density and complexity play more or fewer of the notes written, and add octaves,
  harmony and arpeggios around them. With only those two, every take of a style kept
  its written lines, so pieces sounded alike however the dials were set. Styles are
  meant as starting points, so a third dial, **variety**, changes the notes
  themselves.
- `Track::variety`, 0..1. At 0 the notes play as written; it rests all the way left,
  not in the middle, since there's no "less varied than written".
- `Track::variant` numbers the set of variations: another number varies the notes
  another way. Turning the dial up from none gives a track a variant of its own; New
  notes (with Vary dials lit) and Remix choose new ones.
- What variety does (`variety.rs`), in order of how far it's turned:
  - a line's notes moved a step (off the beat) or a third (on it; a bass jumps the
    octave);
  - grace notes, turns and anticipations;
  - a bar of a melody up or down the octave;
  - past halfway, a bar mirrored in the scale, or played backwards.
- On chords: re-voiced, rolled, or given a suspension; past halfway, held chords broken
  into figures over a held bass.
- On drums: fills at the end of every fourth bar, with a crash after; claps for snares;
  kicks pulled early.
- Sound effects are left alone.
- Held notes and chords (two bars or more) get their own treatment, added after the
  first drone-style trials. Breaking a held pad into quaver figures suits Nocturne but
  not a drone, and a drone held all the way changed little. So a held note is cut into
  spans of two or four bars, the first left as written:
  - over a drone, soft layers blend in (its fifth, an octave, the ninth), and further
    up the drone moves for a span to the root a fourth or a third below, where the old
    root is still a chord tone;
  - in a held chord, a voice rises a step for a span, a layer goes above it, or it's
    re-voiced.
- Drones were left out of New notes and Remix as the style's ground. They now get
  their variety turned (density and complexity stay straight up), so a drone changes
  shape slowly through the piece.
- How it fits with the other dials:
  - Everything stays in the piece's scale and within the written notes' time (a grace or
    an anticipation just before).
  - It's decided by hashes of position and variant, like the other dials, so it's
    deterministic and local.
  - Variety runs first, and density and complexity shape the notes as varied
    (`shape::shape_track`).
  - The written notes never change, and it doesn't count as an edit.

## D67 — Remix, and undo bringing the Score tab back with the piece (2026-12-18)

- **Remix** (`remix.rs`, the Score tab's Remix pane, `--remix` in the CLI) makes the
  piece into another from where it is. Its amount runs from slight (0) to radical (1),
  set with a slider (kept in the settings, 40% at first).
- In order of the amount:
  - The dials turn toward random settings. Variety turns by the amount; density and
    complexity by its square, because near the middle a little of either is already
    heard (a 10% remix turning them by 10% changed half the notes).
  - From 0.3, in a mashup, other styles lead some sections (the turns redrawn by
    `mashup::draw_turns`).
  - From 0.45, breakdowns: a few tracks drop out of some sections, with a bar's fade
    each way, and never fewer than two tracks left.
  - From 0.6, some tracks are written again with a new seed (up to 60% of them at 1).
- The ground (drones, beds of ambience, sound effects) is left alone.
- The remix is one undo step. It's an edit only where it writes new notes.
- It's offered for any composed piece, not only mashups, but placed right under the
  Style pane where the mashup is made, as asked.
- **Undo** already brought back the whole piece, recipe included. But the Score tab's
  mashup switch and picks are screen state beside the piece, so after undoing a mashup
  they still showed the mashup's styles numbered, and the Style pane looked unchanged.
  Undo and redo now set them from the piece brought back (`MashupPick::follow`), and let
  go of the calculator's proposal and any name being edited.

## D68 — Sections copied or written again keep notes held across them (2026-12-18)

- Copying a section, and New notes for a section, took only the notes that *start* in
  it. Slow styles hold their chords across sections (Mistlight's and Haar's change about
  every eight bars), so a copy lost what was held into it: half a section empty. New
  notes for a section often found no note starting in it, which left it silent.
- Now a note held into the section from before plays from the section's start, in a copy
  and in new notes (`Track::replace_span`), unless the track keeps a note of that key
  held right through. A note held across where a copy goes sounds on after the copy.
- Seen in a Haar and Mistlight mashup. Checked for every section of one: a copy, before
  or after, plays at least what the section did, and new notes four times running never
  leave a track silent that played there.

## D69 — Reorder images: two rows, timings, photos left out, a pane that grows (2026-12-18)

Asked for: drag bars on the Reorder images pane, the pictures growing as it's dragged
out, rough timings on each image, photos removed from the pane and added from the
folder, the timeline in a top row and photos not in it in a bottom row, dragged between.

- **Left out** (`Slideshow::left_out`): file names, like `arranged`, applied in every
  order by `Slideshow::photos`, so the calculator, both exports, the video and the CLI
  all leave them out. Choosing another folder clears it. Photos are never deleted from
  disk: leaving one out only takes it off the timeline.
- **Adding photos**: "the current working directory" taken as the gallery's photo folder
  (the app has no other working folder). Photos copied into it since the pane opened join
  the timeline's end on **Look in the folder again**, as the exports already treat photos
  the order doesn't name.
- **Timings** come from the gallery's own plan (`doc::plan` for as many photos as the
  timeline holds), worked out again when that count changes. They're approximate
  because the plan follows the music's accents and the score can change after.
- **The pane** is still a modal, sized by hand: bars on its right and bottom edges and
  a grip at its corner. It stays centred, so each edge moves by half the change in size.
  The tiles scale with the pane's size against a reference of 1100 × 720 points (0.6 to
  3 times), and the size is remembered for the session. Thumbnails are now read at
  512 px for the larger tiles. A bar between the rows shares their height.

## D70 — Fogline: a foundation shaped by its own controls (2026-12-20)

Asked for a new drone score given as a prompt: a base sound (calm, wet, foggy, for
black-and-white landscapes) and controls in five layers, each 0 to 10, applied only
where set above 0, built up layer by layer; sections 1 to 8, contrast and an arc; rules
(no parameter more than two levels between neighbouring sections, one key and mode,
gradual transitions). The controls are to be part of the score type, and the style a
foundation for further changes, not a finished score: a new branch, since varying the
existing styles (D66, D67) hadn't given enough variety.

- **A style with controls in the recipe** (`fogline.rs`, `Recipe::controls`, the
  Foundation family). Kept in the recipe, they're saved with the piece, carried by new
  notes, mashups, remixes and new notes for a section, and a change to them is a recipe
  change, so the piece is written again on letting go like a new key. Left at the base,
  nothing is written to the file, so older documents are unchanged.
- **0 is the base, not the minimum.** "Apply only the controls I set above 0, leave the
  base sound unchanged otherwise" read with "0 = off or minimal": a dial at 0 plays at
  the base sound's level of it (`Dial::base`, chosen to match the base description: a
  deep, warm drone, pads in two or three layers, long tails, a faint tape haze), and 1
  to 10 run from the low description to the high one. So a dial set to 1 is the low
  end, as the prompt's scales describe, and an untouched one leaves the base.
- **Layers join as the dials call for them**: a track only exists while some point of
  the piece needs it (the sub with depth, the Mist Pad, Haze and Harmonics with density,
  Air with brightness, Bowed, Organ and Choir with organic, Tape Hiss and Crackle with
  grain, Drizzle with wetness), fading in and out with its dial by expression.
- **The sections**: each section gets every dial's level from the setting, moved by the
  arc (bloom, breathing: density most, then brightness, depth, organic, width; descent
  and dawn: brightness against depth) times the contrast (up to five levels), and a
  little at random by the contrast; then no dial more than two levels from the section
  before. Space and grain hold for the piece, as the hall and the tape are global. The
  levels glide from one section's middle to the next, a quaver at a time, so a change
  spans whole sections. Expression moves at most 3 a quaver, brightness and pan 2.
- **What moves and what's set once**: the dynamic dials (depth, drift, warmth,
  density, brightness, tension, wetness, width, organic) work through notes (the chord
  voicing by the tension, chord by chord; the pad's tones by the density) and
  controllers (expression, brightness, pan); the hall, reverb sends, widths, cut-offs
  and tape follow the piece-wide setting. The synthesiser now takes pan (CC 10, gliding
  over a tenth of a second) for the width's slow panning.
- **The same piece under the dials**: the key, mode, chords' roots and the drone's note
  come from the seed alone, so turning a dial reshapes the piece rather than writing
  another. Its key is free, but choosing it smooths Phrygian and the harmonic minor to
  the natural minor (the base is comforting).
- **Sounds follow the dials**: turning a dial writes the piece again without keeping
  the tracks' sounds and mix (else the controls' sounds would never arrive), and its beds
  are its own; the tracks' dials, bar levels and the title are kept. Changing the
  sections, or choosing Fogline, writes its own arrangement at the piece's length (other
  styles keep the sections they're chosen over).
- Measured at seed 11: about -18.4 LUFS with every dial at 1, -16.5 at the base, -14.6
  to -14.2 with most up; peaks -7.4 to -1.1 dBFS, under the 0.95 limit.

## D71 — Ambience rows, the synth's signal flow, an export timer, warmth, only the .kibble (2026-12-20)

Asked for: ambience treated apart from the tracks, each bed's volume controlled through
the piece; it shown which synth controls act on which part; an estimate and the elapsed
time of an export (4K especially); an analogue warmth effect over everything, switched
in the Effects; a check that a `.kibble` keeps every synth setting; and no CSV or MIDI
saved unless asked for.

- **Ambience rows in the roll** (`roll.rs` `ambience_lanes_ui`): a row per bed between the
  notes and the lane, the notes shrinking upward to make room, so tracks and ambience are
  apart. Each row edits the bed's `Track::levels`, the same bar levels as the Volume lane
  (and the same `volume_lane` code, now taking the track), so they play, render, move with
  sections and reach MIDI as before; the timeline already applied them to beds and fades
  beds out after them. A picked bed (`RollState::bed`, from its row or the Ambience list)
  gets a taller row; it doesn't change the selected track, so the music's lane stays put.
- **Signal flow** (`sound.rs` `signal_flow`): drawn from the patch each frame rather than
  as a fixed picture, so it says what this patch does: blocks lit only when they act, and
  a modulation line only where its amount is above zero. Sources sit between Layer I and
  Layer II so each line is short. Each stage has a colour (`Stage`), repeated as a swatch
  on its group heading in the strips, which is how a dial is tied to its block.
- **Export timer** (`Job::timing`): elapsed over progress, smoothed, shown after 1.5 s and
  2%; no per-export model, since the video's frames and the audio share one progress.
- **Warmth** (`effects::Warmth`, `Fx::warmth_on`/`warmth`, after tape on the master):
  as warmth is usually done (searched): soft saturation biased so it adds mostly even
  harmonics, as a valve stage, with a low-mid lift (about 3 dB around 220 Hz) and a top
  softened from 16 down to 7 kHz with the amount, then gain matched (the demo at full
  warmth is within 0.1 LU of without). Not tape (`Fx::tape`): no transport, no wow. A lamp
  for on/off, with the amount kept while off; old files read off.
- **Synth settings**: every `Patch` and `Layer` field is serialized (nothing skipped), and
  a new test sets every one, saves a `.kibble`, and opens it equal.
- **Only the `.kibble`**: the video and editor exports stopped writing `<name>.mid` and
  `-cues.csv` beside them (D33, D64 had them); the `.kibble` holds the project and its MIDI.
  A cue list is now **Export › Cue List (CSV)…** (`export::save_cues`), beside MIDI File.
  Resolve's `.edl` markers stay: the editor reads them, they aren't a save file.

## D72 — YouTube shorts: a format, crops set in Reorder images (2026-12-20)

Asked for a YouTube short export from the same score: a Short mode in Reorder images
with a movable, resizable 9:16 crop on each image, saved with the gallery; a toggle in
the video export between Short and Original; the three renditions in either; the crops
honoured.

- **`Slideshow::format`** (`Format::Original`/`Short`) and **`Slideshow::crops`** (by file
  name, like `left_out` and `arranged`, so they survive the folder being listed again).
  Old files read Original and no crops.
- **A crop is shares of the photo as seen** (`Crop {x, y, w, h}`), kept 9:16 in its
  pixels by `Crop::fitted` (which knows the photo's shape: the thumbnail's, turned as its
  camera says, as ffmpeg turns it). No pixel sizes are stored, so a crop holds at any
  resolution. A photo without one shows its largest middle 9:16 (`Crop::centred`, and an
  ffmpeg expression in the render, so it needs no size there either).
- **The sizes turned on end** (`VideoSize::dims_for`): HD 1080×1920, 4K 2160×3840, the
  preview 480×854, so the encoder settings, which go by pixel count, stay right.
- **In the pane**: the crop is laid over the tile after its drag source, so it takes the
  drags inside it; the tile still reorders by its name and margins. Corners resize about
  the opposite corner; the body moves. Saving in Short also sets the gallery's format to
  Short (and Original back), so what was laid out is what exports; the export switch
  changes it either way.
- The editor exports (FCPXML) stay landscape: a short is a finished video.

## D73 — Edits while playing leave the rest playing; controls held from the press (2026-12-23)

Reported: stuttering playback, sliders that stick, and a click when a track is removed
while playing. The callback itself was not short of time (at worst 0.5 ms of 10.7 ms at
48 kHz over eight styles); the engine was restarting notes.

- **An edit is a difference** (`Cmd::Edit`, `Engine::edit`): any change to the notes used to
  let go and strike again every held note on every track. Now the old and new timelines are
  compared at the playhead: a note held in both plays on, one gone is let go, one new
  starts, and only controllers that changed are sent. A new tempo's playhead move is part
  of the same command.
- **Tracks keep their instruments** (`match_tracks`, `SlotFrom::Keep`) when others are
  added, removed or moved; every instrument used to be made again. Instruments, mix and
  timeline go in one command, so no block plays one track's notes on another's sound.
- **A removed track fades over 10 ms** (`Fading`), as a mute does, and so does an instrument
  replaced by another.
- **Turning a synth's dial** sends `Cmd::Tweak` while the pointer is down: the held notes
  follow it, not struck again each frame. Picking a sound still starts them afresh.
- **The kits are made at launch**, in the background (`sampler::warm_up`), not when the
  first ambience is added (about 0.7 s), nor decoded in the audio callback.
- **Controls move from the press** (`widgets::grabbed`, `grab_at`): egui's `dragged()` waits
  6 points on anything that also takes clicks, so dials and faders stuck, then jumped.
  A thumb taken off its middle no longer jumps to the pointer either.

## D74 — A momentary push button; Remix as a dial and a button (2026-12-23)

Asked for: buttons that do one thing (New piece, New notes, Write again, Random mashup,
Make mashup, Remix) to look momentary, not like the lamp switches; and Remix's slider and
button not the full width.

- **A lamp means a state; a raised cap means an action.** Apple's AppKit docs describe
  momentary buttons as not showing a state, pushed in only while the mouse is down;
  hardware puts LEDs where there is an on or off to show. The old `neon_button` had a lamp,
  so it read as a switch that was off. `widgets::push_button` replaces it everywhere: a
  raised cap in a well, its label centred, which sinks while held and springs back; its rim
  flashes for under half a second as it fires. With nothing to do it lies flat.
- Not the ivory piano keys (`punch_*`): there a key that is in stays in, one of a bank.
- **Remix**: a dial (straight up at the usual 40%; double-click returns there) with the
  button beside it and what that amount does in words after. The mashup buttons sit side by
  side rather than each filling the pane.

## D75 — The settings drawer keeps inside the window; Fogline's layers stacked (2026-12-25)

Reported: turning Fogline's dials (Organic above all) made the right-hand panel jump wider,
past the window, with no way back but a restart.

- **Cause**: the line naming the dials turned ("depth 8, organic 6, ...") sat in a row with
  Back to the base and never wrapped, so each dial turned made it longer. An egui panel
  takes the width of its contents, and the panes fill the panel, so it could not shrink
  again. Past the panel's limit (640) egui reckons a right-hand panel's left edge from
  the far end of its contents, beyond the window, so the roll was laid over its left side.
- The line wraps, on lines of its own, the button under it.
- **`widgets::within`** holds every tab: contents may still widen the drawer (Effects and
  Gallery need more than 380) but only to its limit, and what is over is cut off on the
  right.
- **Two layers to a column**: Low end over Pads, Space & weather over Texture, Evolution
  third. All three fit the drawer as it opens (380); narrower, Evolution goes underneath.
