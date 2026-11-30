---
id: TASK-261
title: >-
  MIDI input: a port, remote control, Quick Mapping, MIDI clock sync and step
  programming
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-11-30T17:22:00Z'
updated_date: '2026-11-30T17:22:00Z'
labels:
  - player
  - ui
  - re
  - docs
milestone: m-7
dependencies: []
references:
  - docs/midi.md
  - docs/standard_midi_mapping.md
  - crates/orb-player/src/midi.rs
  - crates/orb-ui/tests/midi.rs
priority: high
type: feature
ordinal: 273000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user, 2026-11-30: "If possible, then a midi input should be made yes." The original ReBirth 2.01 had one MIDI input port (receive only, docs/midi.md section 1): Remote MIDI Control (the panel's knobs, switches and patterns moved by control changes and notes on one channel, through the Standard Mapping or a Quick Mapping the user teaches), Sync to MIDI Clock, and step programming from a keyboard (Program Synth from Keyboard). It sent no MIDI and notes never played a sound (docs/midi.md section 4). The fork kept orb-player's MIDI layer (crates/orb-player/src/midi.rs: the parser and the Standard Mapping, wired to the panel through orb_ui::link::Link::send, crates/orb-ui/tests/midi.rs) for this port (the user, 2026-11-27, task-241), but nothing feeds it.

The user's choices of 2026-11-30 (answers in the chat):
- MIDI 1.0 only, not MIDI 2.0. The original's mapping is MIDI 1.0 with 7-bit values; MIDI 2.0 controllers reach MIDI 1.0 programs through Windows. Use the WinMM MIDI input on Windows (the `midir` crate, MIT, is the expected choice; another crate or direct WinMM calls are fine if simpler). Windows only (the fork's rule).
- Everything in one task: the port, Remote MIDI Control with the Standard Mapping, Quick Mapping, Sync to MIDI Clock, the keyboard mode with step programming, the MIDI and Sync LEDs, recording by MIDI. One commit, as every task.
- Speech: when a control of the panel moves by MIDI, NVDA says the control's name and its new value once, when the moves stop (a short pause, about 0.3 s; tune it), also while the song plays, because it is the user's own action. Several controls moved in one burst: each is said once, in the order they moved. With screen reader mode off nothing is spoken, as for every announcement.
- A lost port (a USB controller unplugged): one message names it ("MIDI input NAME was lost"), and the program does not reopen it by itself when it comes back; the user chooses it again (the same rule the user chose for audio devices, 2026-11-30: "The program shouldn't switch back.").

Note on numbers: docs/midi.md and midi.rs cite task-182, task-184, task-188, task-189, task-194 and task-195; those are UPSTREAM's task numbers (AGENTS.md, "This fork": upstream's ids from 176 up mean upstream's tasks, github.com/pingw33n/openrb-338), not the fork's tasks of the same number. Write this task's id for the new work; where a doc cites upstream's numbers, keep them and mark them "upstream's".

What is known and what must be read in IDA (read-only copies through the idalib MCP tools, never saving the user's databases; facts with addresses, checked against the disassembly):
- Known [C]: the input callback sub_408FD4, the settings (docs/midi.md section 2), the Standard Mapping and the Program Synth notes (docs/standard_midi_mapping.md sections 1 to 8), the defaults (some [G] because of the 44-byte layout shift).
- To read: the Quick Mapping (PERSISTENT_QUICK_MIDI_MAP, vtable 0x4BA634, sub_410808, sub_409531, sub_410F74, the dialog and its Learn field, +0x532): what the 20 functions are and how a value maps; the MIDI LED's timing; the DLL's MIDI clock sync handler (dword_4DA5D4, called with time*1000 at 0x40901B) and how the engine's tempo follows it (sub_1001BCC0 returns the MIDI clock's tempo when sync is active, docs/initial_investigation.md near line 310), with Start, Stop, Continue and Song Position Pointer, and what the tempo knob does while synced (sub_4094D4: ignored); the Sync LED. Write what is found into docs/midi.md (new sections) and docs/original_bugs.md for any defect of the original.

Screen reader (docs/accessibility_plan.md, ground rules): the new windows follow Options > Audio Output's model (TASK-234, TASK-248: named combo boxes with Alt+Down, Enter and Space opening the list, the spoken hint, Escape keeping the focus, one announcement per change). The LEDs are not spoken. With screen reader mode off the new MIDI features still work (they are new; upstream's app has none), and nothing is announced.

Suggested order inside the one commit (the agent may change it, with the reason in the notes): the port and the window, Remote MIDI Control, the speech, Program Synth, the LEDs and recording, then the IDA reading and the code for Quick Mapping and for MIDI clock sync.

The user's NVDA pass for this work is TASK-262: add exactly one acceptance criterion there (item 45), and do not edit TASK-244 or TASK-197.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A MIDI 1.0 input port on Windows (WinMM): Options > MIDI... opens a window with Port (the MIDI inputs Windows lists, and None), Channel (1 to 16), Remote MIDI Control (on/off), Mapping (Standard / Quick), Keyboard mode (Select Patterns / Program Synth) and Sync to MIDI Clock (on/off); the choices are saved in the settings file and the port is reopened by name at start (with no saved port, the original's default is documented and followed, or the difference recorded); the bytes of the open port feed orb_player::midi through a seam that tests drive without a device
- [ ] #2 Remote MIDI Control with the Standard Mapping moves the panel as the original (docs/standard_midi_mapping.md sections 1 to 6) on the chosen channel, only when on; tests feed bytes through the seam and check the panel and the player
- [ ] #3 Quick Mapping as the original, read in IDA with addresses in docs/midi.md: the 20 controller numbers and functions, the Learn field, its window, saved in the settings; tests
- [ ] #4 Program Synth from Keyboard: in that keyboard mode the notes of docs/standard_midi_mapping.md section 7 program the focused section's steps (303 pitch keys, octave, accent, slide, note/pause, back, pitch mode; 808 and 909 step toggles and instrument choice) as the panel's own keys do; tests
- [ ] #5 Sync to MIDI Clock as the original, read in IDA with addresses in docs/midi.md: the tempo follows 24 clocks per quarter note, Start, Stop, Continue and Song Position Pointer act on the transport, the tempo knob is ignored while synced; tests with synthetic clock streams; the corpus (cargo test -p orb-engine --test corpus_golden) is unchanged
- [ ] #6 The panel's MIDI LED and Sync LED light as the original's (docs/ui_spec.md; drawn dark until now); a MIDI move in song mode with Record on is recorded like a mouse move
- [ ] #7 Screen reader mode: the MIDI windows read as Options > Audio Output does (named boxes, Alt+Down, the hint, Escape keeps the focus, one announcement per change); a control moved by MIDI is said once with its name and new value when the moves stop (about 0.3 s), also during playback, each control of a burst once in order; a lost port is said once and not reopened by itself; nothing is spoken with the mode off; a11y tests cover each
- [ ] #8 Docs: docs/midi.md section 3 rewritten for the port, plus the new sections from IDA; docs/ui_spec.md (the MIDI windows, the LEDs); docs/accessibility.md (a part with its state mark), docs/accessibility_done.md (a row in a new round), docs/accessibility_todo.md (checklist item 45 with the steps by ear; the MIDI gap of section 3 removed), the README (screen reader section and features), Help > Keyboard Shortcuts if keys are added, a line in CHANGELOG.md's next section; the by-ear check added as one acceptance criterion of the user's new NVDA pass task
- [ ] #9 cargo test (whole workspace) passes; cargo clippy --all-targets -- -D warnings and cargo +nightly fmt --all --check are clean
<!-- AC:END -->
