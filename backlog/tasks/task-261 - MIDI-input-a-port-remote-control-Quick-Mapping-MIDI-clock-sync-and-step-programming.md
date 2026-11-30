---
id: TASK-261
title: 'MIDI input: a port, remote control, step programming and recording by MIDI'
status: Done
assignee:
  - '@agent-complex'
created_date: '2026-11-30T17:22:00Z'
updated_date: '2026-11-30T18:26:00Z'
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
- [x] #1 A MIDI 1.0 input port on Windows (WinMM): Options > MIDI... opens a window with Port (the MIDI inputs Windows lists, and None), Channel (1 to 16), Remote MIDI Control (on/off) and Keyboard mode (Select Patterns / Program Synth); the choices are saved in the settings file and the port is reopened by name at start (with no saved port none is opened: the user's decision of 2026-11-30, a difference from the original recorded in docs/midi.md); the bytes of the open port feed orb_player::midi through a seam that tests drive without a device. (The Mapping and Sync to MIDI Clock boxes moved to TASK-263.)
- [x] #2 Remote MIDI Control with the Standard Mapping moves the panel as the original (docs/standard_midi_mapping.md sections 1 to 6) on the chosen channel, only when on; tests feed bytes through the seam and check the panel and the player
- [x] #3 Program Synth from Keyboard: in that keyboard mode the notes of docs/standard_midi_mapping.md section 7 program the focused section's steps (303 pitch keys, octave, accent, slide, note/pause, back, pitch mode; 808 and 909 step toggles and instrument choice) as the panel's own keys do; tests. (Former criteria 3, Quick Mapping, and 5, Sync to MIDI Clock, moved to TASK-263.)
- [x] #4 A MIDI move in song mode with Record on is recorded like a mouse move; tested. (The MIDI and Sync LEDs moved to TASK-263.)
- [x] #5 Screen reader mode: the MIDI window reads as Options > Audio Output does (named boxes, Alt+Down, the hint, Escape keeps the focus, one announcement per change); a control moved by MIDI is said once with its name and new value when the moves stop (about 0.3 s), also during playback, each control of a burst once in order; a lost port is said once and not reopened by itself; nothing is spoken with the mode off; a11y tests cover each
- [x] #6 The keyboard mode starts in Select Patterns, the original's default, for the computer keys and MIDI, and is saved between starts (the user's decision of 2026-11-30); listed among the ground rules' exceptions (docs/accessibility_plan.md), in the README and the CHANGELOG; the tests that assumed Program Synth at start set it
- [x] #7 Docs: docs/midi.md section 3 rewritten for the port (3.4 lists what TASK-263 reads in IDA); docs/ui_spec.md (the MIDI window, the keyboard mode); docs/accessibility.md (a part with its state mark), docs/accessibility_done.md (a row in a new round, the decisions row), docs/accessibility_todo.md (checklist item 45 with the steps by ear), the README, Help > Keyboard Shortcuts (a line for Options > MIDI), a line in CHANGELOG.md's next section; the by-ear check added as one acceptance criterion of the user's NVDA pass task (TASK-262). (The IDA sections moved to TASK-263.)
- [x] #8 cargo test (whole workspace) passes; cargo clippy --all-targets -- -D warnings and cargo +nightly fmt --all --check are clean
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
IDA: the idalib MCP tools are not loaded in this agent's session (ToolSearch for "idalib ida" finds nothing), so nothing is read in IDA here. Per the supervisor's prompt: no guessing; the parts that need IDA (Quick Mapping, AC 3; Sync to MIDI Clock, AC 5; the MIDI and Sync LEDs' frames and timing, AC 6's first half) are left for a session with the tools, and their criteria stay unchecked.

Plan (the order of the description, the IDA parts left out):
1. orb-player/src/midi_in.rs: the WinMM MIDI 1.0 input port with no new crate (a local extern block for winmm.dll, as crash.rs and main.rs do): the input list (midiInGetNumDevs, midiInGetDevCapsW), open by name, the callback (MIM_DATA) packing each short message into its bytes in a shared queue, a waker that asks the UI for a frame; the seam: Port::for_test gives a Feeder that pushes timed bytes as the callback does; a lost port is found by the list no longer naming it (polled once a second).
2. orb-player/src/midi.rs: the Program Synth notes (docs/standard_midi_mapping.md section 7) as Action::Program, resolved against the focused row: 303 pitch keys, octave down/up, accent, slide, note/pause, 30 and 31 Back, 32 pitch mode; 808 and 909 step toggles 12..27 and instrument choice 28..39 (909 notes 34 and 36 at their intended 6 and 8 [G]); tests.
3. orb-ui settings: midi_port (name), midi_channel (1..16), midi_remote (bool), keyboard_mode; read, merge, save; tests.
4. orb-ui midi_window.rs: Options > MIDI... with Port (None and the inputs), Channel 1..16, Keyboard mode as combo boxes (the Audio Output window's combo, generalized over what it chooses) and Remote MIDI Control as a check box; Win::Midi for the focus rules; menu item.
5. orb-ui: App::midi_poll every frame: the port's bytes into the Standard Mapping when Remote MIDI Control is on (channel and keyboard mode from the settings), the commands through Link::send, the view actions on the panel (bank, focus, instrument, keyboard mode, Program Synth presses); screen reader mode: the moved controls said once each, in order, after 0.3 s without a move; a lost port said once and not reopened; the saved port opened by name at start (main.rs).
6. Tests: the seam into the panel and the player (crates/orb-ui/tests/midi.rs), recording in song mode, the window's a11y, the speech, the lost port, mode off silent.
7. Docs: midi.md section 3, standard_midi_mapping.md 7/8/10, ui_spec.md, accessibility*.md, README, CHANGELOG, key_help if keys; TASK-262 one criterion.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: worktree-agent-ab1e39873c3423e24 (worktree .claude/worktrees/agent-ab1e39873c3423e24).

IDA: not available in this session. ToolSearch for the idalib tools ("idalib ida") found no deferred tool, and none is in the tool list, so no database was opened and no fact was read. Nothing is guessed in its place: Quick Mapping (AC 3), Sync to MIDI Clock (AC 5) and the MIDI and Sync LEDs (first half of AC 6) are not built; docs/midi.md section 3.4 lists what is to be read and where (addresses from the task's description and docs/midi.md section 1). The window has no Mapping and no Sync box yet (AC 1 lists them); it says in a dim line that they are not available yet.

Work, as built:
- crates/orb-player/src/midi_in.rs (new): WinMM input with no new crate (local unsafe extern "system" block for winmm.dll: midiInGetNumDevs, midiInGetDevCapsW, midiInOpen with CALLBACK_FUNCTION 0x30000, midiInStart/Stop/Reset/Close; MIM_DATA 0x3C3 packed bytes via short_message_bytes, time stamp ms). Trait Inputs (list, open by name); SystemInputs (WinMM), FakeInputs + Feeder (the seam). The callback's instance is an Arc<Shared> (queue + waker) taken back after midiInClose.
- crates/orb-player/src/midi.rs: Action::Program(Program) and program(focus, note) for the Program Synth notes (standard_midi_mapping.md section 7): 303 key0..key12, down, up, accent, slide, note_pause, back (30 and 31), pitch_button; drums 12..27 step, 28..39 instrument (909 34/36 = 6/8 [G], the plain n-28), 909 note 40 Flam [G]. StandardMapping::focus (set by notes 65..68), set_bank. data_len pub(crate).
- crates/orb-ui/src/settings.rs: MidiChoice {port, channel 0..15, remote} as midi_port / midi_channel (1..16) / midi_remote_control, and keyboard_mode ("synth"/"patterns"); read, merge, save, setters.
- crates/orb-ui/src/midi_input.rs (new): App::start_midi (saved port by name, saved keyboard mode), midi_poll every frame from App::show (waker = ctx.request_repaint, lost-port check once a second, bytes through the mapping when Remote MIDI Control is on, commands through Link::send, view actions on the panel, Program Synth presses through Panel::press / set_step808 / step909_new_value + set_step909 / select_instrument), the speech queue (SPEAK_AFTER 0.3 s, dedupe by control in first-move order, one message, focused control left out).
- crates/orb-ui/src/midi_window.rs (new): Options > MIDI... (Port, Channel, Remote MIDI Control check box, Keyboard mode), reusing audio_window's combo (audio_combo made generic over what an entry chooses; ComboSpec/ComboOut pub(crate)). midi_choose (reopens only when the port changes), midi_choose_port (a pick in the Port list always opens: how a lost port is taken back). A saved port that is not open reads "NAME (not open)" and is not selected, so choosing it opens it.
- link.rs: Link::caught_up (the mapping's State follows the snapshot only once the engine ran every command sent; otherwise a second toggle in the next frame read the old state).
- app.rs: Win::Midi, the fields, set_key_mode saves keyboard_mode; menu.rs: Options > MIDI...; main.rs: start_midi after use_system_services; key_help.rs: a line "In Options > MIDI" (screen reader mode).

Choices made that the description does not settle (cheap to change; for the user):
1. No port is opened until the user chooses one. The original opens the first port that opens (0x40E16F..0x40E1C3, docs/midi.md section 2). A WinMM input is held by one program, so opening one unasked takes a controller from a DAW. Recommendation: keep (built). The other option: open the first input at the start when none is saved.
2. The keyboard mode keeps orb's default Program Synth (upstream's, task-070), not the original's Select Patterns. It is one setting for the computer keys and MIDI, so a new user's MIDI notes 12..63 program steps until Select Patterns is chosen (Options > MIDI, Ctrl+G, MIDI note 96). Recommendation: keep orb's default (changing it changes the computer keyboard for every user with the mode off too). The other option: Select Patterns as the default.
3. keyboard_mode is now saved (the original saves it, +0x214). With the mode off this is the one change from upstream's behavior outside the MIDI window: the mode chosen with Ctrl+F/G is kept across starts. AC 1 asks for the choices to be saved.

Failed hypothesis: the first 909 step test expected "on" after one press; the new song's 909 BD step 1 holds 2 (accent), and a click goes round off/on/accent, so the press gave 0. The test now checks (was + 1) % 3.

Move: the port module first sat in orb-player (midi_in.rs); crates/orb-player/tests/no_alloc.rs the_callback_crates_hold_no_lock forbids Mutex anywhere in orb-player's sources, so it moved to orb-ui (crates/orb-ui/src/midi_in.rs; orb_player::midi::data_len made pub for it). The Options menu test a11y_menu_bar an_item_that_opens_no_window_gives_the_focus_back counts Down presses past the items: one more for MIDI... .

Tests (2026-11-30, this worktree, CARGO_TARGET_DIR=main's target):
- cargo test --no-fail-fast: 1275 passed, 0 failed, 9 ignored, 114 test binaries (corpus_golden among them; no engine file changed).
- cargo clippy --all-targets -- -D warnings: clean. cargo +nightly fmt --all --check: clean.
- New: crates/orb-ui/tests/a11y_midi.rs (9: remote control through the port incl. the player's snapshot, channel, on/off, mode off silent; Program Synth on 303, 808, 909, keyboard-mode notes; recording in song mode (recorded_tracks holds the 303-1 cutoff moves, value 90 among them); speech once after 0.3 s, order, during playback, focused control left out; lost port said once, not reopened, "Keys (not open)", reopened by choosing it; start opens the saved port by name, refused port said and kept; Options > MIDI reads as Audio Output; refused open; mode off plain window); audio_settings.rs the_midi_choice_and_the_keyboard_mode_round_trip_through_toml; orb-player midi.rs program_synth_notes_follow_the_focus; midi_in.rs 3 unit tests; midi_window.rs 1; key_help.rs the MIDI line.
Reproduce: cargo test -p orb-ui --test a11y_midi; cargo test -p orb-player --lib midi; cargo test -p orb-ui --lib midi_in.

Criteria at this commit: 2, 4, 7, 9 checked. Open: 1 (the window has no Mapping and no Sync box: they need Quick Mapping and sync, which need IDA; the rest of 1 is done: port, channel, remote, keyboard mode, saved, reopened by name, the default recorded as a difference, the seam), 3 (Quick Mapping: IDA), 5 (sync: IDA), 6 (recording by MIDI done and tested; the LEDs' frames and timing need IDA), 8 (all docs done except the new sections from IDA: docs/midi.md 3.4 lists what is to be read). Status left To Do: the task is not finished; a session with the idalib tools resumes it on this branch and amends this commit.

Supervisor's round, the user's answers of 2026-11-30:
1. "Merge now, rest later": Quick Mapping, Sync to MIDI Clock and the MIDI and Sync LEDs are split off to TASK-263 (no milestone, @agent-complex, waits until IDA is available on this PC). TASK-261's criteria narrowed: the old 1 without the Mapping and Sync boxes, the old 3 and 5 removed, the old 6 to recording by MIDI, the old 8 without the IDA sections; each names TASK-263. (The CLI has no in-place edit of a criterion, so all were removed and written again in order; the new list has 8 criteria, the keyboard mode's decision being its own.)
2. No port at start: kept as built, recorded as the user's decision in docs/midi.md 3.1, docs/ui_spec.md, accessibility_done.md section 1.
3. The keyboard mode starts in Select Patterns (orb-ui keys.rs KeyMode #[default] moved from Synth to Patterns), saved as before. Added to the ground rules' exceptions (accessibility_plan.md), the README's "Where it stands", the CHANGELOG, ui_spec.md sections 10 and 18, accessibility_done.md section 1. Tests that assumed Program Synth at start now set it: keyboard.rs (Harness::new; the Ctrl+F/G test also asserts App::new starts in Select Patterns), a11y_sections.rs and a11y_step303.rs (app()), menu.rs (the Keyboard Shortcuts window marks Select Patterns first), a11y_midi.rs (the Keyboard mode box reads Select Patterns; Down chooses Program Synth), audio_settings.rs (default "patterns"). The first run after the change failed those 18 tests (a11y_sections 4, a11y_step303 4, keyboard 9, menu 1), all from the start mode, none after.

Follow-up task: TASK-263 (Quick Mapping, Sync to MIDI Clock, the MIDI and Sync LEDs; waits for IDA). One more test assumed Program Synth at start: numpad_queue.rs numpad_enter_plays_with_a_303_section_focused_in_screen_reader_mode now sets it. Final run: cargo test --no-fail-fast 1275 passed, 0 failed, 9 ignored (the numpad test rerun alone after its fix: 5 passed); clippy -D warnings and nightly fmt --check clean. Criteria verified: 1 (a11y_midi start/window/seam tests, audio_settings round trip), 2 (remote_control_through_the_port_moves_the_panel: panel and player snapshot), 3 (program_synth_notes_program_the_focused_section, program_synth_notes_follow_the_focus), 4 (a_midi_move_is_recorded_in_song_mode), 5 (options_midi_reads_as_audio_output, a_midi_move_is_said_once_when_the_moves_stop, a_lost_port_is_said_once_and_not_reopened, with_the_mode_off_options_midi_is_a_plain_window), 6 (App::new starts in Select Patterns, keyboard.rs; settings default patterns; docs), 7 (the docs listed), 8 (the run above).

Review round 1 (reviewer sent back; amended in the same commit):
- Defect 1, the testing record: the 1275 count came from the run before the numpad_queue fix; the whole workspace was run again after all the fixes of this round (count below).
- Defect 2, item 45: a closed combo box takes Alt+Down to open (audio_window.rs audio_combo); the keyboard-mode step now says Alt+Down, Down, Enter, and Alt+Down, Up, Enter back.
- Defect 3, item 45: note 64 flips the mode; the step now says note 95 Program Synth, note 96 Select Patterns (docs/standard_midi_mapping.md section 4, 0x42EB5C, 0x42EB86), note 64 flips.
- Defect 4, midi_in.rs: winmm::list() now returns (WinMM device id, name) and SystemInputs::open reads the list at open time and passes the matching id to midiInOpen; before, the place in the filtered list (devices whose midiInGetDevCapsW failed dropped) was taken as the id, and the list was read twice.
- Defect 5: the title is now 'MIDI input: a port, remote control, step programming and recording by MIDI'.
- Nit a: the WinMM callback's body runs in catch_unwind (a panic must not unwind into the driver's thread).
- Nit b: the 'Choices made' item 2 of the notes above (keep Program Synth as the default) is superseded by the user's answer of 2026-11-30: Select Patterns by default, saved (built in the previous round).
- Nit d: item 45 names control change 25 (303-1 Cutoff) and 7 (master level) to set on the controller, and says Remote MIDI Control must be checked.
- Nit e: a11y_midi.rs a_midi_move_is_said_once_when_the_moves_stop asserts no message about 0.2 s after the last move.
- Nit c left as it is (supervisor).

Review round 1 result: after every fix of this round, cargo test --no-fail-fast (whole workspace): 1275 passed, 0 failed, 9 ignored, 114 test binaries; cargo clippy --all-targets -- -D warnings clean; cargo +nightly fmt --all --check clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The app has a MIDI 1.0 input port on Windows (WinMM, no new crate; crates/orb-ui/src/midi_in.rs with a test seam of fake inputs) and Options > MIDI... (Port, Channel, Remote MIDI Control, Keyboard mode; crates/orb-ui/src/midi_window.rs). The choices are saved (midi_port, midi_channel, midi_remote_control, keyboard_mode); the saved port reopens by name at start, and no port opens until the user chooses one (the user's decision of 2026-11-30). Remote MIDI Control runs the Standard Mapping every frame (crates/orb-ui/src/midi_input.rs) and sends its commands as the panel's own, so moves record in song mode. Program Synth notes program the focused section (orb_player::midi::Program). In screen reader mode a moved control is said once with its name and value 0.3 s after the moves stop, in order, also while playing; a lost port is said once and not reopened by itself; nothing is said with the mode off. The keyboard mode starts in Select Patterns, the original's default, and is saved (the user's decision; a ground-rules exception). Quick Mapping, Sync to MIDI Clock and the MIDI and Sync LEDs moved to TASK-263, which waits until IDA is available on this PC ("Merge now, rest later").

Branch worktree-agent-ab1e39873c3423e24, one commit. Tests: cargo test --no-fail-fast, 1275 passed, 0 failed, 9 ignored (corpus_golden among them; no engine code changed); clippy -D warnings and nightly fmt check clean. New tests: crates/orb-ui/tests/a11y_midi.rs (9), the settings round trip, midi.rs and midi_in.rs unit tests, the key help line. Docs: midi.md 3, standard_midi_mapping.md 7 to 10, ui_spec.md, accessibility*.md (item 45, round 9, decisions, ground rules), README, CHANGELOG; TASK-262 got item 45's criterion.
<!-- SECTION:FINAL_SUMMARY:END -->
