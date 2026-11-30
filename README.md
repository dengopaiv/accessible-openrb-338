<p align="center">
  <img src="assets/readme/logo.webp" alt="OpenRB-338" width="378">
</p>

<div align="center">

# OpenRB-338

</div>

<p align="center">
  <a href="https://github.com/dengopaiv/accessible-openrb-338/releases"><b>Download</b></a> ·
  <a href="assets/readme/screenshot.png"><b>Screenshot</b></a> ·
  <a href="https://github.com/pingw33n/rb-songs"><b>Song collection</b></a> ·
  <a href="https://github.com/pingw33n/rb-mods"><b>Mod collection</b></a>
</p>

OpenRB-338 is a reimplementation of [ReBirth RB-338](https://en.wikipedia.org/wiki/ReBirth_RB-338),
the 1997 software synth of two 303 bass lines, an 808 and a 909, for today's macOS, Linux
and Windows.

## Features

- **Sounds exactly like the original.** The audio engine was rebuilt from ReBirth 2.01 to the
  bit. A song's exported loop equals the original's "Export Loop as Audio File" byte for byte. This
  is tested on over 5,000 songs, 3,054 of them on 135 third-party mods.
- **The whole machine on screen:** the two 303s, the 808 and the 909, the mixer, the delay,
  distortion, PCF and compressor, with pattern and song mode, the loop, shuffle and recording.
- **A scalable vector-graphics panel** in the original's layout and look, drawn from scratch,
  that stays sharp at any window size and pixel density.
- **A classic theme:** View > Classic / Modern switches the standalone's panel to the loaded
  mod's original panel art, fully playable, with a short crossfade between the two.
- **Songs:** opens ReBirth 2.x songs (`.rbs`, RBS 4.0 to 4.2) and ReBirth 1.x songs, and saves
  RBS 4.2 files that the original opens. File > Info shows and edits the song's title, text, web
  page and copyright.
- **Mods:** plays the drum samples of ReBirth mods (`.rbm`), chosen per song, with the mod's
  startup sound. The standard kit is built in, so no file of the original is needed.
- **Audio export** of the loop to WAV, FLAC or Ogg Vorbis.
- **Plays from the computer keyboard:** program the synths and select patterns without a mouse
  (Help > Keyboard Shortcuts).
- **A MIDI input** (Windows, MIDI 1.0), as the original's: Options > MIDI chooses the port and
  the channel; Remote MIDI Control moves the panel's knobs, switches and patterns from a
  controller with the original's Standard Mapping, records the moves in song mode, and in
  Program Synth mode programs the focused section's steps from a keyboard.
- **Pattern commands:** cut, copy, paste and duplicate a pattern, with one level of undo (the
  Edit menu).
- **`orb`, a command-line tool,** to work with songs and mods from the terminal:
  - `orb render`: render a song's loop to WAV, FLAC or Ogg, far faster than real time (a
    five-minute song takes about a second and a half);
  - `orb play`: play a song without the UI;
  - `orb info`: print a song's facts (format, title, mod, tempo, loop), also as JSON;
  - `orb mod`: recrypt mods, and unpack a mod to a folder or pack one from it.
- **Packages** for macOS (Apple silicon and Intel), Windows (x64 and ARM64) and Linux (x86_64 and
  ARM64).

## Not implemented

- ReWire; the original's Quick Mapping and Sync to MIDI Clock of the MIDI input, and its MIDI
  and Sync lights (drawn dark): TASK-263, which waits until the original's code can be read for
  them.
- Mod themes other than the classic panel: a mod's panel art is drawn as it is, with no
  higher-resolution sets.
- The original's other Edit menu functions on patterns (clear, shift, randomize and the like).
- The original's preferences and its Windows menu.
- Export to AIFF (use WAV, FLAC or Ogg).

## Accessibility (this fork)

This repository, accessible-openrb-338, is a fork of
[OpenRB-338](https://github.com/pingw33n/openrb-338) whose aim is to make OpenRB-338 usable
with a screen reader, NVDA on Windows first.

**Where it stands (2026-11-30): built, and heard with NVDA.** Screen reader mode is
implemented and tested through the accessibility tree (every control has a name, a role and a
value; every Tab stop is named, also in the real window, measured again on 2026-11-29). A blind
user went through the checklist with NVDA on Windows on 2026-11-07 and found it working. A
second pass on 2026-11-28 heard the pattern editor windows, the classic look and most of the
follow-ups working. The faults it found are fixed and were heard working on 2026-11-29 and
2026-11-30, with Options > Audio Output, the Initialize Song question, the Export format kept,
ASIO's System default, and the row focus now spoken. One thing is left: plugging a lost audio
device back in announced a loss again; the fix is built and waits to be heard (the list is
[docs/accessibility_todo.md](docs/accessibility_todo.md)). The fork is built and tested for
NVDA on Windows only. With the mode off, OpenRB-338 behaves as upstream, with these
exceptions in both modes: the panel's keys wait while a menu is in use, the numpad keeps the
original's keys, on Windows the program prefers DirectX 12 for its graphics and writes a run
log of each start (both so it starts on more PCs; a start that fails is described in
[docs/building.md](docs/building.md)), and two bug fixes hold in both modes: a question opened
from the menu waits for a new key, and ASIO's System default tries the drivers in turn and
names the one that did not open. The keyboard mode starts in Select Patterns, the original's
default (it was Program Synth), and is remembered between starts (the user's decision of
2026-11-30). The sound engine is not touched, so the output stays
identical to the original's. The `orb` command line tool (render, play, info, mods) needs no
mode. What changed in each release of the fork is in [CHANGELOG.md](CHANGELOG.md).

### Using OpenRB-338 with a screen reader

**Turning the mode on.** Options > Screen Reader Mode has three choices: Automatic (the
default: on while Windows reports a running screen reader, such as NVDA), On and Off. On
other systems Automatic stays off; choose On. Options > Speak Raw Values adds the 0 to 127
number after a knob's physical value ("1.24 kilohertz, 64"). Options > Step Editor Follows
Playback and Options > Pitch Keys Make Notes are explained under programming a pattern. F1 opens Help > Keyboard Shortcuts, which
lists the keys of the mode that are in force and reads line by line (Tab walks the lines).

**The sections.** The panel is nine sections: Transport, 303-1, 303-2, 808,
909 (each machine with its pattern selector and its mixer channel), Master and
compressor, PCF, Delay and Distortion. F6 and Shift+F6 go to the first control of the next
and the previous section; Tab and Shift+Tab move control by control and wrap around. The menu
bar is reached with F10 (or Alt alone). Entering a machine's section gives that machine the
"row focus", which is where the pitch and drum keys of ReBirth go.

**The keys.** Everything else keeps its ReBirth meaning, so the panel's keyboard still plays
and programs the synths (Ctrl+F) or selects patterns (Ctrl+G).

| Key | What it does |
|---|---|
| F1 | Help > Keyboard Shortcuts |
| F2 | Reads the pattern of the section you are in (the 303's steps, or the drum machine's steps per instrument) |
| F3 | Reads the transport: in song mode playing or stopped, bar, tempo, mode, loop and recording; in pattern mode, where bar, loop and Record do nothing, only playing or stopped, tempo and "pattern mode" |
| F4 | Reads the master levels and the compressor's gain reduction |
| F5 | Play, or Stop if playing |
| F6 / Shift+F6 | Next / previous section |
| F9 (Insert too) | Record |
| F10, or Alt alone | The menu bar |
| F11 | Loop on / off |
| F12 | Song / pattern mode |
| Tab / Shift+Tab | Next / previous control |
| Space | Presses the focused button, toggle or switch |
| Enter | In a 303's section the 303's Step (Program Synth mode); in any other section Play |
| Up / Down | On a knob or fader: to the next value that is spoken differently (by 1 with Options > Speak Raw Values on); on a spin button (tempo, bar, lengths): one click; on a pattern selector: the next / previous pattern |
| Page Up / Page Down | Knob or fader by 8 or more, to a value spoken differently, nothing when none lies that way (by 8 with Speak Raw Values on); spin button by 10 clicks; pattern selector by one bank |
| Home / End | Knob or fader to 0 / 127; pattern selector to A1 / D8; on a short spin button (pattern length, delay steps, PCF pattern) its ends; nothing on tempo, bar and loop |
| Left / Right | On a drum grid: the step before / after, within the pattern's length. Nothing elsewhere, and nothing on a 303's step editor (Up / Down move its step) |
| Ctrl+Up / Ctrl+Down | Moves the row focus to the previous / next row without moving where you are, and says the row |
| Ctrl+Tab / Ctrl+Shift+Tab | Program Synth mode, a 303 in focus: the playing step becomes a note / a rest |
| Ctrl+M | Choose Mod (below) |
| Ctrl+E | The pattern editor window of the row you are on (below) |
| Ctrl+I | File > Info; in Choose Mod, Mod Info of the selected mod |
| Escape | Closes a window, a dialog or a menu |

Knobs and faders are spoken in physical units, such as "350 milliseconds" or "minus 6.5
decibels". Messages ("Saved ...", "Exported ...", "Mod ...") are spoken when they happen.
Nothing is spoken by itself while the music plays.

**Programming a 303 pattern.** Press F6 until "303-1" (or 303-2) and choose the pattern
on its first control, the pattern selector (Up and Down). Tab to "Step editor"; it says the
step and what it holds, for example "Step 1 of 16: rest, C". On each step, a pitch key sets
the note (`C` is C, `F` C sharp, `V` D, and so on up to `/` for high C) and leaves a rest a
rest, as the original does, unless Options > Pitch Keys Make Notes is on; `-` or `=` turns the
rest into a note and back, `P` is accent, `[` slide, `'` octave up and `;` octave down. Down
(or Enter, in Program Synth mode) goes to the next step, Up or Backspace to the previous one, Home to step 1 and End
to the last step; Left and Right do nothing. Each key is answered with the step's new state,
and F2 reads the whole pattern back. F5 plays it. The step editor stays on its own pattern
while a song plays and says nothing when the song moves on; Options > Step Editor Follows
Playback makes it go along with the song at your next key instead, still silently.

**Programming a drum pattern.** F6 to "808" or "909" and choose the pattern; Tab to
"Steps". It says the cell under the cursor, "Bass drum, step 1, off". Up and Down choose the
instrument (Accent first), Left and Right the step, Home and End the first and the last step.
Space sets the step. On the 909 it goes round off, note, accent as a mouse click does;
Ctrl+Space sets a plain note, Shift+Space an accent and Ctrl+Alt+Space a flam (Alt+Space is
an accent too, but Windows then also opens the window's system menu: Escape closes it). The
cell says its new state. F2 reads the pattern back, each instrument with its steps.

**Choosing a mod.** Ctrl+M (or Mods > Choose Mod...) opens a dialog with a filter field and
the list of mods. Type to narrow the list by name; Down moves from the filter to the list;
Tab goes between the two. In the list Up, Down, Home, End, Page Up and Page Down move;
Right opens a mod that has variants and Left closes it. Enter chooses the selected mod (for a
mod with variants the preferred one, or the variant selected), Ctrl+I shows its Mod Info
without loading it, and Escape closes the dialog.

**The pattern editor windows.** Edit > 303-1, 303-2, 808 or 909 Pattern Editor... (or Ctrl+E
on that machine's section) opens a window for one pattern. The focus goes to its first
control, Pattern, and Escape closes the window and brings you back. Tab reaches the other
controls by name: Length, Shuffle, Shift, Copy, Paste, Clear, and on a 303 Transpose, on the
909 Entry. The 303's "Step editor" has the same keys and words as the panel's step editor;
the drum machines' "Steps" grid has the same keys and words as the panel's drum grid. F2 reads
the window's pattern. Nothing is spoken while the song plays.

**Files.** File > Open, Save As and Export use the system's own file dialogs in this mode.

**Other windows.** Help > Keyboard Shortcuts, File > Info, Help > About and Mods > Info are read
line by line with Tab. Options > Audio Output names its four lists (Driver, Device, Sample
rate, Buffer size), says a change once, and its "In use" lines are reached with Tab. A question
(unsaved changes, Replace, Initialize Song from Pattern Mode) takes the focus on its default
answer. When a window closes the focus goes back where it was.

**MIDI.** Options > MIDI... names its lists as Audio Output does (Port, Channel, Keyboard mode)
and has the check box Remote MIDI Control. With it on, a knob, switch or pattern moved from a
MIDI controller is said once with its name and new value when you stop moving it ("303-1
Cutoff: 1.24 kilohertz"), also while the song plays; several moved together are said in the
order you moved them. A controller unplugged is said once ("MIDI input NAME was lost"); plug it
back in and choose it again in the Port list.

**The classic look.** View > Classic reads and works the same as View > Modern; switching keeps
your place and says nothing. The classic panel's round 808 instrument knob is skipped: Up and
Down on the drum grid choose the instrument.

**Known limits.**
- It has been checked by ear with NVDA on Windows by the person it is made for (from
  2026-11-07 on; the items heard are in [docs/accessibility_done.md](docs/accessibility_done.md),
  those waiting in [docs/accessibility_todo.md](docs/accessibility_todo.md)). Outside what the
  checklist covers, expect rough places.
- Only NVDA on Windows is tested. Narrator, JAWS and braille are not (whoever needs them is
  welcome to test and report), and macOS and Linux are not developed in this fork.
- The drum grids are not a real table to the screen reader: each cell carries its
  instrument and step in its own text, and the arrow keys are the program's.
- The meters are read as lit segments (F4), not decibels.

- [docs/accessibility.md](docs/accessibility.md): what screen reader mode does, part by part,
  each marked as heard with NVDA, tested only, to do or not built; the history; and notes for
  developers.
- [docs/accessibility_todo.md](docs/accessibility_todo.md): what is still to do: the checks
  by ear with their steps, the choices to confirm, the known gaps, the open tasks.
- [docs/accessibility_done.md](docs/accessibility_done.md): what is done: the decisions, the
  work round by round, the measurements, the faults heard and fixed, and the checklist items
  heard working.
- [docs/accessibility_plan.md](docs/accessibility_plan.md): the milestone, the ground rules of
  the work, and the plan's ids.

## Quick start

1. **Download** from this fork's
   [Releases](https://github.com/dengopaiv/accessible-openrb-338/releases), which has screen
   reader mode. The fork is built for Windows x64 only, as one portable zip,
   `OpenRB-338-<version>-x86_64-pc-windows-msvc.zip`: nothing to install, and it keeps its
   settings and logs in its own folder (step 2). For macOS, Linux and Windows on ARM,
   OpenRB-338's own
   [Releases](https://github.com/pingw33n/openrb-338/releases) has these packages, without
   screen reader mode:

   | System | File |
   |---|---|
   | macOS, Apple silicon | `OpenRB-338-<version>-aarch64-apple-darwin.dmg` |
   | macOS, Intel | `OpenRB-338-<version>-x86_64-apple-darwin.dmg` |
   | Windows, ARM64 | upstream's `OpenRB-338-<version>-arm64-setup.exe` (an installer; this fork ships none) |
   | Linux, x86_64 | `OpenRB-338-<version>-x86_64.AppImage` |
   | Linux, ARM64 | `OpenRB-338-<version>-aarch64.AppImage` |

   OpenRB-338's Releases also has plain archives (`.tar.gz`, or `.zip` on Windows) with the two
   binaries.

2. **Install it.**
   - macOS: open the `.dmg` and drag OpenRB-338 to Applications. The image opens normally;
     macOS refuses the unsigned app the first time you start it (Open Anyway in System Settings >
     Privacy & Security on macOS 15, or right-click > Open on macOS 14 and older).
   - Windows, this fork's zip: unpack it anywhere you can write to, a USB stick too, and run
     `OpenRB-338.exe` in the unpacked folder. It is portable: while the file
     `OpenRB-338.portable` (or the fork's older `portable.txt`) lies next to the program, the
     settings (`OpenRB-338.toml`) and the logs (the folder `logs`) are kept beside it, not in
     AppData, and the songs and mods folders chosen inside the folder are remembered relative
     to it, so they work under any drive letter. Delete the marker file to use AppData instead.
   - Linux: make the AppImage executable (`chmod +x OpenRB-338-*.AppImage`).
     It holds its own icon and menu entry: for a menu item, open it with an AppImage tool such
     as Gear Lever or AppImageLauncher.

3. **Optionally, get songs and mods:** download the
   [song collection](https://github.com/pingw33n/rb-songs) and the
   [mod collection](https://github.com/pingw33n/rb-mods), and unpack them anywhere.

4. **Run OpenRB-338.** The binaries are not signed, so the first start needs your permission:
   - **macOS:** the first launch is refused. Open System Settings > Privacy & Security, click
     "Open Anyway" next to OpenRB-338, and confirm. On macOS 14 and older, right-click the app >
     Open > Open works too. Or, in Terminal: `xattr -dr com.apple.quarantine
     /Applications/OpenRB-338.app`.
   - **Windows:** SmartScreen says "Windows protected your PC". Click "More info", then
     "Run anyway". If v2026.1103.0917 exits silently at start on a PC with an Intel GPU (a
     crash in Intel's Vulkan driver), set the environment variable `WGPU_BACKEND=dx12` (for
     example `set WGPU_BACKEND=dx12` in `cmd`, then start `OpenRB-338.exe`); newer releases
     use DX12 on Windows by default.
   - **Linux:** nothing more. If the AppImage does not start because FUSE is missing, install
     `libfuse2` or run it with `--appimage-extract-and-run`.

5. **Point it at your songs and mods.**
   - **Songs:** File > Open... opens the file browser. Go to the folder of your songs and click
     "Use as songs folder", so the browser starts there next time. Then open a song (`.rbs`).
   - **Mods:** Mods > Choose file... opens the browser on mods. Go to your mods folder and click
     "Use as mods folder". The Mods menu then lists every mod in it, and a song finds its mod
     there by name. Mods must be recrypted to load (see below); the mods of the mod collection
     already are.

6. **Play:** press Play, or Space.

## Making mods work in OpenRB-338

The mods of the [mod collection](https://github.com/pingw33n/rb-mods) already work: open them
as they are.

Other mods need one step first. A ReBirth mod's samples are encrypted with a key that ReBirth
reads from `RB20FUL.DAT`, a file on the ReBirth CD. Instead of making you keep that file around,
OpenRB-338 carries the small part of the key that mods use, and needs mods re-encrypted with that
part. `orb mod recrypt` does this:

```sh
# one mod
orb mod recrypt --rb20ful RB20FUL.DAT MyMod.rbm -o MyMod-recrypted.rbm

# every mod of a folder, into another folder
orb mod recrypt --rb20ful RB20FUL.DAT ~/Mods -o ~/Mods-recrypted

# the key read straight from the ReBirth CD image
orb mod recrypt --iso "ReBirth.iso" ~/Mods -o ~/Mods-recrypted
```

Recrypting changes nothing else in the mod: its samples, panel pictures and text stay as they
were. The recrypted file is still a complete mod, and the original ReBirth opens it as before.
`RB20FUL.DAT` must be the one of the 2001 reissue CD (its checksum is checked). A mod that is
already recrypted is only checked and copied.

## Building

See [docs/building.md](docs/building.md).

## License

OpenRB-338 is free software under the [GNU General Public License v3.0](LICENSE) (GPL-3.0-only).
Copyright (C) 2026 the OpenRB-338 authors.

The Windows x86_64 build can play through ASIO drivers, with Steinberg's ASIO SDK under the GPL
Version 3 option of its license ([third_party/asiosdk](third_party/asiosdk/README.md)).
ASIO is a trademark and software of Steinberg Media Technologies GmbH.

ReBirth RB-338 is a trademark of Propellerhead Software (now Reason Studios). OpenRB-338 is not
affiliated with or endorsed by them. The built-in standard kit (`assets/Standard.rbm`) holds
ReBirth's own drum samples and panel pictures. See [assets/README.md](assets/README.md). The
panel's labels are outlines of the Inter typeface (SIL Open Font License 1.1,
[crates/orb-ui-art/fonts/LICENSE.txt](crates/orb-ui-art/fonts/LICENSE.txt)).
