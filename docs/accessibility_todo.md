# Screen reader accessibility: what is to do

**State on 2026-11-30, after item 40 was heard.** This is what is left of milestone m-7,
written to work alone: the checks to hear with NVDA, each with its steps, and the gaps that
have no task. What is done is in
[accessibility_done.md](accessibility_done.md). The milestone, the ground rules and the
document map are in [accessibility_plan.md](accessibility_plan.md). What the program does, part
by part, is in [accessibility.md](accessibility.md).

In short:

1. [Checks by ear](#1-checks-by-ear): item 44.
2. [Choices to confirm](#2-choices-to-confirm): none left; all twelve were kept on 2026-11-30.
3. [Known gaps, with no task](#3-known-gaps-with-no-task): none; the MIDI port is TASK-261.
4. [Open tasks](#4-open-tasks): TASK-261, the MIDI input port (being built), and TASK-262,
   your next NVDA pass. TASK-244 closed with item 40 on 2026-11-30.

## 1. Checks by ear

Agents cannot hear NVDA, so each item below was checked by tests only.

**Which program.** `target\release\OpenRB-338.exe`, built on 2026-11-30 at 18:09 or later
(TASK-260 is in it), or the next release zip.

**How to report.** Keep a Notepad document beside this one, write each item's number and what
you heard ("37: works", "40: Escape still loses the focus"), and paste it into the chat. Claude
records the results: an item heard working moves to accessibility_done.md, and a fault becomes a
bug task with its own new item here.

Run with screen reader mode on (Automatic turns it on while NVDA runs). The numbers are the
checklist's, kept from the first pass: the items heard are in accessibility_done.md under the
same numbers, and the next new item is 45.

**44. Plugging a lost device back in says no loss (TASK-260).** Needs a build made after the
fix. Keep the volume low. Fault heard in item 35: "it also announces the lost, when the device
is plugged back in".
- Options > Audio Output, Device: the MiniFuse. Play the song.
- Unplug the MiniFuse. NVDA says once "Audio device ... was lost"; the sound goes on the
  System default, and the Device box reads System default (the device in use).
- Plug the MiniFuse back in. NVDA says no "was lost". At most one message is spoken, and it
  names the device in use: "Audio output changed: NAME" (Windows may make the MiniFuse the
  default, or keep the other device). The sound is never silent for more than a moment.
- The program does not move back to the MiniFuse by itself; pick it again in the Device box
  (your decision, 2026-11-30).

**Worth repeating, if you have the time.** Items 1 to 22 were heard on 2026-11-07. The upstream
merges of 2026-11-18 and 2026-11-26 moved the screen reader code into upstream's
`controller.rs` and added the Edit and View menus. The tests pass, but the items have not been
heard since. Their steps are in accessibility_done.md. Item 25 (the Mods menu's checked entry)
was heard with no mods installed; with a mod of several variants playing, its name's submenu
and the playing file inside it should read as checked.

## 2. Choices to confirm

None left. On 2026-11-30 you kept all twelve (accessibility_done.md, section 1).

## 3. Known gaps, with no task

None. The MIDI input port became TASK-261 on 2026-11-30 (section 4).

Decided on 2026-11-30, not wanted: braille, meters in decibels (F4 is good as it is), NVDA's
table commands on the drum grids, and JAWS and Narrator (whoever needs them can test and
report). Also not developed: macOS and Linux, and a web version.

## 4. Open tasks

- **TASK-261** (high, an agent's; started 2026-11-30): a MIDI input port, as the original's,
  with your choices of 2026-11-30: MIDI 1.0 only; everything in one task (the port, Remote
  MIDI Control with the Standard Mapping, Quick Mapping, Sync to MIDI Clock, step programming
  from a keyboard, the MIDI and Sync LEDs, recording by MIDI); a control moved by MIDI is said
  once with its name and new value when the moves stop, also while the song plays; a lost
  port is said once and not reopened by itself. When it is built, its check by ear becomes
  item 45 here.
- **TASK-262** (medium, yours): your new NVDA pass, for the work after 2026-11-30. It waits
  for TASK-261.

TASK-244 (your NVDA pass of the work since 2026-11-27) is Done: item 40 was its last
criterion, heard on 2026-11-30 ("40 works"). TASK-260 is Done too, and its check by ear is
item 44 above; a fault heard in it becomes a new bug task in m-7, with its own new item here.
