---
id: TASK-256
title: >-
  audio_window's a11y unit test fails under plain cargo test (an unapplied
  texture delta)
status: Done
assignee: []
created_date: '2026-11-29T10:00:00Z'
updated_date: '2026-11-29T10:07:00Z'
labels:
  - ui
  - tests
milestone: m-7
dependencies: []
references:
  - crates/orb-ui/src/audio_window.rs
priority: low
type: bug
ordinal: 268300
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: audio_window::a11y_tests::the_in_use_rows_are_lines_a_screen_reader_reads, added by commit 5d2d073 (2026-11-28), drops each frame's egui::FullOutput without clearing its textures_delta. epaint 0.37's TexturesDelta has a debug_assert in Drop ("Dropped TexturesDelta with 1 unapplied deltas"), so the test panics under plain cargo test, whose profile keeps debug assertions (AGENTS.md, Build and test). It passed when it was added because that run was cargo test --release, which has no debug assertions. Found on 2026-11-29 while testing task-254; it fails on main 267ea1b as well.

What: clear out.textures_delta after each run_ui in the test, as every other headless test of orb-ui does (tests/common/a11y.rs and the others).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo test -p orb-ui --lib audio_window passes (9 tests) under the test profile with debug assertions
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce on main 267ea1b (git stash): cargo test -p orb-ui --lib audio_window fails.
2. Clear out.textures_delta after each run_ui in the test, as the other headless tests do.
3. Rerun.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found while testing TASK-254. Reproduced on main 267ea1b with the branch's changes stashed: 8 passed, 1 failed, the panic "Dropped TexturesDelta with 1 unapplied deltas" (epaint-0.37.0 src/textures.rs:337, a debug_assert in Drop). The test came with 5d2d073 (2026-11-28); task-251's commit 04c439a ran cargo test --release, which has no debug assertions, so the failure did not show. After the fix: cargo test -p orb-ui --lib audio_window 9 passed (three runs before the fix all failed). Workspace: 1254 pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
audio_window::a11y_tests::the_in_use_rows_are_lines_a_screen_reader_reads clears each frame's textures_delta, so epaint's debug check no longer panics under plain cargo test (it failed on main since 5d2d073; the release run of 04c439a hid it). cargo test -p orb-ui --lib audio_window 9 pass; workspace 1254 pass.
<!-- SECTION:FINAL_SUMMARY:END -->
