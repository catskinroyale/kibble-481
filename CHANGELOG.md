# Changelog

## 0.19.0 — 2026-12-25

- **The settings panel stays on screen.** Turning Fogline's dials (Organic, most often)
  made the panel wider and wider until its left side was out of reach and only a restart
  brought it back. It keeps its width now, and nothing in any tab can push it past the
  window's edge.
- **Fogline controls** take less width: Pads sit under Low end and Texture under Space &
  weather, with Evolution beside them, or underneath in a narrow panel.
- **Smoother playback**: editing while playing no longer strikes every held note again on
  every track; only what changed is heard. Turning a synth's dial leaves held notes
  sounding.
- **No click when a track is removed** while playing: it fades out, as a mute does.
- **Dials, faders and sliders** move as soon as you drag them, without sticking first.
- **Push buttons**: Random mashup, Make mashup, New piece, New notes, Write again and Save
  this mashup are raised buttons that sink while pressed, so a lamp always means something
  is on or off.
- **Remix** is a dial with its button beside it.

## 0.18.0 — 2026-12-20

- **YouTube shorts**: the gallery's video can be made upright, 9:16, from the same
  score.
  - In **Reorder images**, switch to **Short**: a 9:16 crop sits over each picture.
    Drag it to move it, drag a corner to resize it, double-click it for the middle again.
    **Save and close** keeps the crops with the piece.
  - **Export video** has a **Format** switch, **Original** or **Short**; the quick
    preview, HD and 4K all work in either (480×854, 1080×1920, 2160×3840 as a short).
    A short honours your crops, and a photo you didn't crop shows its middle.
  - `--short` (and `--original`) for `kibble-481-cli video`.

## 0.17.0 — 2026-12-20

The first Windows build since 0.16.0, so on Windows it also brings 0.16.1 to 0.16.3:
Variety and Remix, sections that keep their held notes, and Reorder images in two rows.

- **Fogline**, a new kind of score in a new Foundation group: not a finished piece but a
  base to build on. A calm, wet, foggy ambient drone for black-and-white landscapes,
  shaped by its own **Fogline controls** in the Score tab:
  - **Low end**: Depth, Warmth, Drift. **Pads**: Density, Bright, Tension. **Space &
    weather**: Space, Wetness, Width. **Texture**: Grain, Organic. Each 0 to 10, 0
    leaving it at the base sound; layers join as the dials call for them (a sub, more
    pads, a wall of harmonics, airy shimmer, bowed strings, organ and choir, tape hiss,
    crackle, a quiet drizzle).
  - **Evolution**: 1 to 8 sections, the contrast between them, and an arc (slow bloom,
    steady tide, descent, dawn lift, breathing). No dial moves more than two levels
    between neighbouring sections, the key holds, and every change glides.
  - Turning a dial writes the piece again on letting go, keeping its key, chords and the
    tracks' own dials, so the usual tools build on top. `--controls` sets them from the
    command line.
- The synthesiser takes pan (MIDI CC 10).
- **Ambience apart from the tracks**: with beds of ambience, the roll gives each its own
  volume row under the notes (which move up to make room). Drag to set a bed's volume
  bar by bar through the piece; click its name, there or in the Ambience list, to pick
  it.
- **Signal flow** in the Sound tab: a live drawing of the synth's wiring, each layer's
  oscillators, drive, filters and amp into the mix, and the LFO, envelopes, velocity,
  touch and key tracking with a line to whatever each is turned up on. Blocks light when
  in use and share their colour with their group of dials; hover one for its dials.
- **An export timer**: the time so far and about how long is left while an export runs,
  and how long it took when it's done.
- **Warmth**, a new effect over the whole piece (Effects tab, by Tape): analogue warmth,
  a valve stage's soft even-harmonic saturation, a low-mid lift and a softened top, at
  about the same loudness. Off unless you switch it on.
- **Only the `.kibble` is saved automatically.** Video and editor exports no longer
  leave a MIDI file and cue list beside them; the `.kibble` holds everything. Save a
  MIDI file or the new **Cue list (CSV)** from the Export menu when you want one.
- A `.kibble` keeps every setting of a synth patch (checked by a new test).

## 0.16.3 — 2026-12-18

- **Reorder images** has two rows: the timeline above and the photos left out below. Drag
  photos between them to take them out of the gallery or put them back.
  - Each picture in the timeline shows roughly when it appears and for how long, and
    those past what the score holds are marked Not shown.
  - **Look in the folder again** adds photos copied into the folder since.
  - Drag the pane's edges or corner to make it and the pictures bigger; a bar between
    the rows shares their height.
  - Both exports, the video and the CLI leave out what you left out.

## 0.16.2 — 2026-12-18

- **Copying a section no longer leaves half of it empty**, and **New notes for a
  section no longer empties it**. Slow styles such as Mistlight and Haar hold their
  chords across sections. Only notes that started inside the section were being taken,
  so the held ones were lost. A note held into a section now plays from its start, in a
  copy and in new notes.
- **Variety for drones and held pads**: a note or chord held two bars or more is cut
  into spans of two or four bars, the first left as written, with something blending
  in over the others for a while.
  - Over a drone: a soft layer (its fifth, an octave, the ninth). Further up, the drone
    moves for a span to a root a fourth or a third below and back.
  - In a held chord: a voice rising a step for a span, a layer above it, or another
    voicing. Held pads are no longer broken into quaver figures.
- New notes and Remix now turn the drones' variety too (only that: they stay the
  ground), so a drone changes its shape slowly through the piece.

## 0.16.1 — 2026-12-18

- **Variety**, a third dial on every track beside density and complexity (**Vary**).
  The other two play more or fewer of the notes written; variety changes the notes
  themselves, so a style is a place to start from rather than a finished piece.
  - All the way left, the notes play as written.
  - Turned up, notes move to their neighbours or a third away, and gain grace notes,
    turns and anticipations. Bars of a melody go up the octave, upside down or
    backwards; chords are re-voiced, rolled and suspended, or broken into figures.
  - Drums get fills at the ends of phrases, into a crash.
  - Everything stays in the key. The roll shows what changed, and New notes turns it
    with the other dials.
- **Remix**: a new pane in the Score tab, under Style, where mashups are made. Its slider
  runs from **slight** to **radical**; press **🔀 Remix** for another remix each time.
  - A little nudges the dials and varies a few notes.
  - Further up, other styles lead a mashup's sections, and breakdowns drop tracks out
    of sections.
  - From 60%, some tracks get new notes.
  - It works on single styles too. `--remix 0-100` on the command line.
- **Undo now brings the Score tab back too**: undoing a mashup left the Mashup switch on
  with its styles still picked, so the Style pane looked as if nothing had changed. The
  switch and picks now follow the piece brought back.

## 0.16.0 — 2026-12-17

- **A new logo**: the app's icon is now **KIBBLE 481** in neon, set in the app's own
  wordmark face over a rainy night sky, in place of the old "DD". On macOS and Windows.
- **`.kibble` files have their own icon**, a dark page with its corner folded and the
  logo on it, in the Finder and in Explorer. **Double-clicking one opens it** in
  Kibble-481 (on Windows, the app registers the file type for you the first time it
  runs, for your account only).
- **Haar**, a new style in the Drone group and Mistlight's variation: the cold sea fog
  that rolls in off the coast at dawn. Beatless and calm like Mistlight, in E♭ Lydian
  at 44 bpm, seven minutes and a quarter, loop-friendly. A deep drone with a choir on
  its fifth, a grey pad, a breath of voices, violas bowing low, a French horn far off
  across the water, faint dark glass, a sea breeze and the hiss of old tape.
  `--style haar` on the command line.
- **Export for Final Cut Pro as well as DaVinci Resolve**: the gallery's export is now
  **Export**, with a **Final Cut Pro…** and a **DaVinci Resolve…** button (and both in
  the Export menu). Final Cut's timeline carries a marker at each image change and uses
  its own cross dissolve (File › Import › XML). Resolve's keeps its EDL of markers.
  `kibble-481-cli finalcut` beside `resolve`.
- **Timelines Final Cut Pro accepts**: each photo and the soundtrack are now named the
  way FCPXML 1.9 requires. Final Cut checks this and would have refused the old files.
  Both editors' timelines now validate against Apple's DTD.
- **A .kibble saved with every export**: exporting a video (any size) or the gallery
  for an editor saves the piece beside it, so you can always open exactly what made it.
- **File › New from Rain on Neon is gone**: it was the first, hand-written score from
  before the composer. **New, Empty** stays.
- Beds of ambience fade out with the music (from 0.15.9).

## 0.15.9 — 2026-12-16

- **Beds of ambience fade out with the music**: rain, hiss, crickets and the rest sink
  away over the last two bars (6 to 15 seconds) and their reverb rings out with the
  instruments', instead of holding full level to the last beat and stopping.

## 0.15.8 — 2026-12-16

- **Mistlight**, a new style in the Drone group: calm and comforting, like standing in
  mist at dawn, for still black-and-white photographs of fog. 48 bpm with no rhythm, no
  percussion and no melody, F major, 6 minutes 40: a warm drone and its fifth, a warm
  pad holding soft chords for 40 seconds each, a breathy haze, soft bowed strings and a
  low cello, faint distant shimmer, long reverb tails and a haze of old tape, changing
  over many seconds through filter swells and layers fading in and out. Loop-friendly:
  it starts and ends alike, whatever the sections. `--style mistlight` on the command
  line.
- **Move tracks from anywhere**: drag a strip by its name in the mixer (left or right),
  or a track's name in the overview above the roll (up or down), as well as by the grip
  in the track list. All three always show the same order, so tracks that belong
  together can sit side by side. Move up / Move down skip over beds of ambience.
- **The selected track in more detail in the overview**: its row is three times as tall,
  each note at its pitch, brighter the harder it's played, with a faint line at each C.

## 0.15.7 — 2026-12-09

- **A compressor on every track**: press **C** at the foot of a mixer strip. It starts
  from settings for the track's part (lead 3:1, bass 4:1, drums 4:1 with a slow attack so
  hits keep their front, everything else a gentle 2:1), with dials for threshold, ratio,
  attack and release, make-up gain, and a bar showing how much it's taking off. It never
  takes off more than 6 dB. It comes after the low and high cuts and before the fader and
  sends, and is saved with the piece. Off unless turned on, so existing mixes sound as
  they did.

## 0.15.6 — 2026-12-07

- **The tick has its tock again**: two clocks in the ambience **+ Add** menu, **Tick tock**
  (a tick, then a lower tock, as before 0.15.5) and **Tick tick** (the same tick every
  beat), both on every beat at the piece's tempo. Derelict and older files get their tock
  back. The tock plays on the Ticking key when it's played softly (velocity below 64), so
  MIDI files keep the same keys.

## 0.15.5 — 2026-12-06

- **A `.kibble` is now a zip archive** holding everything to open the piece as it was:
  `project.json` (tracks, notes, instruments, every volume and the mix, sections, style),
  `gallery.json` (photo folder, order, timing), `soundfonts.json` (where each SoundFont
  was), `score.mid` and `kibble.json`. Opening loads custom SoundFonts again, from where
  they were or beside the `.kibble`, and finds a photo folder that moved with it. If a
  SoundFont can't be found, a message says so (**OK**) and its tracks play the style's
  sound for their part, at the same volume. Works the same on macOS and Windows. Older
  files and `.ddream` files still open.
- **Every bed of ambience runs the whole piece**, from the first beat to the last bar,
  however the piece grows or shrinks; its level is yours to set. Thunder still claps
  before the sections.
- **Ticking keeps the tempo**: a tick on every beat of the piece, the next a little
  softer, instead of a loop at a fixed speed.
- **Shorter endings**: a soundtrack, its stems and a video end two seconds after the last
  audible reverb (below -50 dBFS), faded smoothly, instead of up to half a minute of
  near-silence (a ten-minute Deep Field: 22 s shorter).

## 0.15.4 — 2026-12-06

- **Export video** (Gallery tab, foot of Plan and export): the three sizes together as
  tiles badged **SD** (quick preview), **1080** (full HD) and **4K** (ultra HD), each with
  what it is for and its pixels, apart from **Export for DaVinci Resolve**.
- **Help in the Guide, not the panels**: the paragraphs explaining how a composed or edited
  piece follows changes, importing into Resolve, the tracks list, the drum kit, reordering
  photos and Sleep priority have moved to the Guide (⇧⌘?). The panels keep short labels
  (**Composed**, **Edited by hand**) and their hover help.

## 0.15.3 — 2026-12-04

- **Quick preview video**: see what the video will look like in a fraction of the time.
  **Export quick preview video…** (Gallery tab, Plan and export) or **Gallery as a Quick
  Preview Video (480p)…** (Export menu) renders the slideshow at 854×480, encoded fast, at
  the gallery's frame rate, so every change and fade lands where it will in HD. The
  soundtrack is the same full-quality mix. The pictures take about a third of the time HD's
  do; the gallery keeps HD or 4K as its choice for the real render. From the command line:
  `video … --preview`.

## 0.15.2 — 2026-12-04

- **Taking out a section keeps the rest of the score**: a note struck in a section and
  held on past it, such as Deep Field's drones from the intro, used to vanish from every
  other section when that section was deleted, trimmed or written again. Now it runs on
  as before, in every style, so an intro can be cut to two bars or taken out.
- **⎋ Leave mashup** (Score tab, under the Mashup switch): one click out of a mashup,
  back to Nocturne.
- **Pastoral is now Landscape** in the style groups (Canopy, Tarn).
- **Pachinko is one module**: units A and B and their Routing grid sit in one box.
- **Gallery fades in half seconds**: Fade in, First image fade in and Fade out move in
  half seconds and stay shorter than the time aimed for.
- **Plan and export says each thing once**: the calculator has the photos, each image's
  time and what the score holds and needs (and how many photos would go unused); the
  plan just shows where the images fall.

## 0.15.1 — 2026-12-03

- **Sunreel**, a new style: bright, golden and uplifting, a late-summer morning drive.
  86 bpm, E♭ major (the composer's first major key), lush sevenths and ninths a chord a
  bar; a warm tine electric piano leading over a glassier FM piano, a sparkling electric
  harp now and then, a string pad with faint air, a round bass, and a soft, dusty, swung
  half-time brush beat; everything warbling a little like worn tape. In the Electronic
  group.
- **🎲 Random mashup** (Score tab, with Mashup on): picks two or three different styles
  at random (two more often), shows them as the numbered picks and writes the mashup with
  new notes. Press it again for another; save the ones you like.
- **A new sound**, Sun Harp: a bright electric harp with a soft pluck and a long decay.
- **The command line, explained**: the README's Command line section is now worked
  examples (composing with every option, mashups, rendering a mix or one track, MIDI out
  and in, the Resolve package and video with the gallery options, a batch of ten seeds
  in the shell and in PowerShell, and where to find the tool), and the Guide has it too.
- **The Guide shows code**: command examples appear in boxes you can select and copy (it
  used to leave them out). It also gains the settings drawer's page.

## 0.15.0 — 2026-12-03

- **Mashups**: switch on **Mashup** in the Score tab's Style pane, pick two or three
  styles in order (the first leads) and **Make mashup**. They're written as one piece
  over the lead's sections, tempo and key, each in the key nearest the lead's that shares
  its notes; the sections take turns, each led by one style with the others under it,
  crossfading over two bars (the tracks' bar levels, so you can change them).
  New piece and New notes keep the mashup. **Save this mashup** keeps it in the new
  **Mashups** pane below the styles; click one to make it again, × to take it out.
  Save as many as you like: each save adds one (a second of the same name is
  numbered), and saving one that's already there says so instead of adding it again.
- The command line: `compose … --style <lead> --with <style>[,<style>]`.
- **The settings are a drawer**: the right-hand panel slides away and back out with the
  handle on its edge (› to put it away, ‹ to bring it out), giving the piano roll the
  whole width. Dragging it narrower than it goes also puts it away. Remembered between
  runs.

## 0.14.6 — 2026-12-03

- **Deep Field**, a space drone score: floating in the dark between stars, quiet and
  soothing, with no pulse (40 bpm) and change over minutes, for sleep, focus or the
  background. Choosing it sets ten minutes (100 bars). A sub drone with its fifth
  fading in and out, a breathy hum, a dark glassy pad on suspended chords, faint
  starlight, far-off signals with long gaps, cosmic dust in a slowly shimmering reverb,
  and a far transmission every few minutes. In D minor, mostly on the root and fifth.
- **Four new sounds** for it: Void Drone, Deep Hum, Dark Glass Pad and Far Signal.
- **A style can set the length**: Deep Field's ten minutes, as a style sets its tempo.
- **Two new styles, soft piano over a drone**, beatless, with no percussion and no field
  sounds:
  - **Glassmere** (58 bpm, F Lydian): calm and spacious, still water at first light. A
    pure low drone breathing slowly, one warm string pad as a haze, a close felt piano's
    slow two- and three-note lines with long silences in a big airy hall, and bowed glass
    far off once or twice.
  - **Quiet Hours** (52 bpm, D minor): intimate and wistful, a lamp-lit room late at
    night. A deep drifting drone, a dark breathy tape-flute pad, a very close felt piano
    on worn tape, simple intervals and a lone line trailing off, a few notes late, and a
    low cello swell once or twice.
- **The Score tab's styles in groups**: City noir, Orchestral, Electronic, Drone,
  Pastoral and Piano & drone (hover a group's name for what its styles share), laid out
  in columns across the whole panel (two, or up to four as it widens), with Key below.
- **Two new sounds**: Still Drone (a pure sine and triangle) and Tape Flute Pad (breathy
  tape flutes held as a pad).
- **Fixed: scrolling over a window scrolled the piano roll too.** Scrolling About (or
  any window or menu over the roll) moved the roll underneath; the roll now scrolls only
  when it is what's under the pointer.
- **The Guide** (Help › Kibble-481 Guide, ⇧⌘?; elsewhere in the File menu): how to use
  Kibble-481, in the app. The README's sections on composing, the instrument, playing,
  editing, mixing, exporting, the menus, Preferences and About, with a contents list.
- **A File menu in the Mac's menu bar**: new pieces, Open… (⌘O), Open Recent, adding
  tracks from a MIDI file, choosing the gallery's photos, Save (⌘S), Save As… (⇧⌘S) and
  Export (MIDI, WAV, stems, the Resolve package, HD and 4K video). The window's own File
  and Export menus stay for now.

## 0.14.5 — 2026-11-29

- **Fixed: Kibble-481 no longer keeps the Mac awake.** Its sound output ran all the time,
  even stopped and silent, and macOS won't idle-sleep while any audio runs. The output
  now pauses after 10 seconds of silence with the transport stopped (once any reverb
  tail has died away), and starts again the moment anything plays: the transport, a
  key, an audition.
- **Preferences** (Kibble-481 › Preferences…, ⌘,; macOS shows it as Settings…): the
  first is **Sleep priority**, on by default: the pause above, so the computer can sleep,
  at the cost of a moment's delay on the first note after one. Off, the output runs all
  the time and every note is instant.
- **About moves to the Kibble-481 menu** (About Kibble-481), from the ⓘ button in the
  top bar. On Windows both are in the File menu.

## 0.14.4 — 2026-11-28

- **Fixed: the first image fade in is honoured when the fades are longer than the
  images.** With fades longer than an image (say 4 s in and 4 s out on 7.3 s images) every
  fade was shortened alike, the first image's own fade in too, so a 4 s first fade came
  out at 3.6 s and fell away at once. The first image now rises over its full fade in
  (keeping at least a quarter of it to fade out), fading out in what's left; and the
  Timing panel says when the fades don't fit and what they become.

## 0.14.3 — 2026-11-28

- **4K video.** The gallery exports as a 3840×2160 (4K UHD) video as well as HD: *Gallery
  as 4K video…* in the Export menu, *Export 4K video…* in Plan and export, or `--4k` on
  the command line. Same frames, fades and timings; photos are scaled from their full
  size, so use ones at least 3840 pixels wide for a sharp picture.
- **First image fade in for Fade in and out.** As with Fade out, the first photo can have
  its own fade up from black, longer (a title's slow rise) or shorter than the others' (0
  keeps it as theirs).
- **The video saves its MIDI and cue list.** Beside the video go the score as a MIDI
  file and the image changes as a cue list (`<name>.mid`, `<name>-cues.csv`), to import
  again later.
- **The outro can be 0 bars**, the last photo running to the end of the music (the
  reverb tail after it in black, or under a stretched final fade).

## 0.14.2 — 2026-11-27

- **Fixed: a new tempo no longer pulls the parts apart.** Setting the tempo (the
  gallery's "Set the tempo", or the tempo field) on an unedited piece wrote it again with
  some parts timed in seconds, so chords and bells could double their pace while the
  rest slowed. The piece now keeps every note in its place in the bar, and all of it
  slows or quickens together. Playing, the playhead stays on the same beat.

## 0.14.1 — 2026-11-27

- **Images with the chords** (Gallery › Timing, the default for a new gallery): each image
  is a whole phrase of the score (its chord length times 1, 2, 4, 8 or 16, or a half or
  quarter of a long chord), starting on a chord change, the intro rounded up to whole
  chords, so pictures no longer change three bars into a four-bar phrase. The tempo
  offered for the time you aim for keeps the chords and images together. A score that
  changes chord every three bars can be **written in square phrases** (one, two or four
  bars a chord) from there. `--with-chords` in the CLI.
- **Ambience rows, tidied**: M to mute; short names (a long one scrolls slowly when you
  rest the pointer on it; click a rain's name to choose another); the slider and its dB
  readout replaced by a small fader lying down, in the meters' green, amber and red with
  discreet marks at -40, -18, 0 and +6 dB, the level lit along its top, silent at the far
  left.

## 0.14.0 — 2026-11-26

- **Ambience, not tracks**: the field sounds under the music (rain, thunder, hum, neon,
  tape hiss, vinyl crackle, radio static, birdsong, playground, crickets, breeze, a ship's
  engines, life support, ticking) are now beds of ambience, listed under the tracks, each
  with an on/off lamp, a level in dB, a small meter and a × to take it away; **+ Add**
  puts any of them under the music. Each style brings its own; a new piece in the same
  style keeps them as you set them. The track list, roll and mixer show just the music.
  Older pieces open with their City tracks split into beds the same way, sounding as they
  did; risers, booms and metal stay a track, **Effects**.
- **Tape hiss** is now very faint (about 10 dB quieter) in every style that uses it.
- **Density and complexity do much more**, in the piece's key and mode. Complexity right
  colours chords with sevenths and ninths, harmonises a melody a third below and fills its
  leaps with passing notes; left, near the end, bares chords to open fifths. Density right
  breaks more and more chords into arpeggios (up, down, or up and down); left, near the
  end, lets the few notes left ring on into the space.
- **Vary dials** (Score tab, on by default): New notes and New piece turn each track's
  density and complexity somewhere new, so a new seed brings a new texture too (drones and
  ambience left alone). A piece written again in the same style now keeps its dials.
- **Panic** is now a red **!** at the far left of the transport, and stops playback as
  well as silencing every note and the effects' tails.
- **VU-style meters**: green below -18 dBFS (the alignment level, 0 VU), amber up to 0 dB,
  red at 0 dB, drawn as lamps, on the mixer, the track list and the ambience; the faders'
  grooves show the same zones (red above 0 dB).
- Momento and Noir no longer pick the electric pianos added for Canopy and Tarn.
- **Two new pastoral scores**, beatless (the seventeenth and eighteenth styles offered):
  - **Canopy** (60 bpm, D Lydian): serene and hopeful, sunrise in a forest. Birdsong and
    a breeze, a soft drone breathing on the root and fifth, warm string pads swelling in
    over four seconds through the chorus, sparse electric piano and celesta phrases with
    plenty of space, and now and then a glockenspiel wobbling as if from old tape; a
    soft hall and light tape.
  - **Tarn** (54 bpm, A Dorian): warm, nostalgic and wistful, golden hour over a quiet
    lake. Crickets, a breeze, vinyl dust and tape hiss, a deep drone drifting slightly,
    breathy tape-choir and filtered saw pads, a felt piano's simple motif with long
    pauses, and a nylon guitar far off; a wide cloud of reverb and worn tape.
- **Lydian** joins the modes in the Score tab while a style written in it is chosen.
- **Five new synth sounds**: Dawn Strings (a warm string machine, slow to swell), Breath
  Choir (a tape keyboard's breathy voices), Amber Pad (a warm filtered saw pad, slow to
  open, wavering), Meadow Drone (soft sine and rounded tones, breathing) and Loam Drone
  (deep and analogue, its pitch wandering).
- **Seven more pads and keys from the bundled SoundFonts**, now alternatives in the Sound
  tab: Warm Analog Pad, Airy Choir and Glass Pad (from the app's own Ambient Electronic
  font), and from GeneralUser GS's variation banks the Orchestra Pad, Synth Strings 3, a
  chorused tine electric piano (Chorused EP) and a Bell Tine EP.
- **Two new field sounds** in the city kit, looping as long as they're held: Crickets
  and Breeze (wind through the trees, the leaves rustling with each gust).

## 0.13.2 — 2026-11-25

- **Reorder images**: a new step in Plan and export opens a pane of the folder's photos as
  thumbnails; drag them into the order you want (your strongest first, say), or
  right-click one to send it to the front or the end, and **Save and close**. The Resolve
  timeline and the HD video both use that order. **Your order** joins By name and By date
  under Photos; photos added to the folder later go at the end, and choosing another
  folder starts again from its own order.

## 0.13.1 — 2026-11-25

- **Fade out: the first image can fade in.** With the Fade out transition, a **First
  image fade in** slider (shown only then) fades the first photo up from black; the
  others still cut in.
- **Stretch final fade**: the last photo's fade out runs on to the end of the soundtrack,
  so the picture reaches black as the reverb tail dies away (Fade out, and Fade in and
  out). In the video and the Resolve timeline alike. On the command line:
  `--first-fade-in <secs>` and `--stretch-final-fade`.

## 0.13.0 — 2026-11-25

- **Gallery as HD video**: export the photos over the soundtrack as a finished 1920×1080
  H.264 video (`.mp4` or `.mov`) at the gallery's frame rate, from the Export menu or
  Plan and export (and `kibble-481-cli video`). Each change and fade lands on the frame
  the Resolve timeline gives, and the video is exactly as long as the soundtrack. Needs
  ffmpeg installed.
- **Three new transitions**: every photo **fades in** from black, **fades out** to
  black, or **fades in and out**, each fade with its own length. The Resolve timeline
  has them too. On the command line: `--transition`, `--fade-in`, `--fade-out`.

## 0.12.0 — 2026-11-24

- **Pachinko**, a note gate tracks can be routed through (Effects tab), after a eurorack
  random-gate module: each step (1/16 to a bar) a ball falls left or right, **Chance**
  of the time left. A track routed to a unit's left output plays the steps whose ball
  fell left; one on its right output, the rest, so two tracks take turns. **Déjà vu**
  loops the last **Length** balls (1-16), all the way round for ever; **Pattern** drops a
  different set. Two units, A and B. The same settings always play the same notes, live,
  rendered and in the exported MIDI; the roll fades the notes it holds back. The engine
  now routes each track's notes on their own; the reverb and echo sends are unchanged.
- **Density and complexity dials on every track**, beside mute and solo (now stacked):
  density leaves out the weakest notes or fills the gaps; complexity plays fewer notes of
  each chord and arpeggio or adds octaves (ghost notes on drums). The written notes stay
  as they are; the roll shows what's left out and added, and export plays it as heard.
- **Sections on the ruler**: right-click a section for its menu again (dragging it had
  taken over every button); left-drag moves it, a click moves the playhead.
- **A new drone score**, a sixteenth style:
  - **Strata** (50 bpm, Phrygian): vast, slow and heavy, no beat. A drone from far below
    that never stops, a second drone whose overtones wander like a slow whistle, a choir
    of drones, a swelling sub, the earth groaning, distant metal, a bell far off, and one
    great slow climb.
- **Five new synth drones** (Drones, and alternatives for any drone track): Basalt Drone
  (deep, dark and heaving), Overtone Drone (a resonant filter that sings the harmonics as
  brightness sweeps it), Radiant Drone (warm, beating sines), Prism Drone (high, bell-like
  FM tones) and Buzz Drone (a plucked string that keeps buzzing).

## 0.11.0 — 2026-11-24

- **Cinder**, a fourteenth style: dark ambient electronica after the end of the world,
  80 bpm. Tape hiss and a far-off radio, a long drone, distant voices, wide detuned pads,
  a sparse half-time broken beat with a muffled snare over a deep sub, hollow synth
  stabs, and a few long notes of melody with a lot of empty space.
- **Filmstrip**, a fifteenth: nostalgic downtempo electronica through a worn video tape,
  90 bpm in Dorian. Birdsong and a playground, a music box, a lazy swung beat, electric
  piano and tape strings, a wobbling analogue lead, glockenspiel, and children's voices
  singing a chant; the tape winds down at the end.
- **Tape**: a new effect (Effects tab, beside Ensemble) puts the whole mix on worn tape:
  wow and flutter, saturation and a dulled top. Off unless turned up.
- **New sounds**: Ashen Pad, Hollow Stab, Wobble Lead and Tape Strings (synth), Voice
  Oohs (GM), and in the city kit Radio Static, Vinyl Crackle, Birdsong and Playground.
  Tape hiss now restarts when you seek into it.

## 0.10.2 — 2026-11-23

- **Swells glide**: expression (CC11) and brightness (CC74) now glide from one written
  point to the next instead of jumping. The composer writes each swell as a handful of
  points, so on the horns the filter snapped open at the swell's peak (up to 20 dB in an
  instant, heard as a sudden re-emphasis part way through a held chord) and the level rose
  in 3-5 dB steps. Pieces saved before glide too; other controllers still switch at once.

## 0.10.1 — 2026-11-23

- **Section buttons in their own row**: new notes, copy before, copy after and delete now
  sit in an Edit row above the section names, always shown, so dragging a section to move
  it no longer takes their clicks. From the top: playhead, Edit, Sections, Bars.
- **Doubled notes fixed**: Overcity's and Vigil's Night shift wrote some brass and choir
  notes twice at the same moment (an octave above a note the chord already held). The copy
  cut the note off almost at once, and on a SoundFont doubled it. Those notes are now
  written once, and playback treats any key struck twice at once on a track as one note,
  so pieces saved before play correctly too.

## 0.10.0 — 2026-11-23

- **Vigil**, a thirteenth style: Overcity watched over gently. Overcity's theme, chords,
  form and great swell on other instruments: soft sampled French horns for the brass, two
  drones (the second following the chords where the choir or strings were), and a grand
  piano for the rippling glass. `kibble-481-cli compose --style vigil`. Grand Piano is
  also a Pluck sound in the Sound tab.
- **Added tracks always have notes**: a role the style doesn't write, or any role in a
  piece that wasn't composed, gets a part written over the piece's own chords.
- **Gallery: bars per image.** Images can be a set number of bars each (2, 4, 8…). The
  calculator now weighs the tempo as well as the sections: the tempo that gives the time
  on screen you aim for, a table of bar counts, and, in seconds, a tempo at which the
  sections as they are hold every photo. `resolve --bars-per-image <n>` on the command line.
- **Piano roll**: zoom out, zoom in and whole-piece buttons beside the tracks' + Add; the
  playhead's handle in a strip of its own above the sections, to click or drag; **⏮ ⏭** in the transport
  (and **[** **]**) jump between sections; drag a section on the Sections strip to move
  it before or after another, notes and all.

- **Nebula**, a twelfth style: a 1970s analogue electronic ambient score, dreamy and
  cosmic, synthesisers only. Wind, breath and water-drop blips over a drone with a
  sweeping resonant filter; a rolling sequencer and a round pulsing bass; a simple melody
  of long notes that repeats and grows over string-machine chords; whooshes, sparkles and
  echoing blips across the stereo field; building in density and brightness, then
  dissolving back into the wind. 96 bpm, always minor; `kibble-481-cli compose --style
  nebula`. Eight new synth patches, also in the Sound tab: **Solar Wind** (Pad),
  **Bubble Drops** and **Cosmic Sequence** (Pluck), **Round Pulse Bass** (Bass),
  **Starlight Lead** and **Tape Flutes** (Lead), **String Machine** (Strings) and
  **Modular Drone** (Drone). The other styles are unchanged.

## 0.9.1 — 2026-11-19

- **Orbit** keeps the brief's "no sudden changes" in any arrangement: each layer's level
  can no longer move faster than a full fade in about four seconds, so sections in any
  order (🎲 New piece, or your own) flow into each other, and the peak's last tubular
  bell now rings on into the Fade instead of being cut off as it starts.

## 0.9.0 — 2026-11-19

- **Orbit**, an eleventh style: a hypnotic minimalist score in 15/8 (seven and eight
  quavers) in A minor. One seeded two-bar figure on a soft, felted piano loops all the
  way through; a bass guitar, a glockenspiel, a drawbar organ and an acoustic guitar
  join one at a time, each looping its own pattern, while the harmony drifts towards C
  major without resolving. It builds by accumulation to a peak of tubular bells over the
  full ensemble, then the layers leave one by one, back to the piano alone. Choosing it
  sets 92 bpm, A minor and 15/8; 15/8 joins the Metre list, and choosing another style
  afterwards puts the metre back to 4/4. `kibble-481-cli compose --style orbit` (the CLI
  now writes a style in its own metre). New sounds: **Drawbar Organ** (Keys), **Finger
  Bass** (Bass) and **Steel Guitar** (Pluck). The other styles are unchanged.
- With the mixer open and nothing playing, the app no longer redraws 60 times a second
  (its meters ask for frames only while they move): idle CPU falls from about a third of
  a core to about a tenth.
- **Return** plays with more grace: the piano and violas phrase the theme (swelling
  towards its peak, lighter on short notes, easing into the cadences, a breath before
  the climax), the violas swell on long notes with a vibrato that blooms, and the piano
  breaks its chords into gentle pedalled arpeggios instead of repeated block chords.
  Other styles are unchanged.
- **Chamber**, a tenth style: a chamber orchestra with a dark, sci-fi noir twist. A solo
  violin, violas, cellos, double bass, pizzicato, clarinet (or cor anglais), bassoon,
  horn, harp, celesta and piano play over a glass drone and a sub that beats like a
  heart. The harmony is chromatic noir (Neapolitan, chromatic mediants, the flat sixth)
  turning on a dominant seventh, and the piece ends on a minor chord with a major seventh
  and a ninth. One seeded theme passes from the clarinet to the violin to three octaves
  of strings at the climax. 62 bpm; `kibble-481-cli compose --style chamber`. A solo
  **Violin** joins the strings' sounds in the Sound tab. The other styles are unchanged.
- **Return**, a ninth style from the brief "Homeward (Dawn Return)": Homeward's theme
  and story at 66 bpm in E minor, with its instruments chosen: a soft electric piano
  opens, violas carry the theme, a clarinet varies it answered by cellos, full strings
  peak, and the solo piano brings it home to a long-held E minor chord with a ninth. Its
  lift reaches G major (the relative major). Choosing it sets E minor as well as its
  tempo. `kibble-481-cli compose --style return`. Homeward and the other styles are
  unchanged.
- The gallery calculator lists the sections, how long each is now and how long it would
  be to fit the photos: the change shared among them in proportion, in whole 4-bar
  phrases where they're made of them, the bars left over going to the last section. Each
  proposal can be changed by hand (the total shows against what the photos need), or
  left while you drag sections in the piano roll. **Set the sections to these** applies
  them; before, lengthening an edited piece only held its last notes on to the new end.
- Following the music's accents no longer holds fewer photos than the calculator counted:
  with the photos known, the plan places all the score holds and the accents only move
  where each change falls.

## 0.8.0 — 2026-11-17

- **Homeward**, an eighth composer style: a slow, warm, quietly hopeful cinematic score
  built on one singable eight-bar theme in a minor key, written by the seed, that comes
  back in every section: on solo piano, then legato cellos, then reharmonised for a
  flute, clarinet or French horn with a countermelody in the strings, then building
  under layered strings and a warm analogue pad to one peak in full strings, and home on
  the piano to a held tonic chord. No drums or city sounds; 69 bpm;
  `kibble-481-cli compose --style homeward`. The other styles are unchanged.
- Two more CC0 SoundFonts from FreePats, bundled: a sampled **Concert Harp** (Versilian
  VCSL samples) and **Synth Strings**, a warm analogue string pad. New sounds to choose
  from: Concert Harp (Pluck), Synth Strings (Pad), Viola (Strings), Clarinet and French
  Horn (Lead).
- Tracks can be **moved** by dragging their ≡ grip in the track list, and **deleted** with
  the × by their name (⌘Z brings one back). The last track can no longer be deleted.

- **Sections are numbered within their part** (Intro 1, Intro 2, Neon 1…) unless you give
  them a name. Click a section's name in the Score tab (or right-click it on the Sections
  strip above the roll) for its menu: rename it, **change its part** (it is written again
  as the new one), new notes for it, **new notes for one track in it**, duplicate it (a
  copy after it, notes and all), copy before, delete.
- Dragging a section's end, or moving, adding or changing sections, in an edited piece
  now moves the notes with their sections, and writes a section that is new, another part
  or another length again on its own, to its new length. It used to leave a longer
  section's new bars empty and the sections after it out of step with their notes. A
  section given new notes keeps its seed when it is written again.
- The rain, and anything else held right through, keeps going through copied, deleted and
  rewritten sections instead of stopping there.
- **+ Add** is back in the track list: a new track of any role comes with its sound and
  the notes the piece's style writes for it (a second track of a role plays a line of its
  own; a role the style doesn't write comes empty). New pieces write them again.

## 0.7.1 — 2026-11-17

- Fixed a crash on macOS when a folder was dragged onto the Choose photo folder… dialog.
  Every file and folder dialog (open, save, export, photos, patches, SoundFonts) now
  opens without holding up the window: on macOS as a sheet on it.

## 0.7.0 — 2026-11-16

- **Derelict**, a seventh composer style: a ship adrift in deep space, analogue drones and
  failing machinery out of which sparse, dissonant orchestral voices surface. A quiet void
  (drone, throbbing engines, ticking, a groaning hull), creeping tension (a sub pulsing like
  failing life support, a worn pad breathing in and out with long silences between, a lone horn,
  celesta, an oboe or cor anglais fragment), tremolo strings entering one note at a time
  over a bowed double bass, a harp glissando into one brief orchestral eruption, and a
  collapse back into the drone with a ghostly muted trumpet or sax. No beat; 48 bpm;
  `kibble-481-cli compose --style derelict`. The other styles are unchanged.
- The city kit has a derelict ship's sounds: **Hull Groan** and **Pipe Clang** (tuned, an
  octave of keys each), **Steam Hiss**, **Metal Scrape**, and **Engine Throb**, **Life
  Support** (a pump), **Ticking** and **Tape Hiss** that loop while held.
- New sounds to choose from, all from the bundled GeneralUser GS: Tremolo Strings
  (Strings), Cor Anglais, Solo Oboe and Bassoon (Lead), Muted Trumpet and Baritone Sax
  (Answer), Contrabass (Bass), Trombone (Brass), Soundtrack, Metal Pad and Space Voice
  (Pad), Pizzicato Strings (Pluck), Goblin (Drone).
- Each seed draws Derelict's harp (or pizzicato) glissandi its own way: the notes they
  run through (the scale, thirds, five notes of it, or the chord), where they lie and how
  far they go, their shape and pace, and whether they double an octave down.
- Derelict's swells breathe from a steady level instead of climbing out of silence on
  every chord, and its brightness moves smoothly with them, so nothing stabs; the
  brass, pad and master go without the ensemble chorus, and the brass without echo.
- Choosing another style always brings that style's own sounds, even with Keep sounds
  lit (which still keeps them through new seeds in the same style).

## 0.6.0 — 2026-11-16

- Gallery: **exact seconds**, every image on screen for exactly the time asked (no
  variation), as well as the nearest whole bars; a choice of **crossfade**, **fade to
  black** or **cut** between images on the exported timeline; and a **calculator** in Plan
  and export: how many images the score holds and the time over, the bars your photos need
  with the intro and outro, how far to trim or lengthen, and a button to set the score's
  length. The plan now always follows the score as it stands, with no more images than
  photos, rather than a track length the score may not have.

## 0.5.0 — 2026-11-13

- **Overcity**, a sixth composer style: a vast, rain-soaked city seen from above at night.
  Horns rising on open fifths out of near-silence, a sparse glassy theme that leaps and
  falls with long silences between, a heartbeat on the sub, rippling glass, one great
  swell with deep booms, and a fade to the drone and a last distant bell. Each seed
  shapes the rippling glass its own way in each section (up, down, up and down, down
  and up, closing in, opening out or scattered, in quavers, dotted quavers or
  triplets). 60 bpm;
  `kibble-481-cli compose --style overcity`. The other styles are unchanged.
- The Score tab is in strips like the mixer's: the style as neon lamps; a Key strip with
  the scale (two across) and the mode as lamps side by side, the density dial and the seed
  (fixed width) under them; New piece, New notes and Write again as
  push buttons whose neon flares when pressed; Keep sounds a lamp that switches on and
  off; tempo and length as dials and the metre as lamps. The playing and recording guide
  is now in About (ⓘ).
- The Score tab's sections are a swim lane: the sections stacked on the left (grip, name,
  bars, ×; right-click to change the part) and the parts on the right to drag into it.

## 0.4.0 — 2026-11-13

- Each section on the Sections strip above the roll has its own buttons on hover (and a
  right-click menu): new notes for just that section in the piece's style and key, copy
  it with its notes before or after itself, and delete it with its notes. The rest of
  the piece stays as it is.
- The mixer's reverb, echo, low cut and high cut are now small dials, two by two at the
  foot of each strip, each pointing straight up at its neutral setting.
- A neon lamp on every mixer strip and track row, lit while the track is heard.
- The Effects tab is three small strips like the mixer's: Reverb, Echo and Ensemble.
  Each choice (reverb space, echo time, shimmer interval, tuning, Freeze, Ping-pong) is a
  neon lamp with its name, lit when chosen, and the settings are small dials two to a
  row as on the mixer, each straight up at its usual setting; the shimmer's own grey out
  in the other spaces.
- The synth editor is in strips like the mixer's too: Layer I and Layer II side by side
  (a lamp by each name switches it on), then Glide, LFO and Touch, every setting a small
  dial and every choice a neon lamp. The Effects strips no longer sit in a section that
  folds away.
- Tidier mixer strips (fader group centred, even spacing, a rule above the dials) and
  Composer section (a full-width style selector, aligned Key and Seed rows, equal buttons).

## 0.3.0 — 2026-11-12

- **Noir**, a fifth composer style: the melancholy of walking alone at night in music
  alone (no rain, city sounds or other effects). Minor ninths and major sevenths, an
  electric piano, a slow walking upright bass, brushes, a flickering arpeggio and a lead
  that leaves room for a voice; mixed quieter, to sit under voice-over. 64 bpm;
  `kibble-481-cli compose --style noir`.
- **Intro**, a new kind of section for every style: the drone, a thin pad and the
  theme's first notes heard alone. Noir opens with one, and 🎲 New piece now and then
  starts with one in the other styles. Pieces without one are written exactly as before.
- **Low cut** and **high cut** on every track's mixer strip (12 dB an octave), on the
  track's output so they work on SoundFont tracks too.
- A fuller **About** window, laid out like Ambient MIDI Generator's: version and build
  commit, what the app does, where its settings and SoundFonts are, every bundled licence
  with its full text, and the 494 third-party crates with theirs. **Check for Updates…**
  (and at startup, which can be turned off) asks GitHub for a newer release.
- The GM Brush Kit is one of the drum kits to choose from.

## 0.2.0 — 2026-11-12

- Composer styles: **Nocturne** (the piece as before), **Pursuit** (driven: a sequenced
  bass, an arpeggio, stabbing brass, a backbeat with taiko fills), **Blackout** (dark:
  kit drones, sub booms, distant metal, low brass and a far-off horn) and **Momento**
  (romantic: an electric piano, a swung groove and a sliding, leaping sax-like theme). They use only the
  sounds already bundled. Choosing one sets its tempo; `kibble-481-cli compose --style`.
- **Volume** bar by bar: a new lane draws each track's volume per bar, ramping between the
  bars set and holding after the last; the levels move with their sections, survive new
  seeds and styles, and are written to the MIDI file as CC7. While it plays, the mixer's
  fader shows where the volume has the track (an orange marker and a ▸ readout).
- Sections are dragged into order by their ≡ grip, and new ones dragged into place from
  the **+** buttons; the ▲ ▼ buttons are gone.
- **🎲 New piece** now writes a new arrangement of sections as well as new notes; **New
  notes** (beside it, in the Composer and in File) keeps the sections.
- Saves and exports are named with the title, the seed and a UTC time stamp.
- Clicking anywhere on a track selects it; its name is renamed by double-clicking it (or
  Rename in its menu).
- The track list no longer offers **+ Add**: pieces come with their tracks (for now).

## 0.1.1 — 2026-11-10

- The old name, DDream, is gone: the binaries are `kibble-481` and `kibble-481-cli`,
  projects save as `.kibble`, and the environment variables are `KIBBLE_SOUNDFONTS`,
  `KIBBLE_PALETTE` and `KIBBLE_SCREENSHOT*`. `.ddream` projects and MIDI files saved
  before still open exactly, `DDREAM_SOUNDFONTS` still works, and settings carry over.
- A Windows build (64-bit): `tools/bundle_windows.sh` cross-compiles it from macOS and
  zips both programs with the SoundFonts.

## 0.1.0 — 2026-11-10

First release.

### The composer

- 🎲 New piece writes a seeded neon-noir cue (key, mode, seed, density in the Score tab);
  the app opens on a new one each time. `ddream-cli compose`.
- Sections are an arrangement: Neon, Swell, Night shift and Fade, added in any order and
  as often as you like, reordered and removed in the Score tab. Drag a section's end on
  the strip above the roll to lengthen or shorten it a bar at a time; later sections move
  with it. The composer writes each kind of section its own way wherever it falls.
- A composed piece is written again to fit when the tempo, metre, length or arrangement
  change; a change of length is shared among the sections. Edited pieces keep their
  notes, and a new length holds the notes that ran to the end to the new end.
- A drone in every composed piece.

### Sound

- Two-layer, CS-80-shaped polysynth with glide, sag, ribbon, drift and touch; patches save
  as `.ddpatch`. Original factory patches across brass, pads, leads, keys, bells, plucks,
  basses and drones (among them Chrome Fanfare, Velvet Horns, Silk Strings, Night Choir,
  Lonely Horn, Ring Bells, Rain Harp, Abyss and Sodium Drone), all level-matched.
- Bells in tune: whole-number FM ratios, no detune, drift or vibrato; a test measures it.
- Tracks played by the synth, any SoundFont preset, the city kit or the drum kit. Every
  track has a role, and its sound is a dropdown under it in the track list offering the
  role's alternatives. Swapping a sound while the music plays is heard at once; stopped,
  choosing one plays a short preview in the track's register and the piece's key.
- The City track's dropdown chooses the rain (or none) and turns thunder, the machinery
  hum and the neon buzz on or off. The City and drum tracks keep their kits.
- Rain from real CC0 recordings (Freesound and Wikimedia Commons), played as recorded and
  kept going with crossfades between random stretches: quiet pitter-patter beds (a
  window-sill, drips, an umbrella, a roof, a back street) at -26 LUFS, and a few denser
  ones.
- Seven bundled SoundFonts (GeneralUser GS, Ambient Electronic, five CC0 FreePats banks);
  `tools/fetch_soundfonts.sh` for five more and MuseScore_General.

### Playing, editing and mixing

- Recording from MIDI keyboards, the computer keyboard and on-screen keys, ribbon, mod
  wheel, touch and sustain; count-in, click, loop, quantise, replace.
- Piano roll, track overview, velocity and controller lane, sections strip, undo.
- Mixer with sends to the Noir reverb, tape echo and ensemble; mute, solo, faders and
  knobs on the mixer and the track list, with the same smoothed level meters in both.

### Getting it out

- MIDI export and import, WAV and stems at 48 kHz/24-bit, and a gallery package for DaVinci
  Resolve (FCPXML timeline, EDL markers, cue list).
- Exported WAVs ring on after the music until the reverb, echo and releases have died
  away (to -84 dBFS, at most a minute); the Resolve timeline's audio clip is as long as
  the file.
- `ddream-cli` for headless rendering and export.

### Look

- Five palettes from the mood board (Sodium Amber, the default, Rain on Neon, Rust and
  Verdigris, Paperback, a light one, and Phosphor), chosen from the swatch button in the
  top bar; tracks take their colours from the palette.
- Typefaces, all SIL OFL: Michroma for the wordmark and panel headings, Share Tech Mono
  for readouts and values, VT323 for the synth's patch display, Jost for the interface,
  Sorts Mill Goudy and Cutive Mono in About.
