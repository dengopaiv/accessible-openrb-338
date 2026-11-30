# Screen reader accessibility: the plan

The plan of milestone m-7 is in three documents. On 2026-11-30, at the user's wish, what is
done and what is to do were written apart:

- **[accessibility_todo.md](accessibility_todo.md): what is to do.** The checks to hear with
  NVDA, each with its steps; the choices the agents made that the user has not confirmed; the
  known gaps with no task; the open tasks. This is the one to work from.
- **[accessibility_done.md](accessibility_done.md): what is done.** The decisions, the work
  round by round, what was measured, the faults heard and how they were fixed, and the
  checklist items heard working, with their steps; the risks and the upstream merges.
- **This document:** the milestone, the ground rules every task follows, the plan's ids
  (A11Y-0 to A11Y-14, which the code's comments and docs/ui_spec.md cite), and how the work is
  run.

What the program does, part by part, and the analysis behind the plan are in
[accessibility.md](accessibility.md). The behavior in detail is in docs/ui_spec.md section 20.
The guide for users is the README's "Using OpenRB-338 with a screen reader". The backlog is the
source of truth for each task's status (`backlog task list -m m-7 --plain`).

The checklist items keep their numbers across the two documents: an item waiting is in
accessibility_todo.md, and when it is heard working it moves to accessibility_done.md under the
same number. The next new item is 45. Before 2026-11-30 this document held everything, in
four parts (Part 1 done, Part 2 to do, Part 3 the checklist, Part 4 reference); older task notes
cite those parts (`git show c143faa:docs/accessibility_plan.md`).

## The milestone

**m-7: screen reader accessibility (NVDA first).** A blind musician can use OpenRB-338 with NVDA
on Windows, everything the panel does: play and stop, set every knob, fader and switch, choose
patterns, program the 303s and the drum machines and read their patterns back, record in song
mode, open, save and export songs, choose mods, and read every message and window. All of it
from the keyboard, with speech that says what each control is, what its value is and what a key
just did, and stays quiet while the music plays unless asked.

**Scope.** The desktop UI (`crates/orb-ui`), on Windows with NVDA first. The same
accessibility tree serves Narrator and JAWS (UI Automation), VoiceOver (macOS) and Orca (Linux)
through AccessKit, but only NVDA on Windows is tested, and the fork is built for Windows only
(the user, 2026-11-07; for good, 2026-11-30).

Not in scope:
- the engine: no change at all, so the rendered audio stays byte for byte the original's;
- the `orb` command line tool, which already works with a screen reader;
- MIDI was out of scope at first; orb-player's MIDI layer was kept for a port later (the user,
  2026-11-27). On 2026-11-30 the user asked for the port: TASK-261, in m-7. Its Sync to MIDI
  Clock may touch the engine's tempo, but only while synced: a render stays byte for byte;
- any web version: the fork is a local editor only (the user, 2026-11-05, TASK-198).

**Done when** every task of m-7 is Done. TASK-244, the user's NVDA pass, closed with item 40
on 2026-11-30, and item 44 (TASK-260's) waits to be heard. Two tasks were added the same day:
TASK-261, a MIDI input port (the user: "If possible, then a midi input should be made yes"),
and TASK-262, the user's next NVDA pass. TASK-199 and TASK-206 (macOS and Linux) were archived on
2026-11-30 (the user: "Mac and Linux version will not be developed by me, if anyone needs it,
they can do it by themselves").

## Ground rules of every task of the milestone

- With screen reader mode off, the app behaves exactly as upstream, key for key, except where
  the user decided otherwise:
  - the panel's keys wait while a menu is in use (TASK-202);
  - every start writes a run log (TASK-214);
  - Windows prefers DirectX 12 before Vulkan (TASK-217);
  - the numpad's keys have the original's meaning in every mode (TASK-225), while the main
    keyboard's keys do not change;
  - a bug fix that applies with the mode off too (TASK-251): on ASIO at System default the
    drivers are tried in turn, a driver that does not open gets its own message (its name, the
    reason, what was done), and after a fallback the Driver and Device boxes read what is in
    use;
  - the keyboard mode (Program Synth / Select Patterns, one setting for the computer keys and
    MIDI) starts in Select Patterns, the original's default, and is saved between starts
    (TASK-261, the user's decision of 2026-11-30; upstream starts in Program Synth every time).
    The tests that assume Program Synth at the start (keyboard.rs among them) set it.

  The existing tests of `crates/orb-ui/tests` (keyboard.rs in particular) pass unchanged, but
  for the keyboard mode they start in (above).
- Every accessible action goes through the same call as the mouse or the original's key:
  - on the panel, the `model::Panel` methods (`press`, `arrow`, `set_knob`, `set_fader`,
    `set_switch`, `select_instrument`, `set_step808`, `set_step909`, `tap_303`, `tap_drum`),
    reached through upstream's `controller.rs`;
  - in the pattern editor windows, the windows' own acts (`App::editor_act`,
    `App::drum_editor_act`, then `App::write_pattern`).

  So the events the engine hears, recording in song mode included, are the same.
- The accessible layer lives in `crates/orb-ui/src/a11y/`, plus
  `crates/orb-ui/src/mod_chooser.rs` and small hooks in `controller.rs`, `app.rs`, `menu.rs`,
  `audio_window.rs` and the editors' files.
- Nothing is announced by itself during playback: not the position, the meters, the LEDs, the
  running lights, or a pattern change by the song. What the user does is confirmed, and
  nothing is said twice.
- A setting that makes something move along (Step Editor Follows Playback) moves it silently.
  Up and Down move a list, and Left and Right do nothing where there is nothing beside it.
- Each task adds headless tests of the accessibility tree for what it builds. It updates
  docs/ui_spec.md and Help > Keyboard Shortcuts (`crates/orb-ui/src/key_help.rs`) for what it
  changes, and a line in CHANGELOG.md's next section. It also updates
  accessibility_done.md (its row in the rounds of section 2), accessibility_todo.md (its check
  by ear, with the steps, as a new checklist item) and the state mark of its part in
  docs/accessibility.md.
- A check that needs NVDA by ear is not done by the agent. The task narrows it to what the
  tests show, and the by-ear part goes to the user's open pass task (a new one, since TASK-244
  is Done) and to accessibility_todo.md, section 1. When the user hears it working, the item moves to
  accessibility_done.md, section 5, under the same number.
- Lines of Rust are at most 100 columns, and `cargo clippy --all-targets -- -D warnings` is
  clean.

## How the plan became tasks

The plan was written in this document on 2026-11-05 as decisions (A11Y-D1 to D6) and work (A11Y-0 to
A11Y-14). It was then created in the backlog with the CLI (1.55.3) as it stood (commit
2611c80): milestone m-7, the decisions as Done spikes, and the work as tasks with ordinals from
200000. Since then the backlog is the source of truth. The plan ids remain only as names
(docs/ui_spec.md section 20 refers to them):

- Decisions: A11Y-D1 = TASK-177, A11Y-D2 = TASK-178, A11Y-D3 = TASK-179, A11Y-D4 = TASK-180,
  A11Y-D5 = TASK-181, A11Y-D6 = TASK-182.
- Work: A11Y-0 = TASK-183, A11Y-11 = TASK-184, A11Y-1 = TASK-185, A11Y-2 = TASK-186,
  A11Y-3 = TASK-187, A11Y-4 = TASK-188, A11Y-5 = TASK-189, A11Y-6 = TASK-190,
  A11Y-7 = TASK-191, A11Y-14 = TASK-192, A11Y-8 = TASK-193, A11Y-9 = TASK-194,
  A11Y-10 = TASK-195, A11Y-12 = TASK-196, A11Y-13 = TASK-197.

The full text each task was created with (its why, what, references and acceptance criteria) is
in the backlog task, and in this document's history (`git show
3e2f7d2:docs/accessibility_plan.md`).

On Windows, a script that passes multi-line text to the CLI must run `node .../backlog.md/cli.js`
directly. Through npm's `backlog.cmd` shim, cmd.exe cuts an argument at its first newline and
drops the rest of the command line.

## How the work is run

The user's rules (AGENTS.md, "This fork"):
- one agent at a time;
- each task's branch is reviewed by agent-reviewer before it is merged;
- a reviewed branch is merged as one commit, the full tests and the corpus compare run on
  main, and main is pushed to the fork;
- no release is made until the user asks.
