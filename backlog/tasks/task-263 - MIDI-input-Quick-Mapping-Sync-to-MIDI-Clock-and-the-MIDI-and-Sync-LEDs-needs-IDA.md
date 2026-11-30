---
id: TASK-263
title: >-
  MIDI input: Quick Mapping, Sync to MIDI Clock and the MIDI and Sync LEDs
  (needs IDA)
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-11-30T18:01:00Z'
labels:
  - re
  - player
  - ui
  - docs
dependencies: []
references:
  - docs/midi.md
  - crates/orb-ui/src/midi_input.rs
  - crates/orb-ui/src/midi_window.rs
priority: medium
type: feature
ordinal: 275000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: TASK-261 (the MIDI input port) asked for the whole of the original's MIDI input, but three parts need the original's code read in IDA, and the agent that built TASK-261 had no IDA tools. The user chose on 2026-11-30 to merge what is built and do these later ("Merge now, rest later"). This task waits until IDA (the idalib MCP server, with the user's Rebirth.exe.i64 and ReBirth.dll.i64 opened as read-only copies) is available on this PC; it has no milestone until then.

What TASK-261 built (read it first): the WinMM port and its test seam (crates/orb-ui/src/midi_in.rs, FakeInputs), Options > MIDI... (crates/orb-ui/src/midi_window.rs: Port, Channel, Remote MIDI Control, Keyboard mode), Remote MIDI Control through orb_player::midi's Standard Mapping and the speech (crates/orb-ui/src/midi_input.rs), the settings (MidiChoice in crates/orb-ui/src/settings.rs), the tests (crates/orb-ui/tests/a11y_midi.rs), docs/midi.md section 3.

What is to be read (docs/midi.md section 3.4; facts with addresses, checked against the disassembly, written into docs/midi.md new sections, a defect of the original also into docs/original_bugs.md):
- Quick Mapping: PERSISTENT_QUICK_MIDI_MAP (vtable 0x4BA634), sub_410808 (the 20 controller numbers and 20 functions), sub_409531 and sub_410F74 (the input callback sub_408FD4 maps a message through the table when Quick Mapping is chosen, settings +0x528: 40 Standard, 41 Quick), the dialog and its Learn field (the first data byte stored at +0x532, 0x40913D).
- Sync to MIDI Clock: the DLL's sync handler dword_4DA5D4 (the exe calls it with time*1000 at 0x40901B for every message while sync is on, sub_409FD0), how the engine's tempo follows it (sub_1001BCC0 returns the MIDI clock's tempo when sync is active, docs/initial_investigation.md near line 310), Start, Stop, Continue and Song Position Pointer, and the tempo knob while synced (sub_4094D4: ignored); sub_4094FA (the setting).
- The MIDI LED and the Sync LED (bitmap 12041, three frames off, green, red; docs/ui_spec.md section 3): when each lights, in which frame, for how long. Both are drawn dark now (the modern skin bakes them into bg_transport in crates/orb-ui-art/src/parts.rs; the classic skin has transport.sync_led and transport.midi_led in assets/ui/classic.tsv).

Options > MIDI then gets a Mapping box (Standard / Quick, with Quick Mapping's own window or part: the 20 rows and Learn) and a Sync to MIDI Clock check box, read in screen reader mode as the window's other boxes (Options > Audio Output's combo: named, the hint "Alt+Down opens the list", Escape keeps the focus, one announcement per change); the dim line that says they are not available yet goes. The user's rules apply as in TASK-261: a control moved by MIDI (also through Quick Mapping) is said once with its name and new value when the moves stop (0.3 s), also while the song plays, each control of a burst once in order; nothing is said with screen reader mode off; the LEDs are never spoken; a lost port is said once and not reopened by itself. MIDI clock must not change the engine's renders: the corpus (cargo test -p orb-engine --test corpus_golden) stays byte for byte; engine code computes in f64, keeps the original's operand order, no FMA.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Quick Mapping as the original, read in IDA with addresses in docs/midi.md: the 20 controller numbers and functions, the Learn field, its window or part of Options > MIDI, the Mapping box (Standard / Quick), saved in the settings; tests through the port's seam (from TASK-261 criterion 3)
- [ ] #2 Sync to MIDI Clock as the original, read in IDA with addresses in docs/midi.md: the tempo follows 24 clocks per quarter note, Start, Stop, Continue and Song Position Pointer act on the transport, the tempo knob is ignored while synced; the Sync to MIDI Clock check box in Options > MIDI, saved; tests with synthetic clock streams; the corpus (cargo test -p orb-engine --test corpus_golden) is unchanged (from TASK-261 criterion 5)
- [ ] #3 The panel's MIDI LED and Sync LED light as the original's, read in IDA (frame and timing), in the modern and the classic skin; never spoken (from TASK-261 criterion 6)
- [ ] #4 Screen reader mode: the new boxes read as Options > MIDI's others (named, the hint, Escape keeps the focus, one announcement per change); a control moved through Quick Mapping is said as a Standard Mapping move is; nothing is spoken with the mode off; a11y tests
- [ ] #5 Docs: docs/midi.md new sections from IDA (and 3.4 removed), docs/original_bugs.md for any defect found, docs/ui_spec.md (the boxes, the LEDs), docs/accessibility.md and accessibility_done.md, a by-ear item in docs/accessibility_todo.md and one criterion in the user's open NVDA pass task, the README's not-implemented line, a CHANGELOG line (from TASK-261 criterion 8)
- [ ] #6 cargo test (whole workspace) passes; cargo clippy --all-targets -- -D warnings and cargo +nightly fmt --all --check are clean
<!-- AC:END -->
