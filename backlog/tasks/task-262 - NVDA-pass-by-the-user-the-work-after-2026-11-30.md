---
id: TASK-262
title: 'NVDA pass by the user: the work after 2026-11-30'
status: To Do
assignee:
  - '@dengopaiv'
created_date: '2026-11-30T17:22:00Z'
updated_date: '2026-11-30T17:46:00Z'
labels:
  - ui
  - tests
milestone: m-7
dependencies:
  - TASK-261
references:
  - docs/accessibility_todo.md
priority: medium
type: task
ordinal: 274000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: TASK-197 (the first NVDA pass) and TASK-244 (the second, closed 2026-11-30 with item 40) are Done. Agents cannot hear NVDA, so each task that adds or changes screen reader behavior after 2026-11-30 verifies by machine (the AccessKit tree, the a11y tests) and adds here, as one acceptance criterion, what only listening with NVDA can confirm. The steps of each check are a numbered item of docs/accessibility_todo.md, section 1 (the next new item is 45).

How: the user runs OpenRB-338 with NVDA in screen reader mode, goes through the items, and pastes the results in the chat; an item heard working moves to docs/accessibility_done.md, section 5, and a fault becomes a bug task in m-7 with its own new item.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Item 45 (TASK-261, the MIDI input), heard with NVDA: Options > MIDI reads as Audio Output (Port, Channel, Keyboard mode named with the hint; Remote MIDI Control a check box; one announcement per change; Escape keeps the focus on the box); a knob moved by MIDI is said once with its name and value about 0.3 s after the moves stop, also while the song plays, two knobs in the order moved; an unplugged controller is said once and is not taken back by itself (docs/accessibility_todo.md item 45)
<!-- AC:END -->
