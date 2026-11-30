# Screen reader accessibility: what is to do

**State on 2026-11-30.** This is what is left of milestone m-7, written to work alone: the
checks to hear with NVDA, each with its steps, the choices the agents made that you have not
confirmed, and the gaps that have no task. What is done is in
[accessibility_done.md](accessibility_done.md). The milestone, the ground rules and the
document map are in [accessibility_plan.md](accessibility_plan.md). What the program does, part
by part, is in [accessibility.md](accessibility.md).

In short:

1. [Checks by ear](#1-checks-by-ear): 8 items, one of them optional.
2. [Choices to confirm](#2-choices-to-confirm): 12 details of the classic look and the pattern
   editor windows, each built as described.
3. [Known gaps, with no task](#3-known-gaps-with-no-task): 5.
4. [Open tasks](#4-open-tasks): TASK-244 only. Milestone m-7 is done when it is.

Nothing here is waiting for an agent. Every item waits for you.

## 1. Checks by ear

Agents cannot hear NVDA, so each item below was checked by tests only.

**Which program.** `target\release\OpenRB-338.exe`, built on 2026-11-30 at 16:44 or later, or
the next release zip. It has everything below, item 43 included.

**How to report.** Keep a Notepad document beside this one, write each item's number and what
you heard ("37: works", "40: Escape still loses the focus"), and paste it into the chat. Claude
records the results: an item heard working moves to accessibility_done.md, and a fault becomes a
bug task with its own new item here.

Run with screen reader mode on (Automatic turns it on while NVDA runs). The numbers are the
checklist's, kept from the first pass: the items heard are in accessibility_done.md under the
same numbers, and the next new item is 44.

**26. The Export format kept (TASK-204).** In song mode: press F12 first; F3 says the mode.
- File > Export Loop as Audio File opens the system dialog with WAV as the type.
- Save as `a.flac` (pick FLAC in the type list, or type the extension).
- Export again: the type list offers FLAC first, and NVDA reads it as the file type.
- A name typed without an extension (`b`) is saved as `b.flac`.
- Restart the program: the dialog still offers FLAC first.
- With the mode off, the in-app browser starts on WAV as before.

Why again: on 2026-11-28 the item could not be found. It is off in pattern mode, and Up and
Down skipped it then; that is fixed (TASK-250, item 39, heard).

**29. The Initialize Song question (TASK-237).** In song mode (F12 first; the item is off in
pattern mode):
- Edit > Initialize Song from Pattern Mode: NVDA reads the title and the original's text, with
  the focus on Initialize;
- Tab reaches Cancel;
- after either answer the focus is back where it was.

Why again: the same as item 26. Item 38, heard on 2026-11-30, already showed that the question
waits for your key; this item is about how it reads and where the focus goes.

**31. Options > Audio Output as a whole (TASK-234), on WASAPI.**
- The window is announced as Audio Output, and the focus lands on Driver.
- Driver, Device, Sample rate and Buffer size are each read with their name and the chosen
  value.
- A change in a list is said once ("Sample rate: 48000 Hz"); item 37 has the keys.
- Tab reaches the In use lines and reads them as "label: value".
- The numbers that refresh every 500 ms are never spoken.
- Escape closes an open list first, then the window, and the focus returns to the panel.

Why again: on 2026-11-28 the lists opened only with Space and Escape lost the focus (fixed by
TASK-248, item 37), and ASIO gave an error (TASK-251, item 40). The rest was not heard.

**35. Audio Output after a lost device (TASK-245).** This needs a device you can unplug, such
as a USB headset or the MiniFuse. In Options > Audio Output, choose it under Device, then
unplug it, or quit, unplug it and start the program again. After the program falls back, NVDA
reads the Device list as the device in use (System default), not the lost one.

**37. Audio Output's lists as a Windows combo box (TASK-248).** In Options > Audio Output:
- NVDA reads each of Driver, Device, Sample rate and Buffer size with its value, then
  "Alt+Down opens the list";
- Alt+Down, Enter and Space open the list; NVDA says the highlighted entry, which starts on the
  chosen one;
- Up and Down in the open list move the highlight and NVDA says each entry once; nothing is
  chosen yet; at the ends it stays;
- Enter, Space or Alt+Up choose the highlighted entry: NVDA says the change once ("Sample rate:
  48000 Hz") and reads the box again, because the focus stays on it;
- Escape closes the list, keeps the choice as it was, says nothing new, and NVDA reads the box
  again; a second Escape closes the window and the focus returns to the panel;
- on a closed box Up, Down, Home and End choose the previous, next, first and last entry at
  once, each said once, no wrap;
- Help > Keyboard Shortcuts has a line "In Options > Audio Output" with these keys.

**40. ASIO's System default (TASK-251).** On your PC cpal, the audio library, lists only
ReaRoute ASIO (x64). Realtek ASIO is not listed because it answers no sample rate (TASK-252;
left as it is, TASK-253); why the MiniFuse driver is not listed is not known. Keep the volume
low.
- With REAPER not running: Options > Audio Output, Driver: ASIO, Device: System default. NVDA
  says once "Audio output: ReaRoute ASIO (x64) did not open (sample clock or rate cannot be
  determined or is not present; is its device connected, or the program it needs running?).
  Back on WASAPI, System default." The Driver box then reads WASAPI, the Device box System
  default, and the song plays.
- With REAPER running, the same choice opens ReaRoute: no message, the Driver box reads ASIO,
  the Device box System default, and the In use lines read ASIO: ReaRoute ASIO (x64).
- After a restart the saved Driver is still ASIO with Device System default (it is not replaced
  by the driver that opened).

**42. Optional: the window drawn with OpenGL (TASK-254).** The program uses OpenGL by itself
only when the usual graphics fail, which does not happen on your PCs, so this check forces it.
In a command prompt in the program's folder, type `set ORB_RENDERER=glow`, then
`OpenRB-338.exe`. Then:
- F6 and Tab through a few sections, change a knob, F5 to play and stop: everything reads as
  usual;
- close the program; the newest run log in the `logs` folder beside the program has the line
  "window created; graphics: OpenGL (glow)".

Closing the command prompt ends the setting; a program started from Explorer is not affected.
The UI Automation tree under OpenGL was measured the same as the usual one, so this check is
only for your confidence; if you skip it, it rests on that measurement.

**43. The row focus is spoken (TASK-259).** The song stopped:
- F6 to the Transport, then F6 to "303-1": NVDA says the section's name, and no "Row focus"
  follows if 303-1 already had the row focus (it does at the start). F6 to "303-2": NVDA says
  the section's name and then "Row focus" once. The same for 808 and 909.
- Tab inside a section says nothing more about the row.
- Ctrl+Down says "Row focus: 909" when the row was 808, and wraps: from 909 it says "Row focus:
  303-1". Ctrl+Up goes the other way. One message per press, also with the song playing; when
  you hold the key, only the first press speaks (the repeats move nothing).
- The focus does not move: you are still on the same control.
- F1 (Keyboard Shortcuts): the line for Ctrl+Up / Ctrl+Down says the row is spoken.
- Options > Screen Reader Mode > Off: Ctrl+Up / Ctrl+Down say nothing new, as before.

**Worth repeating, if you have the time.** Items 1 to 22 were heard on 2026-11-07. The upstream
merges of 2026-11-18 and 2026-11-26 moved the screen reader code into upstream's
`controller.rs` and added the Edit and View menus. The tests pass, but the items have not been
heard since. Their steps are in accessibility_done.md. Item 25 (the Mods menu's checked entry)
was heard with no mods installed; with a mod of several variants playing, its name's submenu
and the playing file inside it should read as checked.

## 2. Choices to confirm

The agents of task-235, task-236 and task-238 had to settle these to finish. Each is built as
described. Answer them by number in the chat ("1: keep", "4: change, only in Program Synth
mode"). A choice kept goes to the decisions in accessibility_done.md; a choice changed becomes a
task.

The classic look (task-238):

1. The classic panel has a round 808 knob for choosing the drum instrument. In screen reader
   mode it is hidden and is not a stop, because Up and Down on the drum grid choose the
   instrument already. The alternative is to name it and make it a stop.

The 303 Pattern Editor windows (task-235):

2. One Pattern spin button (A1 to D8), as on the panel, instead of the window's bank buttons,
   number and arrows.
3. No pitch mode in the window. The panel's step editor has one; the window has the step
   editor's other keys.
4. The window's programming keys work in either keyboard mode, also when the panel's keys are
   set to select patterns (Ctrl+G).
5. The window opens on the pattern the step editor last chose (its pinned pattern), not on the
   one the song is playing. Task-235's notes leave this one to you.
6. The steps are one control you move through, as the panel's step editor, not 16 separate
   items.

The 808 and 909 Pattern Editor windows (task-236):

7. The grid's rows start with Accent, as on the panel. Upstream's window, as drawn with the
   mode off, has AC at the bottom; in the mode the window's picture follows the grid, Accent at
   the top.
8. The window has its own cursor. It starts at Bass drum, step 1 each time the window opens,
   and moving it does not change the panel's selected instrument.
9. The Tab order: Pattern, Steps, the 909's Entry, Length, Shuffle, Shift left, Shift right,
   Copy, Paste, Clear. Steps comes second, as the 303 window's Step editor.
10. The cells say the panel grid's words (on, accent, flam, accent and flam). The 909's Entry
    switch says both upstream's names and the grid's words: "Cycle", "Low (on)", "High
    (accent)", "Flam".
11. Holding Ctrl or Alt does not change the Entry display. The keys pressed with Space choose
    what is set, as on the panel.
12. Setting one hi-hat clears the other without saying so, as on the panel.

## 3. Known gaps, with no task

These were found while checking the plan against the code, or are limits the work already
named. None has a task. You decide whether each becomes one.

- **Braille.** No one has checked what a braille display shows: neither the controls' names
  and values nor how NVDA presents the announcements (live regions) in braille.
- **The meters** are read as lit segments by F4 ("7 of 10"), not in decibels: the original's
  meter scale has not been read.
- **The drum grids** are not real tables to the screen reader. Each cell carries its instrument
  and step in its own name, and the arrow keys are the program's. NVDA's table commands do
  nothing there.
- **Other screen readers.** Narrator and JAWS read the same UI Automation tree, but no one has
  tried them.
- **A MIDI input port**, when it comes (you kept orb-player's MIDI layer for it on 2026-11-27),
  will need its own screen reader work: choosing the port, and what is spoken when notes
  arrive.

Not gaps, but decided: macOS and Linux are not developed in the fork (2026-11-30), and there is
no web version (2026-11-05).

## 4. Open tasks

- **TASK-244** (medium, yours): the NVDA pass of the work since 2026-11-27. It is done when the
  items of section 1 that belong to it are heard.

For Claude's bookkeeping, the items of section 1 and TASK-244's acceptance criteria: item 29 is
criterion 1, 31 is 3, 35 is 7, 37 is 9, 40 is 12, 42 is 14 (optional; it rests on the UI
Automation measurement if skipped) and 43 is 15. Item 26 has no open task: TASK-204 is Done,
and only the checklist holds its mark.
