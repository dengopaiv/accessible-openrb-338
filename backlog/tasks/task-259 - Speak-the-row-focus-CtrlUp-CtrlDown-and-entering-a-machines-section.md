---
id: TASK-259
title: 'Speak the row focus: Ctrl+Up / Ctrl+Down and entering a machine''s section'
status: Done
assignee:
  - '@agent-worker'
created_date: '2026-11-30T12:44:00Z'
updated_date: '2026-11-30T14:43:00Z'
labels:
  - ui
milestone: m-7
dependencies: []
references:
  - docs/accessibility.md
  - docs/accessibility_plan.md
  - crates/orb-ui/src/app.rs
  - crates/orb-ui/src/a11y/announce.rs
  - crates/orb-ui/src/key_help.rs
priority: medium
type: feature
ordinal: 271000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's choice of 2026-11-30 ('Announce focus.'), the answer to the known gap 'The row focus is not spoken' (docs/accessibility_plan.md Part 2.4; docs/accessibility.md section 3.2, 'Not built'). The row focus is the original's: the row (303-1, 303-2, 808, 909) that the synth and drum keys go to. In screen reader mode Ctrl+Up and Ctrl+Down move it (wrapping) without moving egui's focus, and entering a machine's section gives that machine the row focus (crates/orb-ui/src/app.rs near line 326 and 1582). Today neither is spoken: Ctrl+Up / Ctrl+Down are silent, and entering a section says only the section's name. The proposal of 2026-11-05 meant both to be announced.

What: in screen reader mode,
- Ctrl+Up and Ctrl+Down announce the row that now has the row focus, once, with the names the sections use (303-1, 303-2, 808, 909, TASK-239), for example 'Row focus: 909'. A press always says the row, also while the song plays (it answers a key).
- Entering a machine's section that moves the row focus there says so once with the section's name (for example '808 section, row focus', the exact wording in the agent's judgment, short and not doubled). When the row focus was already on that machine, nothing extra is said.
- With screen reader mode off nothing changes (the ground rule, docs/accessibility_plan.md Part 4).
- Help > Keyboard Shortcuts' line for Ctrl+Up / Ctrl+Down (crates/orb-ui/src/key_help.rs) says the row is spoken.
Announcements go through the existing announce path (crates/orb-ui/src/a11y/announce.rs), one per action, never repeated by a held key's repeats beyond one per move.

Docs: docs/accessibility.md 3.2 and its table row 'The row focus spoken' move from Not built to tested only; docs/accessibility_plan.md gets the round in Part 1.2, the gap removed from Part 2.4, and a new NVDA checklist item in Part 3 (the next free number, 43) with the steps, listed in Part 2.1's waiting table; docs/ui_spec.md section 20 if it describes the row focus keys. TASK-244 gets the item as a new acceptance criterion.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In screen reader mode Ctrl+Up and Ctrl+Down each announce the new row focus once by its section name (303-1, 303-2, 808, 909), covered by an a11y test
- [x] #2 In screen reader mode, entering a machine's section that moves the row focus announces it once; entering the section of the machine that already has the row focus adds nothing; covered by a test
- [x] #3 With screen reader mode off the behavior and the announcements are unchanged (a test or the existing mode-off tests show it)
- [x] #4 Help > Keyboard Shortcuts in screen reader mode says Ctrl+Up / Ctrl+Down speak the row
- [x] #5 docs/accessibility.md 3.2, docs/accessibility_plan.md (Part 1.2, 2.1, 2.4, Part 3 item 43) and TASK-244 (a new criterion for item 43) updated
- [x] #6 cargo test, cargo clippy --all-targets -- -D warnings and cargo +nightly fmt --all --check pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. controller.rs act(): after Action::Focus announce 'Row focus: <name>' (announce() is a no-op with the mode off). 2. app.rs follow_section: when entering a machine's section moves the row focus, announce 'Row focus' (the section name is NVDA's own; nothing when the row already had it). 3. key_help line. 4. tests/a11y_row_focus.rs. 5. docs: accessibility.md 3.2, plan Part 1.2/2.1/2.3/3 item 43, README, ui_spec; TASK-244 criterion.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-30, when created: the gap is already removed from docs/accessibility_plan.md Part 2.4 and the task is listed in Part 2.3; README.md's screen reader section (the line 'Moving the row focus ... is not spoken') also needs updating when it is built.

Branch: worktree-agent-a2c1575ae04161bac

Tests: crates/orb-ui/tests/a11y_row_focus.rs (3 tests: one message per Ctrl+Up/Down press with the names; section entry says 'Row focus' only when the row moves, nothing for 303-1 at start, nothing on a later frame; mode off silent). cargo test 1257 pass, clippy and nightly fmt clean. Wording: 'Row focus: 909' and 'Row focus' (section name left to NVDA, so not doubled). README line and ui_spec updated too.

Review round 1 (send back), fixed in the amended commit: the mode-off test now also covers Ctrl+Up/Down (row focus stays, as pinned from a run: with the mode off they are not the row keys; nothing said) and F6/Tab through the sections (row focus and announcer serial unchanged); docs say one message per press and a held key's repeats move nothing; Part 2.3's TASK-244 row lists item 26; ui_spec paragraph reflowed. orb-ui 774 pass, clippy and fmt clean.

2026-11-30, after the merge: the user kept the section-entry wording 'Row focus' as built (asked by the supervisor; recorded in docs/accessibility_plan.md Part 1.1).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ctrl+Up/Down announce 'Row focus: <row>' once per press (controller.rs act); entering a machine's section that moves the row focus announces 'Row focus' once (app.rs follow_section), nothing when it already had it. Mode off unchanged (announce is a no-op). Help line updated (key_help.rs). Docs: accessibility.md 3.2, plan Parts 1.2/2.1/2.3/3 item 43, README, ui_spec; TASK-244 got a criterion for item 43. Branch worktree-agent-a2c1575ae04161bac, one commit. cargo test 1257 pass, clippy and fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
