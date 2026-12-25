# Kibble-481

(Formerly DDream. Projects saved as `.ddream` still open, and settings carry over.)

A synthesiser and sequencer in one window, for writing neon-noir film scores in MIDI:
rain on dark streets, sagging polysynth brass, bells falling like water, a lone sax at
3 a.m. You play it, record it, edit it on a piano roll, mix it, and hand the soundtrack
and a gallery of your photos to Final Cut Pro or DaVinci Resolve as a ready-made
timeline, or as a finished HD or 4K video, landscape or as an upright YouTube short.

```sh
cargo run --release -p dd-desktop        # the app
cargo run --release -p dd-cli -- --help  # the same engine from the command line
```

It opens on a newly composed piece every time: press Space to hear it, **🎲 New piece** for
another (new notes and a new arrangement of sections), or **New notes** for new notes to
the sections you have. **File › New, Empty** starts from nothing.

## Install

Download `Kibble-481-<version>-macos-arm64.zip` from
[Releases](https://github.com/catskinroyale/kibble-481/releases), unzip it and move
`Kibble-481.app` to Applications. The app is not signed, so the first time, right-click it
and choose **Open** (or run `xattr -dr com.apple.quarantine /Applications/Kibble-481.app`).
The bundle carries both binaries (`Contents/MacOS/kibble-481-cli` is the command line) and
every SoundFont, including the optional extras. Projects (`.kibble`) show the Kibble-481
document icon in the Finder, and double-clicking one opens it in the app.

On **Windows** (64-bit), download `Kibble-481-<version>-windows-x64.zip`, unzip it anywhere
and run `kibble-481.exe`; keep the `soundfonts` folder beside it. It is not signed either:
if SmartScreen stops it, choose **More info › Run anyway**. `kibble-481-cli.exe` is the
command line. The first time it runs (and again if you move its folder) it registers
`.kibble` files for you (your own account only, no administrator needed), so they show
the Kibble-481 document icon in Explorer and open in the app with a double-click.

## Building

You need [Rust](https://rustup.rs); `rust-toolchain.toml` pins the version (1.99.1) and
rustup fetches it. The nine bundled SoundFonts are in the repo.

```sh
./tools/fetch_soundfonts.sh            # optional: five more CC0 banks into soundfonts/extra
cargo build --release                  # target/release/kibble-481 and kibble-481-cli
./tools/bundle_macos.sh                # dist/Kibble-481.app with the icon and SoundFonts
./tools/bundle_windows.sh              # dist/Kibble-481-<version>-windows-x64.zip (cross-built)
```

The Windows build cross-compiles from macOS or Linux with MinGW-w64 (`brew install
mingw-w64`); on Windows itself, `cargo build --release` works as anywhere else.

The icons (the app's, a neon **KIBBLE 481** set in Michroma over a rainy night sky, and the
`.kibble` document's, a page with its corner folded) are drawn from type by
`tools/make_icons.swift`; `./tools/make_icons.sh` (on a Mac) draws them again into
`packaging/` and makes the Windows `.ico` files, which the Windows build embeds in the
`.exe`. The results are committed, so a build needs neither.

## The composer

A seed writes a whole cue: progression, voicings that lead smoothly from chord to chord, a
lead melody in phrases (A A′ B A), bells, a pentatonic pluck, bass, a drone on the tonic
and fifth, drums and the city's rain (one of the eight recordings, sometimes joined by a
second as the piece recedes), in
sections with their sounds and hall. There are five kinds of section: **Intro** (an
opening: the drone, a thin pad and the theme's first notes heard alone), **Neon** (rain, the
pad, the drone and bells), **Swell** (the brass and bass come in, with a heartbeat),
**Night shift** (everything, with the lead melody, plucks and drums) and **Fade** (the
answer as it recedes). A new piece runs Neon, Swell, Night shift, Fade (in Noir, after an
Intro); an Intro can open a piece in any style. In the Score tab the
sections are a swim lane, with the parts to add on the right: drag a part into the lane
to add it there (or click it to add one at the end), drag a section by its ≡ grip to move
it, × to remove one; drag
the end of a section on the Sections strip above the roll to make it a bar or more longer
or shorter. Sections are numbered within their part (**Intro 1**, **Intro 2**, **Neon 1**…)
unless you name them. Click a section's name in the Score tab, or right-click it on the
Sections strip, for its menu: its **name**, its **part** (it is written again as the new
one), **new notes** for the whole section or for **one track** in it, **duplicate** (a copy
after it, notes and all), copy before, and delete. On the Sections strip, hover over a
section for buttons too: **↻** new notes, **‹+** and **+›** copies, **×** out. A composed
piece that hasn't been edited is written again whole to follow the arrangement. Once
edited (and after any of these section changes, which keep the rest of the piece as it
is; ⌘Z undoes them), each section's notes move with it, and a section that is new, made
another part or another length is written again on its own, to its length, the rest as
they were. Under the style, the Score tab says which it is: **Composed** or **Edited by
hand**. Changing the style's settings writes an edited piece again whole (⌘Z brings yours
back). A piece written by hand or imported says so; 🎲 composes a new one at its tempo and
length. In a piece that wasn't composed, a longer section plays its notes again to
fill it. A note struck in a section and held on past it (a drone from the intro) is never
lost with it: take the intro out, or trim it to two bars, and the drone runs on through
the rest as before. Set the key and
mode (minor, Dorian, Phrygian, harmonic minor), the seed (◀ ▶ to step through) and the
density in the Score tab; the same settings always write the same piece.

There are twenty-five **styles**, in seven groups in the Score tab (City noir: Nocturne to
Vigil; Orchestral: Homeward, Return, Chamber, Derelict; Electronic: Nebula, Orbit,
Cinder, Filmstrip, Sunreel; Drone: Strata, Deep Field, Mistlight, Haar; Landscape: Canopy, Tarn; Piano & drone: Glassmere,
Quiet Hours; Foundation: Fogline), each playing the same kinds of section its own way, all
with the built-in synth, kits and bundled SoundFonts (nothing extra to download):

- **Nocturne** (66 bpm): the slow, rain-soaked ballad described above.
- **Pursuit** (104 bpm): driven. A sequenced bass runs in quavers or semiquavers with octave
  and fifth jumps, an arpeggio climbs over it, the brass stabs on pushed beats in the night
  shift, and the drums play four to the bar with a gated backbeat, quaver hats, a taiko fill
  every four bars and a riser into each night shift. Chords move every four seconds or so.
- **Blackout** (56 bpm): dark and low. The kit's analogue and sub drones under everything,
  low root-and-fifth brass swells, a sub bass, a horn far off with long silences between
  its phrases, sub booms on each new section, distant metal and grains, a slow deep pulse
  with taiko. Chords last about ten seconds; no plucks.
- **Momento** (72 bpm): romantic and swaying. Lush seventh and ninth chords that open
  towards the relative major, an electric piano rolling each chord (sometimes anticipating
  it), a soft swung groove (muted kick, half-time snare, shaker, tabla) with a walking
  bass, and in the night shift a sax-like theme of long notes and wide leaps that slides
  up into the top of each leap, the pad blooming an octave wider over a bed of horns and a
  kalimba three against four. Chimes as it fades.
- **Noir** (64 bpm): the quiet melancholy of walking alone at night, told in music alone:
  no rain, city sounds or other effects. Bittersweet minor ninths and sevenths, the sixth
  chord a major seventh with a sharp eleventh, and an ending that doesn't resolve; an
  electric piano laying each chord down; an upright bass walking slowly, stepping
  chromatically into each chord; brushes and a soft ride; a far-off flickering arpeggio;
  a faint tritone under the night shift for unease; and a lead (often a sax) that rests
  every other phrase. It opens on an Intro, and is mixed quieter (about -20 LUFS) with the
  lead back, to sit under a voice-over.
- **Overcity** (60 bpm): a vast, rain-soaked city seen from above at night, cold and faintly
  sacred. Out of near-silence and a sub drone felt more than heard, horns rise on an open
  fifth and fall away like a breath. Hollow voicings (root, fifth and octave, the third a
  tenth above) hover on the tonic, drifting for a moment to the relative major, the sixth
  or a suspension. A sparse, glassy theme of long notes leaps up a fifth or sixth and falls
  by step to a held note, then leaves a long silence, each time a little higher. Under the
  development a slow heartbeat on the sub and rippling glass high up (each seed shaping it its own
  way: up, down, arching, closing in, opening out or scattered); then one great swell
  with everything open, deep booms and distant thunder; then it dissolves into echo over
  the drone, ending on a last distant bell. The horn swells are written as expression
  (CC11) and brightness (CC74). Soft rain and the city's rumble sit far below; drums only
  mark the great swell. It opens on an Intro.
- **Derelict** (48 bpm): a ship adrift in deep space, cold, vast and almost free of time,
  with very little melody and no beat. Out of a quiet void (a detuned analogue drone, the
  ship's engines throbbing far below, faint mechanical ticking and tape hiss, the hull
  groaning and a pipe ringing somewhere far off), a life-support pump breathes, a sub
  pulses in uneven groups, and a worn pad (soundtrack, metal or space-voice pads among
  others) breathes in and out with long silences between. A lone horn or trombone calls,
  a celesta, tubular bell or ring-modulated bell answers with a tritone, steam vents, and
  an oboe, cor anglais or bassoon surfaces with a fragment that never comes home.
  Tremolo strings creep in one note at a time over a bowed double bass, metal scrapes,
  and once in each tightening a swell rises hard and cuts off into silence. A harp or
  pizzicato glissando (its notes, range, shape and pace new with each seed) sweeps up into one brief orchestral
  eruption (horns, strings, pad, timpani and a deep boom), then everything collapses back
  into the drone, the pulse failing, a muted trumpet (or a tenor or baritone sax)
  drifting past like a ghost, and a last celesta note. Harmony barely moves: bare triads,
  clusters, a tritone in place of the fifth. Chords last about fourteen seconds; most
  entries fall a little off the beat. The reverb is cavernous and the whole mix wanders
  like old tape, with no chorus on anything. It uses only the sounds written for it (no
  koto or shakuhachi). It opens on an Intro and measures about -18 to -21 LUFS with a wide
  loudness range (12 to 16 LU), like a film cue.
- **Homeward** (69 bpm): slow, warm, serious and quietly hopeful, built on one singable
  eight-bar theme in the minor key that the seed writes: a first phrase that rises and
  rests on the dominant, a second that lifts towards the relative major, peaks and
  falls home to the tonic over a raised leading tone. Its harmony follows the theme, a
  chord a bar. The theme returns in every section, each statement ending on its cadence:
  on solo piano (or soft electric piano) in the Intro; on legato cellos (or violas) in
  the Neon, over soft piano chords, a sampled concert harp, a bowed double bass and a
  quiet sub; reharmonised in the Swell for a flute, clarinet or French horn, with a
  countermelody in the cellos; in the Night shift a soft pulse builds under layered
  strings and a warm analogue pad to a single peak, the theme in full strings in octaves;
  and in the Fade on the piano as it began, settling on a held tonic chord with a ninth
  on top. A natural hall, no chorus, no drums or city. It measures about -21 LUFS with
  peaks under -2 dBFS. Its tracks: Piano, Cellos, Strings, Double Bass, Sub, Lead, Harp
  and Pad.
- **Return** (66 bpm, E minor): Homeward at dawn, with its instruments chosen. The theme
  opens on a soft electric piano; violas carry it in the Neon; a clarinet varies it in
  the Swell over new chords, answered by cellos of their own; the build peaks with the
  theme in full strings in octaves (the violas and cellos with them); and the solo piano
  brings it home to a long-held E minor chord with an added ninth, fading to silence.
  Its lift reaches the relative major (G major under the theme's peak where the note
  allows). Choosing it sets E minor as well as its tempo, and each new piece keeps it.
  The concert hall, no drums or city; about -20 LUFS with peaks under -2 dBFS. Its
  tracks: Electric Piano, Piano, Violas, Cellos, Strings, Double Bass, Sub, Clarinet,
  Harp and Pad.
- **Chamber** (62 bpm): a chamber orchestra in a dark, sci-fi noir. A small orchestra
  plays over a cold machine: a glass drone, and a sub that beats like a heart (and, at
  the climax, like an engine). Its harmony is noir and a little uncanny, two bars a
  chord, always turning on a dominant seventh: the flat sixth, the Neapolitan, a minor
  chord a major third down or a major one a major third up. The seed writes one
  eight-bar theme from a motif: stated, sequenced on the next chord, raised to a climax
  and falling to the leading tone. The Intro is the void, with the heartbeat, the motif
  on a celesta and a far violin harmonic. In the Neon a clarinet (or cor anglais) has
  the theme over a ticking pizzicato, held low strings and a harp. In the Swell a solo
  violin takes it, with the violas against it, a bassoon walking below, horn swells and
  the celesta echoing. The Night shift builds on tremolo strings, the engine and low
  piano clusters to the theme in three octaves of strings. In the Fade the clarinet
  hands it to the cellos, settling on a held minor chord with a major seventh and a
  ninth. A natural hall, no drums or city; about -19 LUFS with peaks under -1.5 dBFS.
  Its tracks: Celesta, Clarinet, Bassoon, Horn, Harp, Piano, Violin, Violas, Cellos,
  Double Bass, Pizzicato, Tremolo Strings, Glass and Pulse.
- **Orbit** (92 bpm, A minor, 15/8): a hypnotic minimalist score, eerie and serious. The
  bar is fifteen quavers felt as seven and eight, and everything turns on one short piano
  figure of two bars, written by the seed, that loops from the first bar to the last on
  a soft, felted grand. The Intro is the figure alone. Layers join it one at a time, each
  looping a simple pattern of its own: a rounded bass guitar, a glockenspiel figure in
  dotted crotchets (five to the bar against the piano's seven and eight), a warm drawbar
  organ holding the chords, a clean acoustic guitar's counter-line. Under the loop the
  harmony moves two bars a chord, leaning towards C major (the flat sixth, the relative
  major, a suspended seventh) without ever resolving there. It builds by accumulation
  only, each layer fading in, to a peak where tubular bells ring a slow melody over the
  full ensemble, the loudest moment; then the layers leave in the order they came, back
  to the piano alone, fading onto a held A minor seventh. Choosing it sets A minor and
  15/8 as well as its tempo (15/8 is also in the Metre list). A concert hall with a
  little tape drift, no drums or city; about -20 LUFS with peaks under -2 dBFS. Its
  tracks: Piano, Bass, Glockenspiel, Organ, Guitar and Tubular Bells.
- **Nebula** (96 bpm, minor): a 1970s analogue electronic ambient score, dreamy,
  spacious and cosmic, made only of the built-in synthesiser. It opens on air:
  filtered-noise wind and breath, bubbling water-drop blips, and a soft modular drone
  under a slowly sweeping resonant filter. A gentle rolling sequencer rises out of it,
  then a soft, round pulsing bass. Over them a simple, naive melody of long notes,
  written by the seed, repeats every sixteen bars and grows a little each time round (a
  passing note, a higher peak, tape-keyboard flutes doubling it an octave up).
  String-machine chords swell and fade beneath it, four bars a chord, between a few warm
  minor and major chords, with a vintage organ at the build. Whooshes, sparkling
  arpeggios and echoing blips drift across the stereo field. It builds in density (the
  sequencer filling out from quavers to semiquavers) and brightness (the filters
  opening), then dissolves back into the wind and fades. A plate standing in for a spring
  reverb, a long wobbling tape echo, tape drift and a little hiss; no drums. Always in a
  minor key; about -19 LUFS with peaks under -4 dBFS. Its tracks: Wind, Blips, Drone,
  Sequence, Bass, String Machine, Lead, Tape Flutes, Organ, Sparkle, Whoosh and Tape Hiss.
- **Vigil** (60 bpm): Overcity watched over gently. The same vast city from above at
  night, its theme, chords, form and one great swell written as Overcity writes them, on
  other instruments: soft sampled **French horns** for the hollow fifths instead of the
  synth brass; **two drones**, the first as Overcity holds it and a second, an octave and
  more above, following the chords where the choir or strings held them (its root and
  fifth, held on through the chords that keep them); and a **grand piano** rippling where
  the glass did. A seed in Vigil plays the same notes as in Overcity. About -16 to -19
  LUFS. Its tracks: Horns, Drone 1, Drone 2, Lead, Bass, Bells, Piano, City and Drums.
- **Cinder** (80 bpm, minor): dark ambient electronica after the end of the world,
  desolate and cinematic, ominous but quiet. Out of tape hiss and a far-off radio
  between stations (static that fades and sputters, a whistle drifting through it) a
  long drone rises, and distant voices drift in and out, thinned, far back in the reverb,
  sinking in pitch like a slowing tape. Wide, detuned analogue pad chords (the new
  **Ashen Pad**) move four bars a chord. A sparse half-time broken beat enters: a dull
  kick placed differently every four bars, a dry, muffled snare on the third beat, with a
  deep sub-bass under the kick; then hollow, brass-like stabs (the new **Hollow Stab**, a
  square's odd harmonics) echoing into the dark, and a minimal melody of a few long notes
  that plays and then rests for as long again, leaving a lot of empty space. It builds a
  little, never loud, and falls back to the drone and the static. A dark cathedral, a
  slow wobbling echo and worn **tape** over the whole mix. About -17.5 LUFS. Its tracks:
  Tape Hiss, Radio, Drone, Pad, Sub, Drums, Stabs, Voices and Lead.
- **Filmstrip** (90 bpm, Dorian): nostalgic downtempo electronica, warm and hazy, like
  an old children's educational film heard through a worn video tape: bittersweet,
  innocent and a little eerie. It opens on the room, birdsong, a playground across the
  field, a record's crackle and tape hiss, with a music box playing the tune alone over
  tape-keyboard strings (the new **Tape Strings**: each key a strip of tape that runs out
  after about nine seconds). A lazy, swung broken beat drops in, soft and dusty (a room
  kit with its top cut, the snare laid back, never ahead of the beat), with a round
  finger bass on the kick and a soft electric piano comping. A detuned analogue lead (the
  new **Wobble Lead**, its pitch drifting and swaying) takes the tune; glockenspiel and
  music-box accents chime around it, and children's voices sing a playground chant, high,
  filtered and warped in pitch. Then the beat leaves, the music box has the tune again,
  the playground comes back, and the tape winds down. Two bars a chord in Dorian (a minor
  key with a bright, major sixth: its IV chord is major); a small warm plate and heavily
  worn tape. About -16.5 LUFS. Its tracks: Field Recording, Vinyl & Tape, Drums, Bass,
  Electric Piano, Tape Strings, Lead, Music Box, Glockenspiel and Children's Voices.
- **Strata** (50 bpm, Phrygian): a deep drone score, vast, slow and heavy, with no beat.
  Out of a cold wind a drone rises from far below (the new **Basalt Drone**: saws and a
  pulse an octave down into a dark, resonant filter, a sine two octaves down) and never
  stops. Over it the new **Overtone Drone** holds the tonic and fifth while brightness
  sweeps its very resonant filter up and down through the harmonics, a slowly wandering
  whistle of overtones like a throat singer's, roaming further as it builds. A sub swells
  under each new chord, a choir of drones holds the Phrygian chords above (the flat second
  pressing down on the tonic, the flat sixth and seventh), the earth groans, distant metal
  clangs and scrapes, and a bell tolls far off. One great slow climb (a long riser landing
  on a boom) and everything sinks back into the depths and the wind. The deepest reverb
  there is and a long dark echo. About -18 LUFS. Its tracks: Wind, Bedrock, Overtones,
  Choir, Sub, Depths, Metal and Bell.
- **Canopy** (60 bpm, D Lydian): pastoral ambient electronica, serene and hopeful,
  sunrise in a forest, with no beat. Birdsong and a breeze through the leaves (the new
  **Breeze** field sound), and a soft drone of sine and rounded tones on the root and
  fifth (the new **Meadow Drone**) breathing slowly in and out, from first to last. Warm
  string-machine pads (the new **Dawn Strings**, each chord swelling in over four
  seconds) through the ensemble chorus; a chorused electric piano plays a few notes now
  and then with plenty of space around them, a celesta answers higher up, and a
  glockenspiel rings once in a while, its pitch wobbling as if played from old tape. At
  the fullest a warm analogue pad glows above the strings. Four bars a chord in the
  Lydian mode (its II chord is major); a soft hall, light tape. About -16 LUFS. Its
  tracks: Birdsong, Breeze, Drone, Strings, Glow, Electric Piano, Celesta and
  Glockenspiel.
- **Tarn** (54 bpm, A Dorian): warm pastoral ambient, nostalgic and wistful, golden
  hour over a quiet lake, with no beat. Crickets (the new **Crickets** field sound), a
  breeze, a record's dust and tape hiss, and a deep analogue drone on the root whose
  pitch drifts a little (the new **Loam Drone**). Breathy tape-choir pads (the new
  **Breath Choir**) and a warm filtered saw pad (the new **Amber Pad**) swell in slowly,
  both wavering like stretched tape; a felt piano (the grand piano, soft and dark) plays
  one simple motif with long pauses, a little varied each time, and a nylon guitar far
  off plucks a slow broken chord now and then. A wide cloud of reverb, a long echo and
  worn tape. About -16.8 LUFS. Its tracks: Crickets, Breeze, Vinyl & Tape, Drone, Tape
  Choir, Amber Pad, Felt Piano and Nylon Guitar.
- **Glassmere** (58 bpm, F Lydian): soft piano over a drone, calm, spacious and quietly
  cinematic, a slow aerial shot over still water at first light; no beat, no field
  sounds. A pure low drone of sine and triangle on the root (the new **Still Drone**),
  the fifth now and then, felt more than heard, its filter breathing over about forty
  seconds; one warm string-machine pad (Dawn Strings, slow to swell, dulled, no shimmer)
  low behind everything as a haze; and a close, soft felt piano playing slow lines of two
  or three notes that come back a little changed, now and then an open fifth or octave,
  with two to four bars of silence between, ringing and overlapping a little, each note
  a touch early or late, often ending a step off the chord rather than resolving. A
  heavy, airy hall with a long pre-delay; once or twice at the height, a far-off high note
  of bowed glass. About -18 LUFS. Its tracks: Drone, Haze, Felt Piano and Glass.
- **Quiet Hours** (52 bpm, D minor): soft piano over a drone, intimate, tender and a
  little wistful, a lamp-lit room late at night; no beat, no field sounds. A deep, warm
  analogue drone on the root drifting slowly in pitch (Loam Drone), more present than
  Glassmere's; a breathy tape-flute pad (the new **Tape Flute Pad**: slow to speak and to
  go, a little uneven in pitch, dark) entering almost unnoticed; and a very close felt
  piano in the middle register playing simple intervals (a third or fifth over the root,
  broken or together) and a lone line, with a lot of space, a quarter of its notes
  landing late, phrases trailing off (the last note often left out, or softest); worn
  tape wobbles it and warms it. Once or twice, a low cello swell. About -20 LUFS (quiet, as
  Noir is). Its tracks: Drone, Tape Flutes, Felt Piano and Cello.
- **Deep Field** (40 bpm with no pulse, D minor; choosing it sets 100 bars, ten minutes):
  a space drone score, floating in the dark between stars, quiet, weightless and
  soothing, changing over minutes rather than bars, for sleep, focus or the background.
  A deep sub drone on the root (the new **Void Drone**: a sine under a softly filtered
  triangle), its filter swept over about seventy seconds, the fifth fading in and out
  beneath it over a few minutes; a low breathy hum (the new **Deep Hum**) whose colour
  wanders; a dark, glassy pad of detuned saws behind a closed filter (the new **Dark
  Glass Pad**: eight seconds to swell, longer to dissolve) on open, suspended chords that
  never resolve, eight bars (48 s) each, overlapping; an airy choir far above, very low,
  like starlight; faint signals (the new **Far Signal**, a sine that fades in): a single
  note or a fifth 20 to 70 seconds apart, never on a grid; glass grains as dust, dulled
  and drowned in a vast reverb with a slow, smooth shimmer; and once every three to five
  minutes a far transmission, a tone gliding into its note over half a minute. Every
  drone is one note from first to last; nothing is struck. About -17 LUFS. Its tracks:
  Drone, Depth, Hum, Glass Pad, Starlight, Signals, Dust and Transmission.
- **Mistlight** (48 bpm with no pulse, F major; choosing it sets 80 bars, six minutes and
  forty seconds): calm and comforting, for still black-and-white photographs of fog, like
  standing in mist at dawn wrapped in a warm blanket: soft-edged, spacious and quiet.
  There is no rhythm, no percussion and no melody to follow; it changes over many seconds,
  through gentle filter swells and layers fading in and out, and nothing is sudden,
  bright or harsh. A deep, warm analogue drone on the root (Loam Drone), its filter
  breathing over a minute or so, and its fifth (Still Drone) fading in and out over it;
  a warm pad of detuned saws (Amber Pad) holding soft chords (open tenths, added seconds,
  a suspended dominant, never leaning anywhere) for forty seconds each, dissolving into
  the next, its filter swelling into the middle of each; a hollow, breathy haze above
  (Tape Flute Pad) coming and going; soft bowed strings, long overlapping notes on the
  chord's tones, and in the middle of the piece a low cello; faint, distant shimmer from
  an airy choir high up and a shimmering cathedral reverb with long tails; and the hiss
  and wow of old tape over it all. Loop-friendly: it starts and ends on the tonic with
  only the drones and a little pad, quietly, and every slow swell turns a whole number of
  times across the piece, so the end flows back into the start. About -15 LUFS. Its
  tracks: Drone, Fifth, Warm Pad, Haze, Bowed, Cello and Shimmer, with Tape hiss as a bed
  of ambience.
- **Haar** (44 bpm with no pulse, E♭ Lydian; choosing it sets 80 bars, seven minutes and
  a quarter): Mistlight's variation, the cold sea fog (a haar) that rolls in off the coast
  at dawn, for the same still black-and-white photographs. It moves the same way, with
  no rhythm and no melody, changing over many seconds as layers come and go and
  starting and ending alike so it loops, but its colour is its own: Lydian's raised
  fourth gives a pale, open light (the major chord on the second, minor tenths on the
  third, sixth and seventh, the dominant with its second). A deep basalt drone on the
  root and a choir drone on its fifth; an ashen grey pad holding each chord for about
  forty-four seconds; a breath of voices drifting above; violas bowing low, long and
  overlapping; in the middle of the piece a French horn far off across the water,
  swelling and fading, dark and deep in the reverb; faint dark glass high above; and
  under it all a sea breeze and the hiss of old tape, in a larger, darker cathedral
  than Mistlight's with its shimmer a fifth up. About -16 LUFS. Its tracks: Drone,
  Fifth, Grey Pad, Voices, Violas, Far Horn and Glass, with Tape hiss and Sea breeze as
  beds of ambience.
- **Fogline** (46 bpm with no pulse, any key; choosing it sets 80 bars, about seven
  minutes): not a finished score but a foundation to build on, shaped by its own
  controls (see Fogline's controls below). A calm, wet, foggy ambient drone for
  black-and-white landscapes: a deep, warm drone with a soft sub hum beneath it, slow
  pads floating above like mist, soft-edged, spacious and quiet, long reverb tails and a
  faint tape haze; no drums, no melody, nothing sharp. About -16 LUFS as it starts.
- **Sunreel** (86 bpm, E♭ major): bright, golden and uplifting, a late-summer morning
  drive or a slow, sunlit montage; rich and layered but never crowded, hopeful and a
  little nostalgic. A chord a bar (now and then two), sevenths and ninths throughout. A
  warm tine electric piano leads, its chords voiced wide and left to ring over the next,
  rising into each phrase's last chord; a softer, glassier FM electric piano holds the
  inner tones under it, panned apart. A bright electric harp (the new **Sun Harp**: a
  soft pluck with a long, singing decay) catches the light every few bars, a short rising
  arpeggio or glissando into a dotted echo and chorus. A string-machine pad under
  everything, faint air above; a round bass on the root and fifth, walking now and then;
  a soft, dusty brush kit, the kick on one and three, a rim (then a brush) laid back on two
  and four, swung shaker and hats, no fills. The pianos, harp and strings warble a few
  cents like worn tape, over vinyl dust, soft tape and a medium hall. The pianos open and
  close it alone. About -16.6 LUFS. Its tracks: Drums, Bass, Tines, Glass EP, Sun Harp,
  Strings and Air, with tape hiss and vinyl crackle beds.

Choosing a style sets the tempo it suits (change it after if you like) and, unless **New
seeds keep my sounds and mix** is on, the sounds it is written for. 🎲 New piece and New
notes keep the style.

**🎲 New piece** draws a new arrangement too, at the piece's length: three to seven
sections in whole chords, sometimes after an Intro (always in Noir), opening with a Neon
(now and then a Swell), reaching at least
one Night shift, never the same kind twice running, and ending on a Fade. **New notes**
writes a new seed, key and mode to the sections as they stand. With **Vary dials** lit
(the default) both also turn each track's density and complexity somewhere new (a third
of the time left straight up), and its variety up a little to over halfway (two times in
five left at none), so a new seed brings a new texture as well as new notes:
one take sparse and bare in open fifths, the next busy with arpeggios and passing notes.
The drones keep density and complexity straight up but get a variety of their own; the
ambience is left as it is. A new piece in the same style keeps its
ambience as you set it.

It follows the tempo, metre and length. Change any of them and a composed piece is written
again to fit: the sections share a change of length in proportion, chords last about six seconds whatever the
tempo (every bar when slow, every few bars when fast), the bells fall in eighths at slow
tempos and in beats at fast ones, and the echo is timed to about 0.6 s. Once you edit the
notes it keeps them: tempo changes carry your notes with them, a new length cuts or extends
the piece with notes held to the end (rain, the last chord) held to the new end, and
**Write again** brings the composed version back. The gallery's calculator can set the
length to fit your photos. New seeds choose their own instruments, unless **Keep sounds**
is lit; a new style always brings its own. Every step can be undone.

### Mashups

Switch on **Mashup** at the top of the Score tab's Style pane, then pick two or three
styles in order (① leads, ② and ③ join it; click one again to take it out) and press
**Make mashup**, or press **🎲 Random mashup** to have two or three styles picked for you
(two more often than three) and written with new notes, the picks shown numbered so you
can change them and make it again. The lead sets the tempo, metre, sections, key, hall and title; each of
the others writes its own parts to the same sections, in the key nearest the lead's
that uses the same notes (the same tonic where the modes differ by one note; otherwise,
say, B♭ Lydian beside D minor), and its tracks are named for it (**Drone · Deep
Field**). The sections take turns: the lead leads the first and last, the others the
ones between in turn, and whoever isn't leading plays under (the lead about 5 dB down,
the others about 10), crossfading over two bars. The turns are the tracks' bar
levels, so you can redraw them. 🎲 New piece and New notes keep the mashup; choosing a
single style (with Mashup off) leaves it, and so does **⎋ Leave mashup** under the switch,
which writes the piece again as Nocturne. **Save this mashup** adds it, with its seed,
key, tempo and length, to the **Mashups** pane below; save as many as you like (a second
with the same name is numbered, and one saved already isn't added twice). Click a saved
one to make it again (it's lit while the piece is that mashup), × to take it out of the
list. From the command line: `kibble-481-cli compose
out.kibble --style tarn --with deep-field` (or `--with canopy,pursuit` for three).

### Remix

The **Remix** pane, under the Style pane, makes the piece (a mashup or a single style)
into another one from where it is. Set how far with the **Amount** dial, from very slight
(left) to radical (right), and press **🔀 Remix** beside it. Press it again for another remix; ⌘Z brings the last
one back. The further the dial goes, the more changes, and in bigger ways:

- **Any amount**: every track's dials turn toward somewhere new. Variety turns by the
  amount, density and complexity by less (a little of either is heard at once), and a
  track may get another set of variations. Toward 0 they're only nudged.
- **From 30%**: in a mashup, other styles lead some of the sections (the turns drawn
  again).
- **From 45%**: breakdowns. In some sections a few tracks drop out, fading out over a
  bar and back in at its end; most always keep playing.
- **From 60%**: new notes. Some tracks are written again with a new seed, in the
  piece's key and sections (up to over half of them at 100%). The piece then counts as
  edited.

The drones are the style's ground: only their variety turns (so they change shape
slowly), and they never drop out or get new notes. The beds of ambience and the sound
effects are left as they are. From the command line, `--remix 70` remixes a newly composed piece by
70%.

### Fogline's controls

Choosing **Fogline** (the Foundation group) opens the **Fogline controls** pane under
the Style pane. It's a starting point, not a finished score: build it up layer by layer
with its dials, then shape it further with the tracks' own dials, Remix, sections and
mashups. Each dial runs 0 to 10. **0 leaves it at the base sound** (its hover says where
that sits); 1 to 10 run from its low description to its high one. The piece is written
again as you let go of a dial, keeping the tracks' own dials (Dens, Cmplx, Vary), its
key and its chords, so turning a dial reshapes the same piece. **Back to the base** sets
every control to 0. The layers stand two to a column, with the evolution beside them, or
under them when the panel is narrow.

- **Low end**: **Depth** (low: thin and light, the drone an octave up and no sub; high:
  deep, slow sub swells felt more than heard), **Warmth** (low: cool, pale and glassy;
  high: thick, woolly and amber, and a warmer drone), **Drift** (low: static; high: the
  drone swelling every 20 to 30 seconds).
- **Pads**: **Density** (low: a single tone; middle: two or three layered pads, the Mist
  Pad and Haze joining; high: a dense wall of slow harmonics), **Bright** (low: dark and
  muffled; high: a soft, airy shimmer, an airy choir joining high up), **Tension** (low:
  open, pure fifths; middle: gentle added ninths; high: suspended, softly unresolved).
- **Space & weather**: **Space** (low: close, a room; high: a vast cathedral with endless
  tails), **Wetness** (low: dry, clear air; middle: a damp haze; high: rain-soaked fog
  with a very quiet drizzle as a bed), **Width** (low: centred; high: wide and
  surrounding, the pads panning slowly).
- **Texture**: **Grain** (low: clean; middle: tape haze and hiss; high: granular dust and
  a worn crackle as a bed), **Organic** (low: pure synthesis; middle: a hint of bowed
  strings; high: bowed strings, organ and choir drones).
- **Evolution**: **Sections** (1 to 8 connected parts; changing it writes the
  arrangement afresh at the piece's length), **Contrast** (low: nearly the same
  throughout; high: clear shifts in density, brightness and depth between parts), and
  the **arc**: **Slow bloom** (builds, then thins), **Steady tide** (flat), **Descent**
  (light to dark), **Dawn lift** (dark to light) or **Breathing** (two swells).

The rules hold whatever you set: no dial moves more than two levels between
neighbouring sections, the key and mode stay the same throughout, and every change is
gradual, gliding from the middle of one section to the middle of the next with no
break. A layer is only a track while a dial calls for it, so turning a dial up can add
tracks (the Sub, Mist Pad, Haze, Harmonics, Air, Bowed, Organ, Choir; Crackle and Drizzle
beds) and turning it down takes them away. Turning a dial brings the sounds and mix it
asks for, so a sound you chose for one of its tracks goes back to the controls' own. New
notes and 🎲 New piece keep the controls.

From the command line, `--controls` sets them:
`kibble-481-cli compose fog.kibble --style fogline --controls depth=8,density=3,organic=6,sections=6,contrast=7,arc=descent`.

## The instrument

**The synth** is a two-layer polysynth modelled on how the Yamaha CS-80 is built (the
instrument behind most early-80s neon-noir scores), not on any particular recording. Every
note plays two full voices together, each with:

- band-limited saw and pulse oscillators (pulse width swept by the LFO), a sine that can be
  frequency-modulated (bells, tine pianos), noise, and drive
- a resonant high-pass and low-pass, 12 dB/octave like the CS-80's, with its own envelope,
  key tracking and velocity ("initial touch")
- its own amplifier envelope, level, octave (32' to 2'), detune and pan

Around them: glide (poly or mono/legato), **sag** (the pitch droops as a released chord dies
away, the signature of that brass), a **ribbon** bend range up to two octaves, analogue
**drift**, ring modulation, stereo spread, and **touch** (aftertouch) that brightens, adds
vibrato or bends, as the CS-80's second touch did. Sixteen voices. In the Sound tab the
patch is laid out in strips like the mixer's: Layer I and Layer II side by side (each
switched on and off by the lamp by its name), then Glide, LFO and Touch; every setting is
a small dial, straight up at its usual setting, and every choice (octave, LFO shape, mono
legato) a neon lamp.

Above the strips, **Signal flow** draws how the patch is wired, live: each layer's chain
(oscillators, drive, high-pass, low-pass, amp) into the mix and out, and between the two
layers the sources that move them (the LFO, the filter and amp envelopes, velocity, touch
and key tracking), with a line from each to what it's turned up on. A block is lit while
it does something (a high-pass at 20 Hz, or drive at nothing, is dim), and its colour is
the colour beside its group of dials below; hover one for the dials that set it.

69 factory patches, all original: eight brass, nine pads, six strings, nine leads,
seven basses, six bells, four keys, four plucks, thirteen drones and three atmospheres. Among them are
the sounds the CS-80's design is known for: brass that blooms and sags, strings with a
delayed vibrato, resonant high- and low-pass "voices", a solo horn played with touch,
ring-modulated bells, a clavinet and an organ. The bells keep to whole-number FM and ring
ratios with no detune or drift, so they ring exactly in tune (a test measures it). Patches save and load as `.ddpatch` files.

**Alternatives for every part.** Each track has a role (brass, pad, strings, lead,
answer, bass, bells, pluck, keys, drone, city, drums), and the Sound tab offers that
role's alternatives from a dropdown under the track in the track list, synth patches and
SoundFont presets together (stopped, choosing one plays a short preview): brass
from Neon Brass to the FreePats synth brass and a GM brass section, bass from Sub Pulse
to a fretless, and so on, 143 in all. Each
alternative is level-matched by measurement (within 1.5 dB of its role's usual sound), and
swapping keeps the track's mix. The composer chooses from the same lists.

**Rain from real recordings.** Nine CC0 field recordings. Most are pitter-patter you can
count drops in (taps on a window-sill, drips, drops on an umbrella, soft rain on a roof,
drops in a back street), chosen by measuring how far the drops stand above the quiet
between them; light rain, and three denser washes (rain on a window, a wet street with
traffic, heavy city rain) are there when wanted. Each plays as recorded and keeps going for
as long as the note is held, moving between random stretches with slow crossfades so it
never audibly loops. Credits in [`assets/samples/README.md`](assets/samples/README.md).

**Ambience.** The field sounds under the music (rain, thunder, a machinery hum, a neon
buzz, tape hiss, vinyl crackle, a far-off radio, birdsong, a playground, crickets, a
breeze, a ship's engines and life support, and a clock's **tick tock** or **tick tick**) aren't tracks of notes but beds of
ambience, listed under the tracks: each a compact row with **M** to mute it, its name (a
long one scrolls slowly to its end while the pointer rests on it), a fader lying down with
its level lit along the top and discreet marks at -40, -18, 0 and +6 dB, in the meters'
green, amber and red (the far left is silent), and a × to take it away. Click a rain's
name to choose which of the nine. **+ Add** puts any of them under the
music. Every bed runs the whole piece, from the first beat to the last bar, and follows it
as it is made longer or shorter, so none stops early. At the end each bed fades out with
the music, over its last two bars (between 6 and 15 seconds), so what it left in the reverb
dies away with the instruments' tails rather than stopping on the last beat. How loud each is, and whether it
plays, is yours to set (thunder claps before the sections). The clock ticks on every beat
at the piece's tempo: **Tick tock** a tick and then a lower, softer tock, **Tick tick**
every beat the same tick. Each
style brings its own (Canopy birdsong and a breeze, Tarn crickets, a breeze, tape hiss and
crackle, Nocturne its rain, Noir none); the score's own effects (risers, booms, distant
metal) stay a track, **Effects**. They play, render and export as before; pieces saved
before open with their City tracks split into beds the same way, sounding just as they did.

**The city kit** (from Ambient MIDI Generator, synthesised): machinery
hum and a buzzing neon sign that loop for as long as you hold the key, thunder, distant
metal, sub booms, braams, risers, reversed cymbals, glass grains, drones and timpani; a
derelict ship's hull groaning and pipes clanging (both tuned), steam hissing, metal
scraping, a clock's tick (and, played softly, its tock), and throbbing engines, a life-support pump and tape hiss that loop for
as long as you hold them; a far-off radio's static, a record's crackle, birdsong, a
playground across the field, crickets in the grass and a breeze through the trees,
looping too; and a
drum kit on the General MIDI drum keys: dull and heartbeat kicks, a gated snare far off,
taiko toms, tabla, shaker and a ticking clock.

**SoundFonts** for everything sampled. Seven are bundled, all licensed for commercial music
and redistribution (see [`soundfonts/README.md`](soundfonts/README.md)): GeneralUser GS (piano,
koto, shakuhachi, shamisen, choir, taiko…), Ambient Electronic, and five CC0 FreePats banks
(analogue and FM synth brass, a sweep pad, a bell pad, a sampled tenor saxophone).
`tools/fetch_soundfonts.sh` adds five more CC0 banks (FM piano, tubular bells, timpani,
synth choir, upright piano), pinned by checksum; `--musescore` adds MuseScore_General (MIT).
Load any other `.sf2` from the Sound tab.

## Playing and recording

- A **MIDI keyboard** plays the selected track as soon as it is plugged in: notes, velocity,
  pitch bend, modulation wheel, sustain pedal and aftertouch.
- The **computer keyboard** plays too: A W S E D F T G Y H U J K O L P ; (Z X change
  octave, C V how hard).
- The **performance strip** under the roll has a clickable keyboard (lower on a key plays
  harder), a **ribbon** that bends and springs back, a **mod wheel**, a **touch** strip
  (aftertouch) and a **sustain pedal**.
- **Record** (⇧R) onto the selected track: a bar of count-in, an optional click, and it
  keeps going past the end. Takes add to the track or replace what they play over, and can
  be quantised. Controller moves are recorded with the notes. Notes are stamped with the
  moment you heard them, allowing for the audio buffer.
- **Loop** a range of bars (⇧-drag on the ruler) to work on a phrase.
- **Panic**: the red **!** at the far left of the transport stops playback and silences
  every note and the reverb's, echo's and tape's tails at once, for a clean start.

## Editing

- **Piano roll**: click to add a note and drag out its length; drag to move (⌥ copies);
  drag the end to resize; double-click or right-click to delete; ⇧-drag to select. ↑ ↓
  transpose (⇧ by octaves), ← → nudge, Q quantise (⇧Q ends too), ⌘D duplicate, ⌘C ⌘V
  copy and paste at the playhead. The other tracks show faintly behind.
- **Density, complexity and variety**: three small dials on each track, beside its mute
  (over solo). Density and complexity straight up, and variety all the way left, play
  the notes as written; the written notes never change. **Density**
  left leaves out the weakest notes first (off the beat, short and soft), down to about
  the strongest sixth, and near the end lets the few left ring on into the space; right
  fills the gaps, striking held notes again and echoing hits, on the quavers and then the
  semiquavers, more and more chords broken into arpeggios (up, down, or up and down).
  **Complexity** left plays fewer notes of each chord (the bass and top kept longest) and
  fewer of the different notes in each bar's arpeggio or line (the lowest and most played
  kept longest), and near the end bares chords to open fifths; right adds the chord's top
  an octave up, then its bass an octave down, and doubles some single notes an octave up,
  then colours chords with the scale's next note above their top (sevenths, ninths),
  harmonises a melody a third below and fills its leaps with passing notes, all in the
  piece's key and mode (on a drum kit: fewer drums, the kick and snare kept; then soft
  ghost notes).

  **Variety** (Vary) changes the notes themselves, where the other two play more or
  fewer of them. It's how a style becomes a place to start from rather than a finished
  piece. Turned up, more and more notes change, and in bigger ways:
  - **a line**: a note moves to its neighbour in the key (off the beat) or a third away
    (on it; a bass line jumps the octave instead). Notes gain grace notes, turns on long
    notes, and anticipations a quaver early. A bar of a melody goes up or down the
    octave; past halfway, a bar can be turned upside down (its intervals mirrored in
    the key) or played backwards.
  - **chords**: voiced another way (the bass up the octave or the top down), rolled like
    a strum, or given a suspension (a middle note a step up, falling back halfway
    through). Past halfway, a held chord breaks into a figure over its held bass (up,
    down, up and down, or low-high-middle-high), in quavers, or semiquavers near the top.
  - **held notes and chords** (two bars or more: a drone, a pad): cut into spans of two
    or four bars, the first as written, with something blending in over the others for
    a while. Over a drone, a soft layer (its fifth, the octave above or below, the
    ninth); further up, the drone itself moves for a span to a root a fourth or a third
    below (the old root still in the new one's chord) and back. In a held chord, a voice
    rises a step for a span, a layer is added above it, or it's voiced another way. A
    drone changes its shape slowly rather than holding one sound all the way through.
  - **drums**: a fill at the end of every fourth bar (snare into the toms) and a crash
    on the bar after; a snare hit as a clap; a kick pulled a quaver early.
  - **sound effects** are left as they are.

  Everything stays in the piece's key and mode. Density and complexity then work on the
  notes as varied. Each track has its own set of variations, and New notes and Remix
  choose others.

  The roll shows notes left out (or varied) faded, and notes added (or what they were
  varied to) as outlines. Playback, WAV and MIDI export play them as heard. Double-click
  a dial to put it back.
- **Pachinko** (Effects tab): two note gates, A and B, after a eurorack random-gate
  module, in one box with their Routing grid. Each drops a ball every step (1/16, 1/8, 1/4 or a bar); it lands left with the
  **Chance** set, else right. Route a track (the Routing grid beside them) to a unit's
  **L** output and it plays only the notes struck in steps whose ball fell left; to its
  **R** output, only the others. One track on L at 30% plays about three steps in ten; a
  second on R of the same unit plays exactly the steps the first leaves out. A chord's
  notes share their step's ball. **Déjà vu** at 0 drops a new ball every step; turned up,
  more of them repeat the ball from **Length** steps before, and all the way round the
  pattern loops for ever (turn the chance then to thin or fill that same pattern).
  **Pattern** drops a different set of balls. It is worked out from the step number, so
  the same settings play the same notes live, after a seek, in a WAV and in exported
  MIDI; the roll fades the notes it holds back. Live playing isn't gated.
- **Sections on the ruler**: drag a section's name to move it; right-click it for its
  menu (name, part, new notes, copies, delete, the loop); click it to move the playhead.
- **Volume** (in the lane's menu): the selected track's volume bar by bar, on top of its
  fader (100 is the fader's level). Drag to set bars, sweeping across several to set each;
  the volume ramps between the bars you set and holds after the last, so bars you haven't
  set, new sections included, follow their neighbours. Right-click a bar to let it follow
  again; **Clear** sets them all back. The levels move with their sections when you
  rearrange them, outlast a new seed or style, and reach the MIDI file as its volume
  controller (CC7, a step a beat through ramps). In the mixer, a track with bar volumes
  shows where they have it as the music plays: an orange marker on its fader and a ▸
  readout, the fader itself staying where you set it.
- **Ambience rows** under the roll: when the piece has beds of ambience, each has its own
  volume row between the notes and the lane, so the music's tracks sit above and the
  ambience apart below (the notes move up to make room). A row works like the Volume lane:
  drag to set the bed's volume bar by bar through the piece, right-click a bar to let it
  follow again. Click a bed's name (in its row or in the Ambience list on the left) to
  pick it; its row grows taller to draw in.
- **Lane** under the roll: velocities, or draw the mod wheel, touch, pitch bend, brightness
  (CC74, the synth's filter) or expression.
- **Overview** of every track above the roll, the selected track's row taller so its
  notes show in more detail (each at its pitch, brighter the harder it's played, with a
  faint line at each C); **sections** on the strip above the ruler
  (drag a section's name before or after another to move it, notes and all; drag its end
  to resize it, a bar at a time). In the **Edit** row above the names each section has its
  buttons: **↻** new notes, copy before, copy after, and **×** delete;
  also ordered in the Score tab. **⏮ ⏭** in the transport (or **[** and **]**) jump to the
  start of this section or the one before, and to the next, and bring it into view. The
  **playhead** has a strip of its own above the sections: click there to move it, or drag
  its handle to scrub, without touching a section.
- **Zoom**: the **− +** buttons beside the tracks' **+ Add** zoom the roll in and out
  about the middle, and **[ ]** shows the whole piece; ⌘-scroll or pinch zoom about the pointer, ⌥-scroll
  zooms the keys.
- **Tracks**: click anywhere on a track to select it (the selected track is the one a
  keyboard plays and Record records onto); double-click its name (or Rename in
  its right-click menu) to rename it. Drag a track by its ≡ grip to move it up or down
  the list, or by its name in the overview (up or down) or the mixer (left or right), to
  put tracks that belong together side by side: the track list, overview and mixer always
  show the tracks in the same order; its **×** deletes it (⌘Z brings it back; the last track stays). **+ Add** adds a track of any role, with its sound
  and the notes the piece's style writes for that role (a second track of a role plays a
  line of its own). A role the style doesn't write, or any role in a piece that wasn't
  composed, still comes with notes: a part for the role written over the chords the piece
  already has (read bar by bar from its notes), quieter in an Intro or Fade. New pieces
  write added tracks again for their roles.
- Undo and redo (⌘Z, ⇧⌘Z) for everything.

## Mixing

Each track has a strip: a neon lamp, lit while the track is heard (not muted, nor silenced
by another track's solo; the track list has the same lamp), pan and width, the fader with
mute, solo and the ensemble chorus (the beds of ambience have their levels under the track
list instead), and at the foot four small dials: reverb and echo sends over a **low cut** and a **high
cut**. Each dial points straight up at its neutral setting (reverb at the usual 35%, no
echo, both cuts off): turn the reverb either way, the echo and low cut right, the high cut
left. Drag up or right to turn clockwise; double-click for neutral. The cuts (12 dB an
octave, 20 Hz–20 kHz) filter the track's sound after its instrument, so they work the same
on the synth, the kits and SoundFonts: a SoundFont has no high-pass of its own and only
some presets answer the brightness controller, so the filter isn't left to it. They are
saved with the project but, having no standard MIDI message, aren't in an exported MIDI
file for other programs.

Under the dials is each track's **compressor**, after the cuts and before the fader: it
turns the loudest moments down so a part sits steadily in the mix. Press **C** to turn it
on; it starts from settings for the track's part, aiming to take 3 to 6 dB off the loudest
notes:

| Part | Ratio | Attack | Release |
|---|---|---|---|
| Lead, Answer | 3:1 | 15 ms | 100 ms |
| Bass | 4:1 | 15 ms | 120 ms |
| Drums | 4:1 | 25 ms (slow, so each hit keeps its front) | 100 ms |
| Everything else | 2:1 | 20 ms | 150 ms |

The bar beside **C** shows how much it is taking off as the music plays. Then lower
**Thresh** until the loudest notes lose 3 to 6 dB, and set **Ratio** (how hard), **Attack**
(how soon it acts) and **Release** (how soon it lets go). **Make-up** brings the level back
afterwards. Each dial points straight up at the part's setting; double-click to return to
it. However far over the threshold the sound goes, the compressor never takes off more
than **6 dB**, so a track keeps its life; the bar turns amber when it's at the most. Both
sides of a track are compressed together, so nothing shifts in the stereo picture. The
compressor is saved with the piece; it isn't in an exported MIDI file.

Shared effects (from Ambient MIDI Generator): eight reverb spaces including
**Noir** (a vast, dark 1980s digital hall), Shimmer and Black Hole; a tempo-synced tape
echo; a string-machine ensemble; worn **tape** over the whole mix (wow and flutter,
saturation above a knee, a dulled top; off unless a style or you turn it up);
**Warmth**, analogue warmth over the whole piece, switched on and off by its lamp in the
Ensemble strip (a valve stage's soft saturation, mostly even harmonics, with a lift in the
low mids and a softened top, at about the same loudness, so it adds colour rather than
volume; not tape: no wow, no hiss; **Warm** sets how much); A = 440/432/415 Hz. The Effects tab is three small strips like
the mixer's, Reverb, Echo and Ensemble: each choice (the reverb space, echo time, shimmer
interval, tuning, and Freeze and Ping-pong) is a neon lamp and its name, lit when chosen;
click one to choose it. Under them are the settings as small dials, two to a row, as on
the mixer (the shimmer's own are greyed out in the other spaces).

The meters (and the small ones in the track list and the ambience) read like VU lamps:
**green** below -18 dBFS, the alignment level (EBU R68's digital 0 VU, a 0 dBu sine),
**amber** from there to 0 dB, **red** at 0 dB (taken as -0.5 dBFS, just under full scale:
the mixes' own ceiling is 0.95). Each zone shows faintly even in silence, and the faders'
grooves carry the same zones: red above 0 dB (gain added), amber down to -18, green below.

## Getting it out

Saves and exports suggest a name made of the piece's title, its seed and the time in UTC,
such as `Last Monorail - seed 475994 - 2026-11-11T143233Z.wav`, so versions of one piece
sort together and never overwrite each other (stems and the gallery export's files too).

- **Project** (**Save**, ⌘S): a `.kibble` file, which is a zip archive (Kibble-481 opens
  it as one file; any unzip tool shows what's inside): `project.json` (the tracks, notes,
  instruments, every volume and the mix, the sections and the style), `gallery.json` (the
  photo folder, your order and the timing), `soundfonts.json` (where each SoundFont the
  tracks play was), `score.mid` (the score for other software) and `kibble.json`. Opening
  it loads those SoundFonts again from where they were, or from the same place relative to
  the `.kibble` if they moved with it (the photo folder too). If a SoundFont can't be found,
  a message says so (**OK**), and each track that played it plays the sound its style gives
  that part instead, at the same volume. It works the same on macOS and Windows; a file
  moved from one to the other finds its photos and SoundFonts when they sit in the
  `.kibble`'s folder (or below it). Files saved before 0.15.5 (one JSON document) and
  `.ddream` files still open.
- **MIDI file**: type 1, a track per track, with tempo, metre, section markers, programs,
  controllers and the mix. Synth tracks carry the nearest General MIDI program; the kit and
  city FX land on the Ambient Electronic SoundFont's Trailer Kit (48) and Trailer FX (119),
  which share their keys, so a DAW with that font plays them right. The project is embedded
  too, so Kibble-481 reopens its own MIDI files exactly.
- **Soundtrack (WAV)**: 24-bit, 48 kHz (what video editors work at), the mix exactly as heard,
  with its reverb and echo let ring out until they fall below -50 dBFS, then faded away
  over two seconds (up to a minute in all). A video is as long as its soundtrack.
- **Stems**: a WAV per track, each with its reverb and echo, for mixing in your editor
  (Final Cut's audio lanes, Resolve's Fairlight page) or a DAW.
- **Export** the gallery (Gallery tab, **Plan and export**; or the Export menu) for your
  video editor: choose a photo folder, then **Final Cut Pro…** or **DaVinci Resolve…** and
  a folder. Either gives you the soundtrack, an `.fcpxml` timeline (Final Cut Pro XML 1.9,
  which both editors read) with every photo at its change, the transition you chose and
  the soundtrack beneath, and the piece itself as a `.kibble` to come back to, which
  holds everything (**Stems too** adds a WAV per track). They differ only in the markers, each as its
  editor reads them best:
  - **Final Cut Pro**: a marker at each image change, in the timeline (on the
    soundtrack), and the dissolves as Final Cut's own Cross Dissolve. In Final Cut:
    **File › Import › XML**, pick the `.fcpxml`; it makes an event and a project with
    the photos and soundtrack in place.
  - **DaVinci Resolve**: the changes as `.edl` markers beside the timeline. In Resolve:
    **File › Import › Timeline**, pick the `.fcpxml`, let it import the media; for the
    markers, **Timelines › Import › Timeline Markers from EDL** and pick the `.edl`.

  Each image is on screen **with the chords** (the
  default for a new gallery: a whole phrase of the score, its chord length times one, two,
  four, eight or sixteen, or a half or quarter of a long chord, starting on a chord
  change, the intro rounded up to whole chords to match, so the pictures never cut three
  bars into a four-bar phrase; a score that changes chord every three bars can be
  **written in square phrases**, one, two or four bars a chord, with a button there), for
  **exact seconds** (every
  one the same, wherever the bar lines fall), **on bar lines** (the nearest whole bars, 4
  to 16 s, moved onto the music's accents if you like), or a set number of **bars per
  image** (2, 4, 6, 8, 12, 16 or any; usually even, as phrases come in twos), whatever
  the tempo. Between them: a **crossfade**, a **fade to black** and up again, or a
  **cut**, with the fade's length yours; or every photo can **fade in** from black as it
  starts, **fade out** to black as it ends, or **fade in and out**, each fade its own
  length in half seconds, shorter than the time aimed for (both fit within the shortest image). Fading out, or in and out, the first photo
  has its own fade in (**First image fade in**: fading out only, the others cut in; in and
  out, 0 keeps it as the others); and **Stretch final fade** draws the last photo's
  fade out on to the very end of the soundtrack, so it reaches black as the reverb tail
  dies away. The plan
  always follows the score as it stands, with no more images than photos (the rest goes to
  the outro). The **calculator** in Plan and export works out, before you change
  anything, how many images the score holds and what's left over, and how many bars your
  photos need with the intro and outro (the outro can be 0 bars: the last photo runs
  to the end of the music), and says how far to trim or lengthen the score.
  It lists the sections with their lengths now and the lengths proposed, the change shared
  among them in proportion (whole 4-bar phrases where the sections are made of them, any
  bars over going to the last section); change any proposal there, or leave them and drag
  the sections' ends in the piano roll. **Set the sections to these** applies them: each
  section whose length changes is written again at its new length. The calculator weighs
  the **tempo** as well: with the chords or in bars per image the tempo sets how long each image is on screen
  (the sections how many the score holds), so it offers the tempo that gives the time you
  aim for, with a table of each bar count's time now, the tempo for your time and the
  bars your photos would need; in seconds it offers, where one exists, the tempo at which
  the sections as they are hold every photo, instead of changing them. With the photos
  counted, the plan places every one the score holds, following the music only in where
  each change falls.
- **Reorder images** (Plan and export): the folder's photos as thumbnails in a pane, in
  two rows.
  - **The timeline** (above): drag the photos into the order you want, or right-click
    one to send it to the front or the end, or click one and move it with ← →. The first
    opens the gallery. Under each is roughly when it appears in the score as it stands,
    and for how long. Those past what the score holds are marked **Not shown**.
  - **Left out** (below): the folder's photos that aren't in the timeline. Drag a photo
    down to take it out (or select it and press Delete, or **Leave out**), and up to put
    it back where you drop it (or Return, or **Put back**).
  - **Look in the folder again** picks up photos copied into the folder since; they join
    the timeline's end. **Folder order** puts the timeline back in the folder's order.
  - Drag the pane's edges or its corner to make it, and the pictures, bigger. The bar
    between the rows gives either more room.
  - **Original | Short** at the top: in **Short** each picture shows a 9:16 crop, what
    an upright YouTube short keeps of it, the rest dimmed. Drag the crop to move it
    (it stops at the photo's edges), drag a corner to make it bigger or smaller (the
    opposite corner holds; it stays 9:16), double-click it for the middle again. Drag a
    picture by its name to reorder it in this mode. A photo you don't crop shows its
    middle.
  - **Save and close**: both exports use that order (**Your order** under Photos) and
    leave out what you left out. Photos added to the folder later go at the end. Saved in
    Short, the crops are kept with the piece and the video export is set to Short.
- **Gallery as HD or 4K video** (Export menu, or **Export video** at the foot of Plan and
  export, three buttons badged **SD** for the quick preview, **1080** and **4K**): the same photos over the
  soundtrack as a finished 1920×1080 (HD) or 3840×2160 (4K UHD) H.264 video (`.mp4` or `.mov`, AAC audio, Rec. 709)
  at the gallery's frame rate (24, 25, 30, 50 or 60). A **quick preview** renders the same
  video at 854×480, encoded fast, to check the timing and fades before the full render;
  its soundtrack is the same full-quality mix, and the gallery keeps HD or 4K as its
  choice. Every frame is drawn from the same
  schedule as the exported timeline, so each change and fade lands on the frame the
  timeline and markers give, and the video runs exactly as long as the soundtrack with
  its tail (to the next whole frame). Photos are scaled to fit, with black bars around
  portrait or odd-shaped ones.
- **Format: Original or Short** (above the video buttons): **Short** makes the same
  video upright for a YouTube short, 9:16: 1080×1920 (HD), 2160×3840 (4K) or 480×854
  (the quick preview), the score and its timings the same. Each photo is cut to the crop
  you set in Reorder images (Short), or its middle, and fills the frame. The video
  buttons show the size each makes; the suggested file name ends in `short`. The
  Final Cut Pro and Resolve exports stay landscape. It needs **ffmpeg**, which isn't bundled (macOS:
  `brew install ffmpeg`; Windows: `ffmpeg.exe` beside Kibble-481 or on the `PATH`; or
  set `KIBBLE_FFMPEG`). Beside the video goes the piece as a `.kibble` (saved with every
  video export, so you can always come back to exactly what made it); nothing else.
- **While an export runs**, beside its progress bar: the time it has taken so far and
  roughly how long it has left (worked out from how far it has got, so it settles as it
  goes: useful for a 4K video). When it finishes, the status says how long it took.
- **Only the `.kibble` is saved for you.** The video and editor exports save the piece as
  a `.kibble` beside them, which holds everything (the score as MIDI inside it); a MIDI
  file or a **Cue list (CSV)** (the image changes, with their times) is saved only when
  you ask for it from the Export menu.
- **Import** any MIDI file as a project, or add its tracks to this one. Files from Ambient
  MIDI Generator (Neon Noir, Megacity Rain, Neon Glide) get their score kit and city effects
  back.

## Command line

`kibble-481-cli` is the same engine without the window: it composes, renders and
exports exactly as the app does, so it's handy for batches, scripts and a quick listen.
On a Mac it's inside the app (`Kibble-481.app/Contents/MacOS/kibble-481-cli`); on
Windows it's `kibble-481-cli.exe` beside `kibble-481.exe`; from a checkout,
`./target/release/kibble-481-cli` after `cargo build --release`. Run it with nothing
after it for the full help. On a Mac, to type just `kibble-481-cli`:

```sh
alias kibble-481-cli=/Applications/Kibble-481.app/Contents/MacOS/kibble-481-cli
```

### Compose a piece

```sh
kibble-481-cli compose night.kibble --style tarn --seed 42 --bars 32
# "Evening Shore": Tarn, seed 42, A Dorian, 32 bars at 54 bpm, 9 tracks
```

It prints the title, style, seed, key, length, tempo and how many tracks it wrote. Open
the `.kibble` in the app to hear and edit it (File › Open…), or render it below.

- `--style` takes nocturne, pursuit, blackout, momento, noir, overcity, derelict,
  homeward, return, chamber, orbit, nebula, vigil, cinder, filmstrip, strata, canopy,
  tarn, glassmere, quiet-hours, deep-field, sunreel, mistlight, haar or fogline (Nocturne if left out).
- `--seed` picks the notes: the same seed, style, key, tempo and length always write the
  same piece. Leave it out for a new one each time.
- `--bpm` and `--bars` set the tempo and length (the style's own tempo, and 24 bars, if
  left out; Deep Field's own ten minutes, Mistlight's six minutes forty, Haar's seven
  and a quarter, Fogline's 80 bars).
- `--key` sets the tonic, 0 to 11 from C: 0 C, 2 D, 4 E, 5 F, 7 G, 9 A. Styles with a key
  of their own (Return, Orbit, Canopy, Tarn, Glassmere, Quiet Hours, Deep Field, Sunreel, Mistlight, Haar) set it
  first; `--key` after that moves it.
- `--with` mashes one or two more styles up under the first (see Mashups).
- `--controls` sets Fogline's controls as `name=value` pairs separated by commas: depth,
  warmth, drift, density, bright, tension, space, wetness, width, grain and organic (0 to
  10, 0 the base), sections (1 to 8), contrast (0 to 10) and arc (bloom, tide, descent,
  dawn or breathing). See Fogline's controls.
- `--remix` remixes the new piece by 1 (slightly) to 100 (radically), with its seed (see
  Remix):

```sh
kibble-481-cli compose drift.kibble --style tarn --with deep-field
kibble-481-cli compose chase.kibble --style nocturne --with canopy,pursuit --bpm 70 --key 2
kibble-481-cli compose remixed.kibble --style nocturne --with tarn --seed 7 --remix 70
```

`kibble-481-cli demo rain.kibble` writes the hand-written starter, Rain on Neon.

### Hear it, and get it out

```sh
kibble-481-cli render night.kibble night.wav                 # the mix, 24-bit 48 kHz
kibble-481-cli render night.kibble drone.wav --stem "Drone"  # one track alone, by its name
kibble-481-cli midi night.kibble night.mid                   # a standard MIDI file for a DAW
```

Rendering runs much faster than real time (a 16-bar piece takes a few seconds). A stem
is named as the track is in the app; in a mashup that includes its style, such as
`"Drone · Deep Field"`. `render` takes a `.mid` too, played on the app's sounds.

### Bring MIDI in

```sh
kibble-481-cli import sketch.mid sketch.kibble   # any MIDI file as a project, a track per track
```

### Photos to Final Cut Pro or DaVinci Resolve, or to a finished video

Both read the photos in a folder and lay them over the soundtrack; the gallery options
are as the Gallery tab has them, and anything not given is as the `.kibble` file has it.

```sh
# for Final Cut Pro: the soundtrack, an FCPXML timeline of the photos with its markers,
# and the .kibble
kibble-481-cli finalcut night.kibble out/ --photos ~/Pictures/harbour --fps 25 --hold 8

# for DaVinci Resolve: the same, with the markers as an EDL beside it
kibble-481-cli resolve night.kibble out/ --photos ~/Pictures/harbour --fps 25 --hold 8

# with each track as its own WAV too, for mixing in Fairlight
kibble-481-cli resolve night.kibble out/ --photos ~/Pictures/harbour --stems

# a finished H.264 video (needs ffmpeg); the app saves its .kibble beside it
kibble-481-cli video night.kibble night.mp4 --photos ~/Pictures/harbour --fps 25 \
    --transition inout --fade-in 1.5 --fade-out 0.8
kibble-481-cli video night.kibble night-4k.mp4 --photos ~/Pictures/harbour --4k
```

- `--photos <dir>`: the folder; `--by-date` orders them by the date taken rather than by
  name.
- How long each photo stays: `--hold <secs>`, or `--bars-per-image <n>`, or
  `--with-chords` (a photo per chord); `--fit-track` instead makes the piece as long as
  the photos need.
- `--fps 24|25|30|50|60`; `--4k` for 3840×2160 (else 1920×1080); `--preview` for a quick
  854×480 look at the timing, encoded fast (the soundtrack is the same full-quality mix).
- `--short` for an upright YouTube short (9:16, the sizes turned on end), each photo cut
  to the crop the `.kibble` has for it or its middle; `--original` for landscape.
- `--transition crossfade|black|cut|in|out|inout` with `--fade`, or `--fade-in` and
  `--fade-out`; `--first-fade-in <secs>` for the first photo; `--stretch-final-fade`
  holds the last one's fade to the end of the music.

### Ten pieces to choose from

A shell loop composes and renders a batch, each with its seed in its name (macOS and
Linux):

```sh
for seed in 1 2 3 4 5 6 7 8 9 10; do
  kibble-481-cli compose "glass-$seed.kibble" --style glassmere --seed $seed --bars 32
  kibble-481-cli render "glass-$seed.kibble" "glass-$seed.wav"
done
```

On Windows, in PowerShell:

```powershell
foreach ($seed in 1..10) {
  .\kibble-481-cli.exe compose "glass-$seed.kibble" --style glassmere --seed $seed --bars 32
  .\kibble-481-cli.exe render "glass-$seed.kibble" "glass-$seed.wav"
}
```

Then open the one you like in the app: its seed is in the Score tab, so New notes and
the dials go on from there.

### What's built in

```sh
kibble-481-cli patches   # the synth's factory sounds, by kind
kibble-481-cli fonts     # the SoundFonts loaded, and their presets
```

SoundFonts are read from the bundled `soundfonts` folder, or from `$KIBBLE_SOUNDFONTS`
if it's set.

## Layout

| Path | What |
|---|---|
| `crates/dd-dsp` | the polysynth (`poly.rs`, `patch.rs`), the city kit and its player, reverb, echo, ensemble. No UI. |
| `crates/dd-seq` | project model, timeline, the engine and mixer (live and offline), SoundFont instruments, recording and quantise, MIDI and WAV |
| `crates/dd-gallery` | slideshow timing, the frame schedule (`shots.rs`), the FCPXML timeline and EDL markers (`resolve.rs`, for Final Cut Pro or Resolve), the `.kibble` document, the gallery export, the HD and 4K video export (`video.rs`, via ffmpeg) |
| `apps/dd-desktop` | the egui app (`kibble-481`); `about.rs` (version, details, licences), `update.rs` (the update check) |
| `apps/dd-cli` | `kibble-481-cli` |

`./tools/bundle_macos.sh` builds `dist/Kibble-481.app` with the icon, both binaries and the
SoundFonts. After changing dependencies, `./tools/gen_licenses.py` rewrites the About
window's list of third-party crates and their licences (a test checks it matches
`Cargo.lock`).

## The settings drawer

The Sound, Effects, Score and Gallery tabs are in a drawer on the right. Click the
handle on its edge (the strip with a chevron) to slide it away and give the piano roll
the whole window, and again to bring it back; dragging its edge narrower than it goes
puts it away too. It stays as you left it.

## The menus

On a Mac, the menu bar's **File** menu has new pieces, **Open…** (⌘O), **Open Recent**,
**Add Tracks from a MIDI File…**, **Choose the Gallery's Photos…**, **Save** (⌘S), **Save
As…** (⇧⌘S) and **Export** (MIDI, a cue list, WAV, stems, the gallery for Final Cut Pro or DaVinci
Resolve, HD and 4K video), the
same as the window's own **File** and **Export** menus. **Help › Kibble-481 Guide** (⇧⌘?;
on Windows, in the File menu) opens the Guide: these pages on composing, the instrument,
playing, editing, mixing, exporting, Preferences and About, read in the app.

## Preferences

**Kibble-481 › Preferences…** (⌘,; macOS calls it Settings…; on Windows, in the File
menu) holds settings for the app as a whole, kept between runs. **Sleep priority** (on
by default): after 10 seconds of silence with playback stopped the sound output pauses,
so the computer can sleep (a running output keeps a Mac awake); it starts again the
moment anything plays, though the first note from a keyboard after a pause may come a
moment late. Off, the output runs all the time and every note is instant, but the
computer stays awake while Kibble-481 is open.

## About

**Kibble-481 › About Kibble-481** (on Windows, in the File menu) opens About: the version and the git commit it was built from, a quick
guide to playing and recording (keys, MIDI, the ribbon, the roll), what the app
does, where this copy keeps its settings and SoundFonts, the licences of the app and of
everything bundled with it (SoundFonts, rain recordings, typefaces, interface design) with
their full texts, and every third-party crate compiled in, with its licence. **Check for
Updates…** asks GitHub's public releases API for a newer version (nothing about you is
sent); with **Check at startup** on (the default) it asks when the app opens, and a ⬆
button appears in the top bar when there is one.

## Built from the other projects

Much of Kibble-481 is lifted from [Ambient MIDI Generator](https://github.com/catskinroyale/ambient-midi-generator)
(MIT) and, through it, [BW Darkroom](https://github.com/catskinroyale/bnw-darkroom) and
LightCraft: the reverb, echo and ensemble; the city kit and the Ambient Electronic font; the
mixer's channel strips, fader law and meters; the slideshow planner and timeline exporter;
the theme, widgets and screenshot mode. Each copied file says where it came from and what
changed. The workspace follows Film Darkroom's `crates/` + `apps/` layout so the repos can
be combined later; see `docs/decisions.md` (D2).

## Tests

```sh
cargo test --release --workspace
cargo clippy --release --all-targets -- -D warnings
KIBBLE_SCREENSHOT=window.bmp cargo run --release -p dd-desktop   # picture of the window, then quit
```

The tests cover the composer (40 seeds at five tempos, metres and lengths: it fills the
length exactly, keeps the rain falling throughout and uses only bundled sounds; every style
likewise; Noir without any rain or city sound; intros; chords about six seconds apart;
edits detected), the track cuts (on a SoundFont too), the recorded rain (steady for far longer than its
recording, heavier when harder, dying away when released), every factory patch (it sounds, stays in level and dies away), glide, sag,
sustain and voice stealing; the kit; event order and chasing; recording and quantise; MIDI
round trips and import; deterministic, correctly levelled renders through the bundled
SoundFonts; loop and count-in; and the gallery landing on the score's sections.

## Licence

The code is under the [MIT License](LICENSE). The SoundFonts keep their own licences
(`soundfonts/`). The interface theme and widgets are adapted from BW Darkroom and LightCraft
(MIT, `assets/LICENSE-LightCraft-MIT`). The rain recordings are CC0 (`assets/samples/`). The typefaces (Michroma, Share Tech Mono, VT323,
Cutive Mono, Sorts Mill Goudy, Jost and Inter) are under the SIL Open Font License 1.1
(`assets/fonts/OFL-*.txt`).

Kibble-481 is an independent project. Its sounds are original and written in the spirit of
early-1980s polysynth film scores; no film, composer or instrument maker is affiliated with it.
