---
id: TASK-260
title: 'Audio output: plugging a lost device back in announces a loss'
status: Done
assignee:
  - '@agent-worker'
created_date: '2026-11-30T15:40:00Z'
updated_date: '2026-11-30T16:01:00Z'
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
- [x] #1 A test (the controller's seam) shows that a device coming back, and a system default that changes because of it, give no 'was lost' event; a real loss still gives exactly one
- [x] #2 When the output moves to another device after a device comes back, exactly one message names the device in use
- [x] #3 The cause found is written in the task's notes with the evidence (code paths, WASAPI error codes)
- [x] #4 docs/accessibility_todo.md item 44, docs/accessibility_done.md round 8, docs/accessibility.md 3.6 and docs/ui_spec.md updated
- [x] #5 cargo test, cargo clippy --all-targets -- -D warnings and cargo +nightly fmt --all --check pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the poll and device-gone paths and cpal 0.18.2's WASAPI error mapping. 2. Split the device-gone branch of Controller::poll into Controller::gone: a stream following System default whose default device is now another one reopens with one 'Audio output changed: NAME'; otherwise the loss note stays. 3. Seam tests. 4. Docs (todo 44, done round 8, accessibility 3.6, ui_spec).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: worktree-agent-a6d025069d22ef0f7

CAUSE. Verified from code: (1) Controller::poll (control.rs) turned Health::device_gone() into "Audio device NAME was lost" and checks it before the default-device watcher. (2) output.rs Health::error sets fatal for ErrorKind::DeviceNotAvailable, HostUnavailable and StreamInvalidated. (3) cpal 0.18.2 WASAPI (src/host/wasapi/stream.rs): a stream opened on the default device (device.rs default_device_monitor) registers an IMMNotificationClient; OnDefaultDeviceChanged (eConsole) signals the run loop, which calls default_device_change_error: StreamInvalidated if a default endpoint still exists, DeviceNotAvailable if none. Both are fatal in Health. AUDCLNT_E_DEVICE_INVALIDATED also maps to DeviceNotAvailable (mod.rs:62). So any change of the system default invalidates the System-default stream, whether or not its own device is gone. Plugging the MiniFuse back in changes the default, so the Speakers stream (the fallback after the loss) was reported as "Audio device Speakers was lost". Inferred (cannot plug devices): that Windows changes the default when the MiniFuse returns on the user's PC; it matches the user's report and the code path needs nothing else.

FIX (review round 1 applied). Controller::gone decides by the failed stream's own device. If the request follows the system default (no named device, not ASIO), the default device is now another one, and the failed stream's device is still listed by the driver (Controller::is_present, devices::all_devices; the seam's list in tests): a device came back, one "Audio output changed: NAME", no loss. Otherwise the device is really gone (named device, default device unplugged, or no default left): "Audio device NAME was lost" once, then the system default with no second note.

REVIEW ROUND 1. First version said only "changed" when the default device in use was unplugged; the reviewer sent it back (a real loss must say "was lost" once). Fixed with is_present; the old test was replaced by an_unplugged_default_device_is_one_loss_and_no_change_note and a_device_coming_back_while_the_old_default_is_present_is_one_change_no_loss; docs wording updated.

TESTS. Seam tests in control.rs (set_test_default, set_test_present, test_device_gone): device back with old default present = one change note, no loss; unplugged default device = one loss, no change; named device lost = one loss; default with no replacement = one loss. cargo test -p orb-player: 91 pass. Whole cargo test: 1260 pass, 0 failed. clippy -D warnings and nightly fmt --check clean. Not heard by ear: item 44, for the user's pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A stream on System default that WASAPI invalidates because the default device changed (what plugging the MiniFuse back in does) no longer reads as a loss: Controller::gone reopens on the new default with one 'Audio output changed: NAME'. Named-device loss and a default lost with no replacement still say 'was lost' once. Cause: cpal 0.18.2 WASAPI default_device_change_error gives StreamInvalidated/DeviceNotAvailable, both fatal in Health. Branch worktree-agent-a6d025069d22ef0f7, one commit. Tests: 3 new seam tests in control.rs; cargo test, clippy, fmt clean. Item 44 left to the user's pass.
<!-- SECTION:FINAL_SUMMARY:END -->
