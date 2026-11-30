# Screen reader accessibility: what is to do

**State on 2026-11-30, after the pass of the evening.** This is what is left of milestone m-7,
written to work alone: the checks to hear with NVDA, each with its steps, and the gaps that
have no task. What is done is in
[accessibility_done.md](accessibility_done.md). The milestone, the ground rules and the
document map are in [accessibility_plan.md](accessibility_plan.md). What the program does, part
by part, is in [accessibility.md](accessibility.md).

In short:

1. [Checks by ear](#1-checks-by-ear): items 40 and 44.
2. [Choices to confirm](#2-choices-to-confirm): none left; all twelve were kept on 2026-11-30.
3. [Known gaps, with no task](#3-known-gaps-with-no-task): one, a MIDI input port.
4. [Open tasks](#4-open-tasks): TASK-244 (items 40 and 44).
   Milestone m-7 is done when both are.

## 1. Checks by ear

Agents cannot hear NVDA, so each item below was checked by tests only.

**Which program.** `target\release\OpenRB-338.exe`, built on 2026-11-30 at 16:44 or later, or
the next release zip. Item 44 needs a build made after TASK-260 is merged.

**How to report.** Keep a Notepad document beside this one, write each item's number and what
you heard ("37: works", "40: Escape still loses the focus"), and paste it into the chat. Claude
records the results: an item heard working moves to accessibility_done.md, and a fault becomes a
bug task with its own new item here.

Run with screen reader mode on (Automatic turns it on while NVDA runs). The numbers are the
checklist's, kept from the first pass: the items heard are in accessibility_done.md under the
same numbers, and the next new item is 44.

**40. ASIO's System default (TASK-251).** Unplug the MiniFuse first: with it plugged in,
its ASIO driver is listed too and may open first. Then cpal, the audio library, lists only
ReaRoute ASIO (x64) on your PC (Realtek ASIO answers no sample rate and is left out, TASK-252
and TASK-253). Keep the volume low.
- With REAPER not running: Options > Audio Output, Driver: ASIO, Device: System default. NVDA
  says once "Audio output: ReaRoute ASIO (x64) did not open (sample clock or rate cannot be
  determined or is not present; is its device connected, or the program it needs running?).
  Back on WASAPI, System default." The Driver box then reads WASAPI, the Device box System
  default, and the song plays.
- With REAPER running, the same choice opens ReaRoute: no message, the Driver box reads ASIO,
  the Device box System default, and the In use lines read ASIO: ReaRoute ASIO (x64).
- After a restart the saved Driver is still ASIO with Device System default (it is not replaced
  by the driver that opened).

**44. Plugging a lost device back in says no loss (TASK-260).** Needs a build made after the
fix. Keep the volume low. Fault heard in item 35: "it also announces the lost, when the device
is plugged back in".
- Options > Audio Output, Device: the MiniFuse. Play the song.
- Unplug the MiniFuse. NVDA says once "Audio device ... was lost"; the sound goes on the
  System default, and the Device box reads System default (the device in use).
- Plug the MiniFuse back in. NVDA says no "was lost". At most one message is spoken, and it
  names the device in use: "Audio output changed: NAME" (Windows may make the MiniFuse the
  default, or keep the other device). The sound is never silent for more than a moment.
- The program does not move back to the MiniFuse by itself; pick it again in the Device box.

**Worth repeating, if you have the time.** Items 1 to 22 were heard on 2026-11-07. The upstream
merges of 2026-11-18 and 2026-11-26 moved the screen reader code into upstream's
`controller.rs` and added the Edit and View menus. The tests pass, but the items have not been
heard since. Their steps are in accessibility_done.md. Item 25 (the Mods menu's checked entry)
was heard with no mods installed; with a mod of several variants playing, its name's submenu
and the playing file inside it should read as checked.

## 2. Choices to confirm

None left. On 2026-11-30 you kept all twelve (accessibility_done.md, section 1).

## 3. Known gaps, with no task

- **A MIDI input port.** The original had one: Remote MIDI Control (its knobs and switches
  moved by MIDI controllers and notes, on one channel, with the Standard or a Quick Mapping)
  and Sync to MIDI Clock. It sent no MIDI, and MIDI notes never played its sounds: a note
  selected a pattern, programmed a step or flipped a switch (docs/midi.md).
  The fork keeps orb-player's MIDI layer (the Standard Mapping) for a port later (2026-11-27),
  but nothing feeds it yet. A port would need its own screen reader work: choosing the port
  and the channel, and what is spoken when a control moves by MIDI. You decide whether it
  becomes a task.

Decided on 2026-11-30, not wanted: braille, meters in decibels (F4 is good as it is), NVDA's
table commands on the drum grids, and JAWS and Narrator (whoever needs them can test and
report). Also not developed: macOS and Linux, and a web version.

## 4. Open tasks

- **TASK-244** (medium, yours): your NVDA pass of the work since 2026-11-27. Only item 40 is
  left.
- **TASK-260** (built; the check is item 44): plugging a lost device back in announced a loss
  (heard in item 35).

For Claude's bookkeeping: item 40 is TASK-244's criterion 12; every other criterion is checked
(14, item 42, rests on the UI Automation measurement, skipped as it allowed). Item 44 belongs to
TASK-260 and is not one of TASK-244's criteria.
