---
id: TASK-260
title: 'Audio output: plugging a lost device back in announces a loss'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T15:40:00Z'
labels:
  - ui
  - player
milestone: m-7
dependencies: []
references:
  - crates/orb-player/src/control.rs
  - crates/orb-ui/src/audio_window.rs
  - docs/accessibility_todo.md
  - docs/ui_spec.md
priority: medium
type: bug
ordinal: 272000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's NVDA pass, 2026-11-30, checklist item 35 (TASK-245, Audio Output after a lost device): 'Works, but it also announces the lost, when the device is plugged back in.' The user's PC has a MiniFuse, a USB sound card, which they unplug and plug back in. When the device is lost, the program announces it and falls back to the System default (as it should, TASK-245). When the device is plugged back in, a message about a lost device is spoken again, though nothing was lost.

Where to look: crates/orb-player/src/control.rs, Controller::poll. A lost device ('Audio device NAME was lost', when the stream's health says device_gone) releases the stream and opens request.on_system_default(); a changed system default is followed every WATCH_EVERY ('Audio output changed: NAME'); line ~342 has 'Audio output is back on NAME'. A likely cause, not verified: plugging the MiniFuse back in makes Windows change its default endpoint, and the WASAPI stream on the old default endpoint is invalidated (AUDCLNT_E_DEVICE_INVALIDATED), which poll reads as device_gone and reports as a loss of the old default device. Find out what really happens (a seam test of the controller, the log, or by hand where possible; the agent cannot plug devices, so reason from the code and the WASAPI behavior, and write a test of the event sequence with the controller's seam).

What: when a device comes back, or the system default changes because a device came back, no 'was lost' message is spoken. If the output moves to another device, one message says which device is now in use (the existing 'Audio output changed: NAME' or 'Audio output is back on NAME' wording, whichever fits). A real loss is still announced once, as now. The Audio Output window keeps showing the device in use (TASK-245). The same in both screen reader modes (this is the player's messages; with the mode off they go to the status line as now).

Docs: docs/accessibility_todo.md gets a checklist item 44 with the steps (unplug the MiniFuse, hear the loss once, plug it back, hear no loss, at most one message naming the device in use); docs/accessibility_done.md round 8 a row; docs/accessibility.md 3.6 (Audio Output) the behavior; docs/ui_spec.md where the Audio Output messages are described. TASK-244 gets no criterion; the item is checked in the user's next pass.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test (the controller's seam) shows that a device coming back, and a system default that changes because of it, give no 'was lost' event; a real loss still gives exactly one
- [ ] #2 When the output moves to another device after a device comes back, exactly one message names the device in use
- [ ] #3 The cause found is written in the task's notes with the evidence (code paths, WASAPI error codes)
- [ ] #4 docs/accessibility_todo.md item 44, docs/accessibility_done.md round 8, docs/accessibility.md 3.6 and docs/ui_spec.md updated
- [ ] #5 cargo test, cargo clippy --all-targets -- -D warnings and cargo +nightly fmt --all --check pass
<!-- AC:END -->
