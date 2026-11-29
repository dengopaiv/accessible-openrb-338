---
id: TASK-258
title: >-
  Accessibility docs agree with the backlog after the passes of 2026-11-28; the
  real window measured again
status: Done
assignee: []
created_date: '2026-11-29T10:06:00Z'
updated_date: '2026-11-29T10:07:00Z'
labels:
  - docs
milestone: m-7
dependencies: []
references:
  - docs/accessibility.md
  - docs/accessibility_plan.md
  - README.md
priority: medium
type: docs
ordinal: 268500
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: after the NVDA passes of 2026-11-28 and the fixes TASK-247 to TASK-251, docs/accessibility.md, docs/accessibility_plan.md and the README's accessibility section had fallen behind the backlog: TASK-250 was still listed as an open fault (twice in accessibility.md 3.6, once as built), TASK-201's item 25 and TASK-249's File > New half as waiting though heard, TASK-247 in round 2 instead of round 6, TASK-227 as open in the milestone paragraph, item 40 missing from the waiting table, and the README said the menu and ASIO faults were still to fix. The real-window count (tools/uia_tree.ps1) had not been repeated since 2026-11-07 (the plan's Part 2.4). The study of upstream's commits after f83c54f (TASK-254, TASK-255) had to be recorded, with a choice for the user (TASK-257).

What: the three documents brought up to date with the backlog; the real window measured again on 2026-11-29 with the mode off and on and under OpenGL; the checks of TASK-254 and TASK-255 as checklist items 41 and 42 and TASK-244 criteria 13 and 14; round 7 in the plan's Part 1.2; choice 14 in Part 2.2; the upstream study in Part 4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No part of accessibility.md, the plan or the README calls a built task an open fault, or a heard item waiting; the plan's open-task list matches backlog task list -m m-7
- [x] #2 The real-window counts of 2026-11-29 (mode off and on, wgpu and OpenGL) are in accessibility.md 1.1 and 6.3 and the plan's 1.3, and the gap in Part 2.4 is removed
- [x] #3 Checklist items 41 and 42 have steps that work without the backlog; the waiting table lists items 26 to 42 that wait; TASK-244 has the matching criteria
- [x] #4 The upstream study (what was ported, what is already in, what is not taken) is in the plan's Part 4, and choice 14 in Part 2.2 with the options and a recommendation
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Compare docs/accessibility.md, docs/accessibility_plan.md and the README's accessibility section with the backlog (task list -m m-7) and the checklist marks.
2. Measure the real window again with tools/uia_tree.ps1, mode off and on, and under ORB_RENDERER=glow.
3. Fix the stale states, move TASK-247 to round 6, add round 7, items 40 to 42 in the waiting table, items 41 and 42 in Part 3, choice 14, the upstream study in Part 4; TASK-244 criteria 13 and 14; TASK-257 for the choice.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: task-254-glow-fallback (its own commit).

Measured 2026-11-29 (release build of this branch, --demo --size 624x510): -ScreenReader on: 595 elements, 200 focusable, all named (384 DataItem, 88 Slider, 64 Button, 23 CheckBox, 14 Spinner, 9 Group, 9 RadioButton, 2 DataGrid, Menu, Pane); the same under ORB_RENDERER=glow line for line; -ScreenReader off: 200 elements (86 Slider, 64 Button, 23 CheckBox, 14 Spinner, 9 RadioButton, 2 Text "Edit step 1", Menu, Pane), 196 focusable, all named. 2026-11-07: 593/198 on, 198/194 off, 62 Buttons. A first draft named the two new buttons as the 303s' Clear pattern buttons; that name exists since 8df3684 (2026-11-05), so the docs say only "buttons that came with the merges".

Fixed: accessibility.md 1.2 (TASK-250 no longer a fault; rows for items 41 and 42), 3.6's duplicated "Menu items that are off", 3.9's exceptions (TASK-249, TASK-251; TASK-254 and TASK-255 are upstream's), 3.10's NVDA items, 6.3's output; the plan's state, milestone paragraph (TASK-227 is Done; TASK-253, TASK-257 open), TASK-247 moved to round 6, TASK-201 and TASK-249 rows, TASK-251 row, round 7, 1.3, the waiting table (40 to 42), the bookkeeping line, 2.3, 2.4, Part 3's intro and items 41 and 42, choice 14, Part 4's upstream study; README's status paragraph (the menu and ASIO faults are built).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
docs/accessibility.md, docs/accessibility_plan.md and the README's accessibility section agree with the backlog again: no built task is listed as an open fault, the heard items are marked heard, the open tasks match task list -m m-7. The real window was measured again on 2026-11-29 (mode on 595 elements and 200 stops, mode off 200 and 196, all named; the same under OpenGL). The two upstream ports are round 7 with checklist items 41 and 42 (TASK-244 criteria 13 and 14), the upstream study is in Part 4, and how later upstream work comes in is choice 14 (TASK-257).
<!-- SECTION:FINAL_SUMMARY:END -->
