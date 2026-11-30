---
id: TASK-257
title: >-
  Decide: how upstream's web-version commits are taken (merge without the web
  files, or port by hand)
status: Done
assignee:
  - '@dengopaiv'
created_date: '2026-11-29T10:06:00Z'
updated_date: '2026-11-30T12:44:00Z'
labels:
  - decision
  - docs
milestone: m-7
dependencies: []
references:
  - docs/accessibility_plan.md
  - https://github.com/pingw33n/openrb-338
priority: low
type: spike
ordinal: 268400
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: on 2026-11-29 upstream's 49 commits after the last merge (f83c54f, TASK-233) up to 0438f7f were studied (docs/accessibility_plan.md Part 4, "The upstream merges"). Almost all of them are upstream's web version: the app on wasm32 (crates/orb-web, scripts/build-web.sh, docs/web.md), the AudioWorklet audio output and its recovery (orb-player's web module, recovery.rs), the rb-songs and rb-mods collections on the page (orb web-index), shareable links, GoatCounter, and the Pages workflow that publishes it. The fork has no web version (TASK-198, the user, 2026-11-05: "The program will never have a web version"). The two desktop changes were ported by hand as TASK-254 (OpenGL fallback) and TASK-255 (exact Shift and Alt in shortcuts). Each upstream merge is its own task, decided by the user first (docs/accessibility_plan.md Part 4, Risks).

The question: how later upstream work comes in, now that upstream's shared files carry web code.

Options:
A. Keep porting desktop changes by hand; never merge the web commits. Nothing of the web comes in; each port is manual, and a later real merge still starts from f83c54f and meets every web change at once.
B. At the next upstream batch worth merging, one two-parent merge (its own task). Drop the web-only files (crates/orb-web, docs/web.md, scripts/build-web.sh, .github/workflows/pages.yml and the counter); keep the web parts inside shared files, which are under cfg(target_arch = "wasm32") and are never built for Windows. Later merges stay simple. TASK-254's and TASK-255's ports conflict once in main.rs and shortcuts.rs, resolved to the fork's side.
C. As B, but also cut the wasm32 parts out of the shared files: cleanest code, and every later merge conflicts wherever upstream touches them.

Recommendation: B when upstream next has a desktop change worth merging; A until then (as on 2026-11-29). This is choice 14 in docs/accessibility_plan.md Part 2.2, where the user answers it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The user's choice (A, B, C or another) and its date are in the final summary and in docs/accessibility_plan.md Part 1.1, and choice 14 is removed from Part 2.2
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The user's answer of 2026-11-30: 'The only important thing for us is a functioning windows version. Web version doesn't matter.' The user does not choose between A, B and C, so the recommendation stands: A until upstream has a desktop change worth merging (port by hand, as TASK-254 and TASK-255 did), then B (one two-parent merge, its own task, the web-only files dropped, the wasm32 parts of shared files kept and never built). Recorded in docs/accessibility_plan.md Part 1.1; choice 14 removed from Part 2.2.
<!-- SECTION:FINAL_SUMMARY:END -->
