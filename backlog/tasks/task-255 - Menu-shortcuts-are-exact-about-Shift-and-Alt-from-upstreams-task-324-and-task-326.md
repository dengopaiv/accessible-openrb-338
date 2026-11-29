---
id: TASK-255
title: >-
  Menu shortcuts are exact about Shift and Alt (from upstream's task-324 and
  task-326)
status: Done
assignee: []
created_date: '2026-11-29T10:00:00Z'
updated_date: '2026-11-29T10:56:00Z'
labels:
  - ui
milestone: m-7
dependencies: []
references:
  - crates/orb-ui/src/shortcuts.rs
  - crates/orb-ui/src/browser.rs
  - crates/orb-ui/src/mod_chooser.rs
  - crates/orb-ui/tests/menu.rs
  - docs/ui_spec.md
priority: medium
type: bug
ordinal: 268200
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: egui's shortcut matching (InputState::consume_shortcut, "logical" matching) ignores an extra Shift or Alt. So Ctrl+Shift+S ran Save (other programs often use it for Save As, so a user expecting a Save As window overwrote the file), Ctrl+Shift+Z ran Undo, and on Windows, where AltGr reaches the program as Ctrl+Alt, AltGr with a shortcut letter (S, Z, N, D, E, F, G, I, M, O, L) also ran that shortcut, even when the user typed a character with it in a text field on a layout that uses AltGr for that letter. Upstream fixed this in shortcuts.rs (commit b8e3b4e, its task-324, Shift; commit 9e34f7a, its task-326, Alt), together with web-only shortcuts the fork does not take.

What: shortcuts::consume and a new shortcuts::consume_in refuse a shortcut without Shift (Alt) while Shift (Alt) is held; the browser's Ctrl+L (EDIT_PATH) and the fork's mod chooser Ctrl+I (CHOOSER_INFO) use consume_in. No web shortcut (OPEN_COLLECTION, OPEN_RANDOM) is added. docs/ui_spec.md section 18 states the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With Shift or Alt added, none of Ctrl+O, N, S, I, Z, D, F, G, E runs (tests/menu.rs a_shortcut_with_shift_or_alt_added_does_not_run), and the test fails without the rule
- [x] #2 The shortcuts without Shift or Alt still work: the existing menu, keyboard and a11y tests pass unchanged
- [x] #3 docs/ui_spec.md and CHANGELOG.md describe the rule; clippy and nightly fmt clean
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read upstream's b8e3b4e and 9e34f7a shortcuts.rs, app.rs, browser.rs, tests/menu.rs; take only the consume rule, not the web shortcuts.
2. shortcuts::consume_in refuses a shortcut without Shift (Alt) while Shift (Alt) is held; consume uses it; browser.rs EDIT_PATH and the fork's mod_chooser.rs CHOOSER_INFO use it.
3. Test in tests/menu.rs over Shift and Alt (Ctrl+Alt is AltGr on Windows) and the keys O, N, S, I, Z, D, F, G, E; confirm it fails without the rule.
4. docs/ui_spec.md section 18; CHANGELOG.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: task-254-glow-fallback (the same branch, its own commit).

Source: upstream b8e3b4e (its task-324, Shift) and 9e34f7a (its task-326, Alt). Not taken: OPEN_COLLECTION, OPEN_RANDOM and their menu items (web only).

Callers changed: crates/orb-ui/src/browser.rs (Ctrl+L), crates/orb-ui/src/mod_chooser.rs (the fork's Ctrl+I). Every other caller goes through shortcuts::consume (app.rs). The screen reader mode's own keys (Ctrl+Tab, Ctrl+Up/Down, Ctrl+Alt+Space) are not shortcuts::consume callers and are unchanged.

Why AltGr matters: app.rs takes the shortcuts whether or not a text field has the focus (only the browser, a prompt, the replace question or the error box stop them), so AltGr+letter in the mod chooser's filter typed the letter and also ran the shortcut (code reading; the by-ear check is item 41).

Test: tests/menu.rs a_shortcut_with_shift_or_alt_added_does_not_run passes; with the rule replaced by `if false` it fails at "Modifiers { shift: true, command: true }+O is not Open" (then restored).

Tests: cargo test (workspace) 1254 pass, 0 fail, 9 ignored; clippy and nightly fmt clean.

Correction, 2026-11-29: AltGr never ran the shortcuts. Real AltGr pressed by script on the Estonian layout (00000425, the user's) in the mod chooser's filter, Right Alt as an extended key with scan codes: a, AltGr+E, AltGr+2, AltGr+S typed U+0061 U+20AC U+0040 U+0161 (a€@š) and opened no window, in the build from before this task and after it. winit 0.30.13 drops the fake LCtrl Windows sends with AltGr on a layout that has it (platform_impl/windows/keyboard.rs:705-717) and filters AltGr out of the modifiers (keyboard_layout.rs:277). The first write-up's AltGr claim came from a test that sent Ctrl + left Alt (VK_MENU), which is what the Alt rule does stop. shortcuts.rs, tests/menu.rs, ui_spec, CHANGELOG, accessibility.md, the plan and README corrected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Menu shortcuts are exact about Shift and Alt: shortcuts::consume and the new consume_in refuse a shortcut without Shift (Alt) while it is held, so Ctrl+Shift+S no longer saves and AltGr (Ctrl+Alt on Windows) with a shortcut's letter no longer runs it. The browser's Ctrl+L and the mod chooser's Ctrl+I use the same rule. From upstream's task-324 and task-326, without their web shortcuts. docs/ui_spec.md section 18 and CHANGELOG.md describe it. New test a_shortcut_with_shift_or_alt_added_does_not_run (fails without the rule); cargo test 1254 pass, clippy and fmt clean. The by-ear check is checklist item 41 (TASK-244 criterion 13).

Correction (2026-11-29): the Alt rule stops Ctrl with the left Alt; AltGr was never affected (winit drops its fake Ctrl), checked in the real window on the Estonian layout.
<!-- SECTION:FINAL_SUMMARY:END -->
