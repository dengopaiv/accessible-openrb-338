# Screen reader accessibility: what is to do

**State on 2026-11-30, after item 40 was heard.** This is what is left of milestone m-7,
written to work alone: the checks to hear with NVDA, each with its steps, and the gaps that
have no task. What is done is in
[accessibility_done.md](accessibility_done.md). The milestone, the ground rules and the
document map are in [accessibility_plan.md](accessibility_plan.md). What the program does, part
by part, is in [accessibility.md](accessibility.md).

In short:

1. [Checks by ear](#1-checks-by-ear): items 44 and 45.
2. [Choices to confirm](#2-choices-to-confirm): none left; all twelve were kept on 2026-11-30.
3. [Known gaps, with no task](#3-known-gaps-with-no-task): none.
4. [Open tasks](#4-open-tasks): TASK-262, your next NVDA pass, and TASK-263, the rest of the
   MIDI input, which waits for IDA. TASK-244 closed with item 40 on 2026-11-30.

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
same numbers, and the next new item is 46.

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

**45. The MIDI input (TASK-261).** Not on your list for now (2026-11-30: you will not test it
soon; it is there for another user who wants it, who can report what they hear). Needs a
build with TASK-261 and a MIDI controller (a
keyboard or a box of knobs) plugged in before the program starts. It sends on channel 1 unless
you set it otherwise. Keep the volume low.
- Options > MIDI... The focus lands on Port, which reads "None" and "Alt+Down opens the list"
  (no port is opened until you choose one, your decision of 2026-11-30). Alt+Down; the list has
  None and your controller. Choose it with Enter: NVDA says once "Port: NAME". Tab to Channel
  ("1"), then to Remote MIDI Control (a check box): Space checks it; it must be checked for
  everything below. Tab to Keyboard mode: it reads Select Patterns (the default now, your
  decision of 2026-11-30). Alt+Down opens its list, Down moves to Program Synth, Enter chooses
  it: NVDA says "Program synth from keyboard". Alt+Down, Up, Enter goes back to Select
  Patterns ("Select patterns from keyboard").
  Escape on an open list closes only the list; Escape again closes the window and the focus
  goes back where it was.
- Set one knob of the controller to send control change 25 on channel 1 (its own setup or
  editor does that), and a second knob to control change 7 (the master level). Turn the first:
  the 303-1 Cutoff moves. NVDA says nothing while you
  turn, then once "303-1 Cutoff: ..." with its value, about a third of a second after you stop.
  Turn the two knobs one after the other quickly: one message names both, in the order you
  turned them. Start the song (F5 or note 69) and turn again: it is said while the song plays too.
- Play keys of the controller: notes 12 to 63 select patterns (in Select Patterns mode); NVDA
  says "808 pattern C4" and the like. Note 95 switches to Program Synth (note 96 back to Select
  Patterns; note 64 flips between the two); then the notes program the row with the row focus
  (notes 65 to 68 choose 303-1 to the 909: "Row focus: 303-1"), and each press is said
  ("303-1 Step 1: D, accent").
- Unplug the controller. NVDA says once "MIDI input NAME was lost". Plug it back in: nothing is
  said and the program does not take it again by itself; Options > MIDI reads "NAME (not open)"
  in Port; choose it again and it works.
- Close and start the program again: the controller is opened by itself (it was saved), and the
  keyboard mode is the one you left.
- Not in this item: Quick Mapping, Sync to MIDI Clock and the MIDI and Sync lights. They are
  TASK-263, which waits until IDA is available on this PC.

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

- **TASK-262** (medium, yours): your new NVDA pass, for the work after 2026-11-30, with item
  45 (TASK-261, the MIDI input, Done).
- **TASK-263** (medium, an agent's, no milestone): Quick Mapping, Sync to MIDI Clock and the
  MIDI and Sync lights of the MIDI input ("Merge now, rest later", 2026-11-30). It waits until
  IDA (the idalib tools and your databases) is available on this PC.

TASK-244 (your NVDA pass of the work since 2026-11-27) is Done: item 40 was its last
criterion, heard on 2026-11-30 ("40 works"). TASK-260 is Done too, and its check by ear is
item 44 above; a fault heard in it becomes a new bug task in m-7, with its own new item here.
