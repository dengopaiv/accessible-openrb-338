# AGENTS.md: the OpenRB-338 repository

OpenRB-338 (the command line tool is `orb`, the crates are `orb-*`, the environment variables
`ORB_*`; the GitHub repository is `OpenRB-338`, renamed from `openrb-338` on 2026-11-12, and the local checkout folder is `openrb-338`) is a
reimplementation in Rust of the audio engine of Propellerhead ReBirth RB-338 2.01. It renders an `.rbs` song, optionally with an `.rbm` mod, to audio. The rendered audio must match the original's "Export Loop as Audio File" output sample for sample, within a tolerance set by a `Decide:` task. A UI with a similar look and feel comes after the engine; it does not have to match the original exactly. MIDI is in scope in milestone m-7 (decided 2026-11-13; `docs/midi.md`, `docs/standard_midi_mapping.md`); ReWire is out of scope for now. Upstream's VST3 plugin is not part of the fork (removed by task-231).

The original program (`Rebirth.exe`, `ReBirth.dll`) is not in git: it is copyrighted, so it lives only on the user's machine, in their ReBirth installation, and in the test machine's setup. The user's local IDA databases of it (`Rebirth.exe.i64`, `ReBirth.dll.i64`) are not part of the repository either; agents open a copy through the idalib MCP tools (IDA needs no exe or dll next to the `.i64`). OpenRB-338 needs the program only for the reverse engineering; the tests take the same files from the CD image (`ORB_CD_ISO`, orb-testkit) and skip when it is not set. What is known about the engine is in `docs/initial_investigation.md`, and the official song format is in `docs/RBS42.txt`.

Planning, progress and decisions live in `backlog/` (Backlog.md). The shared agent brief covers the worktree, IDA, the Windows test machine and its permits, testing and rebasing. It is the backlog doc `agent-brief`: run `backlog doc view doc-001 --plain`, or read its file under `backlog/docs/`.

## This fork (accessible-openrb-338)

This checkout is a fork. What this section says takes precedence over the rest of this file
where they differ; the rest describes upstream's setup and stays as upstream has it, so that
rebasing on upstream stays simple.

- **Remotes.** `origin` is the fork, github.com/dengopaiv/accessible-openrb-338 (public). Upstream
  is github.com/pingw33n/openrb-338; fetch it by URL or add it as the remote `upstream`. Where
  the rules below say "push main to origin", that is the fork. Nothing is pushed to upstream.
- **The user.** In this fork the user is `@dengopaiv`: decisions of work done here (milestone
  m-7 and later) are assigned to `@dengopaiv`. Upstream's tasks and decisions keep `@pingw33n`.
- **A local editor, nothing more.** The user's rule (2026-11-05, TASK-198): "The program will
  never have a web version. We only need a local editor. Nothing too complex. If necessary,
  we'll gut the upstream to keep only what we need and what is local." So: no web version
  (upstream's milestone m-6 and its tasks TASK-169 to TASK-175 are archived here); nothing
  that needs a server, a hosted page or a network service (the user, 2026-11-06: "nothing that
  will want to go online needs to be built"; upstream's links that open the browser in About,
  Mods > Info and File > Info stay as they are, the user's choice of the same day, because they
  act only when the user activates them); and an upstream part the fork does
  not need may be removed when it gets in the way, each removal its own task, decided by the
  user, with the reason in its description.
- **The queue.** m-7 (screen reader accessibility) is the fork's first open milestone. Upstream
  work merged in later does not go ahead of it unless the user says so.
- **The fork's purpose.** Screen reader accessibility of the desktop UI, NVDA on Windows first.
  `docs/accessibility.md` says what screen reader mode does, part by part, each marked as heard
  with NVDA, tested only, to do or not built, with the measurements, egui's accessibility API,
  how to measure, and the history (the state before the work, the options weighed).
  The plan of milestone m-7 is in three documents (split on 2026-11-30, the user's wish):
  `docs/accessibility_todo.md`, what is to do (the user's checks by ear with their steps, the
  choices waiting for the user, the known gaps, the open tasks; the user works from it);
  `docs/accessibility_done.md`, what is done (the decisions, the work round by round, the
  measurements, the faults heard and fixed, the checklist items heard); and
  `docs/accessibility_plan.md`, the milestone, the ground rules and the plan's ids. A task that
  adds or changes screen reader behavior updates accessibility.md, its row in the done file
  and its check in the to-do file. With screen reader mode off, the app must behave exactly as
  upstream, except where the user decided otherwise (listed in docs/accessibility_plan.md,
  "Ground rules").
- **The third-party collections.** Upstream's public mod and song collections
  (github.com/pingw33n/rb-mods, github.com/pingw33n/rb-songs) are cloned next to this checkout,
  never into it (the user's decision, 2026-11-05: 1.1 GB of third-party files with no stated
  license): `C:\GIT\music\rb-collections\rb-mods\mods` (326 recrypted mods) and
  `C:\GIT\music\rb-collections\rb-songs\songs`. Point `ORB_THIRDPARTY_MODS_DIR` and
  `ORB_THIRDPARTY_SONGS_DIR` at them for the gated tests (docs/rbm.md section 11.5, the run of
  2026-11-05).
- **Windows.** The development machine is Windows 11. `tools/uia_tree.ps1` shows what a screen
  reader can see of the window (docs/accessibility.md section 6.3).
- **Windows only, for now.** The user, 2026-11-07: "We will not have a linux, mac or currently
  at least anything other than windows. But make sure the zip is in the dist." The fork builds,
  tests and ships `x86_64-pc-windows-msvc` only (`scripts/package.sh x86_64-pc-windows-msvc`,
  the zip moved to the top of `dist\`); the other five targets, Docker and cargo-xwin are not
  used. A release is that one zip, portable (upstream's `OpenRB-338.portable` marker: settings in
  `OpenRB-338.toml` and logs in `logs\` beside the program, folders inside it stored relative;
  the fork's older `portable.txt` still works), and no installer (the user, 2026-11-09,
  task-222); the steps are in docs/building.md, "The portable Windows zip and the fork's releases"; each release first gets
  its section in `CHANGELOG.md`, in plain language, which the zip carries (task-228).
  Upstream's CI, release workflow and docs for all six targets stay as they are until a task,
  decided by the user, removes them. TASK-199 and TASK-206 (macOS and Linux) were archived
  on 2026-11-30 (the user: "Mac and Linux version will not be developed by me, if anyone
  needs it, they can do it by themselves."). A Windows start that fails: docs/building.md, the run log and the debug kit
  (task-214, task-215, task-219).
- **Upstream PR #6.** The user, 2026-11-10: the beat cookbook is taken (docs/beats.md and
  examples/, TASK-226), orb-mcp is not. The fork is for a person making music; AI is welcome for
  building the tools, not for making the music, so nothing that lets an AI write songs belongs
  here. A later upstream merge of PR #6 drops orb-mcp, docs/mcp.md, `.mcp.json` and the PR's
  scripts, and renumbers the incoming task-176 and task-177, whose ids the fork already uses.
- **Upstream's backlog after task-175.** The user, 2026-11-18 (task-229): upstream's own tasks
  from task-176 on, and its milestones from m-7 on, are not brought into this backlog; the two
  numberings collide (the fork's task-176 and up and its m-7 are its own). An upstream merge
  drops their files (task-230 did for task-176..task-249 and upstream's m-7). So a task number
  from 176 up, or m-7 and up, in upstream's docs, code comments and commit messages means
  upstream's task (github.com/pingw33n/openrb-338, `backlog/`), not the fork's. Upstream's edits
  to the tasks both share (below 176) come in as usual.
- **Not taken from upstream (task-229).** The GitHub Pages landing page (`site/`, its workflow
  and tools; nothing that goes online) was removed in the merge, task-230. Upstream's plugin
  (the VST3 and CLAP plugin crate and its packaging) was removed by task-231, and the code
  orb-ui, orb-player and orb-engine shared with it by task-241 (the user's decision of
  2026-11-27: the embedding seam, Output Routing, note mode, Gate Pattern Mode, the note clock,
  the per-device outputs and the host events). orb-player's MIDI layer (`midi.rs`) stays, the
  user's choice, for a MIDI input port of the app later. An upstream merge that touches that
  code conflicts; drop upstream's side of it.

## Where things are

**Backlog access.** Tasks, documents and milestones live in `backlog/` and are read and changed only through Backlog.md:
- its MCP tools (the `backlog` MCP server) when they are loaded in the session;
- otherwise the `backlog` CLI, which truncates long documents in `doc view` and breaks on shell quoting.

**Useful commands.**

| Command | Shows |
|---|---|
| `backlog task list --ready --sort ordinal --plain` | The queue |
| `backlog task list -l decision -a @pingw33n --plain` | The pending decisions |
| `backlog milestone list --plain` | The plan |

**Backlog conventions.**
- A decision is a task labeled `decision` and titled `Decide: <title>`.
- What runs is the supervisor's agents. `In Progress` is never committed: a task goes from `To Do` to `Done` in its one commit.
- A milestone's title starts with its id (`m-1: ...`), because the web UI shows titles only.

**Milestones.**
- `m-0`: deterministic reference renders from the original, and the tools around them.
- `m-1`: the Rust engine and the `orb` CLI (`.rbs` to FLAC, Ogg or WAV).
- `m-2`: RBM mods.
- `m-3`: the desktop UI (egui, scalable SVG panel): play and edit songs live.

**Knowledge documents.** These are files edited like source: `docs/*.md`.
- `docs/initial_investigation.md` is the engine survey; its [C] items are confirmed and its [G] items are guessed.
- `docs/RBS42.txt` is the file format.
- Later tasks add `test_machine.md`, `song_load.md`, `export_state.md` and `rbm.md`.
- `docs/accessibility.md`, `docs/accessibility_todo.md`, `docs/accessibility_done.md` and
  `docs/accessibility_plan.md` are the fork's screen reader work (section "This fork").
- `docs/beats.md` is the beat cookbook, how to write a song with `tools/rbs.py` and hear it
  (by gaolivaresm, upstream PR #6); `examples/` holds the song it builds on.
- `docs/original_bugs.md` lists the defects of the original (what, addresses, trigger, effect, corpus songs, orb's model, [C]/[G]). A newly found defect of the original goes into `docs/original_bugs.md` as well as its home document.
- A new fact about the original goes into the document it belongs to, with addresses, in the same commit as the work.

**Assignees.**
- `@pingw33n` is the user and owns every decision.
- `@supervisor` is the orchestrator.
- The agent types, defined in `.claude/agents/`, are `@agent-complex` (opus), `@agent-worker` (sonnet) and `@agent-chore` (haiku). An agent writes its branch name in the task's notes.
- `agent-reviewer` (haiku, read-only) reviews branches and is never an assignee.

## Backlog rules

- **How the backlog is changed.** Only through Backlog.md's MCP tools or its CLI; never edit a file under `backlog/` by hand. Read `backlog instructions task-execution` before starting a task and `backlog instructions task-finalization` before finishing one. A multi-line text goes in with a real newline, never a literal `\n`.
- **Who is spawned on what.** The supervisor starts an agent only for a task assigned to an agent type. It assigns freely among unassigned tasks and tasks assigned to an agent type:
  - to `@agent-complex`: reverse engineering, the engine's DSP, sequencer and numerics, the offline DLL host, and experiments that need judgment;
  - to `@agent-worker`: bounded work such as the Python tools, file-format crates, the CLI, sample loading, test songs, corpus capture and docs;
  - to `@agent-chore`: mechanical work whose text or script is already written.

  A task assigned to `@pingw33n` is the user's: never change, reassign or spawn it unless the user asks.
- **Which task next.** Only tasks in a milestone count: the lowest open milestone first, then priority and ordinal. A task in no milestone is tracking or an idea.
- **Starting.**
  - The supervisor spawns the agent on the task as it is (`To Do`); there is no status change and no commit on main.
  - The agent works in its worktree with the `backlog` CLI there, because the MCP tools write to the main checkout.
  - The agent adds its branch name with `--append-notes`, researches, then records its plan with `--plan` before changing code.
  - Every agent is spawned in the background: the supervisor never blocks on one, keeps working the queue, and picks each agent up when its report arrives.
- **Working.** `--append-notes` holds, written as the work goes:
  - the evidence (addresses, functions, scripts run);
  - the numbers before and after;
  - the failed hypotheses;
  - the commands that reproduce a result.
- **Finishing.**
  - Verify each acceptance criterion with evidence and mark it with `--check-ac`.
  - Write `--final-summary` with the outcome, the branch and commits, the numbers and the tests run.
  - Then set `-s Done`, in the same commit as the work.
  - One commit per task. The branch holds a single commit, and review fixes amend it. It lands on main as that one commit (`git merge --squash`, or a fast-forward of the rebased commit), with the supervisor's merge comment in it. There are no separate start, merge or comment commits, and there is no Review status.
- **Review and merge.**
  1. The supervisor spawns the reviewer agent on the branch. The reviewer checks each acceptance criterion against the evidence and the standing rules, then returns a verdict (merge / send back) naming the specific defects, each with file:line.
  2. A task is merged only after a `merge` verdict, and only then does the supervisor run the tests and merge.
  3. On a `send back` verdict, the supervisor resumes the task agent's existing session (by its session id) with the defects. The agent records the review round in the task's notes and amends its one commit on the same branch; the supervisor never spawns a fresh task agent for a review round.
  4. Re-review resumes the same reviewer session (by its session id). Only the first review of a task spawns the reviewer fresh.

  Every task gets this reviewer pass before it is merged; the supervisor does not self-review and merge.
- **What you learn goes where it belongs.**
  - A fact about the original goes into `docs/`.
  - Follow-up work becomes a new task with labels, milestone, `--dep` and a description a future agent can act on alone.
  - A decision the task does not settle becomes a `Decide:` task (`--type spike -l decision,<area> -a @pingw33n`), with the context, the options and the recommendation in its description. Your task depends on it; do not make the decision yourself.
  - When the user decides, the `Decide` task gets a final summary with the outcome and the date, and `-s Done`.
  - Nothing is reported only in chat: your final chat message is the task id plus what the supervisor must do.
- **How a task is written.** It must be doable by an agent without this conversation. It contains:
  - why it exists, and the context not recoverable from the code;
  - testable acceptance criteria;
  - `--ref`;
  - labels, from: `re`, `engine`, `player`, `cli`, `tools`, `tests`, `testmachine`, `rbm`, `ui`, `docs`, `decision`;
  - a type (`bug`, `feature`, `enhancement`, `task`, `chore`, `docs`, `spike`);
  - a priority, a milestone and its dependencies.

  `--ordinal` is the queue order. `Draft` holds ideas.
- **Task ownership.** While a task is assigned to an agent, only that agent edits its file. The supervisor adds the merge comment in the task's squashed commit, pushes main to `origin` (github.com/pingw33n/OpenRB-338, public; renamed from `rb` on 2026-10-29 and from `openrb-338` on 2026-11-12) after each merge, and runs `backlog doctor` after the push. Agents never push.
- **Standing rules.**
  - Never save or modify the user's IDA databases, and never edit a committed reference render by hand. Never commit an IDA database or its working files, and no test or tool may need the original's exe or dll: use `ORB_CD_ISO` and skip with a message when it is not set.
  - Facts about the original carry addresses and are checked against the disassembly, not only Hex-Rays.
  - Engine code computes in f64, rounds to f32 exactly where the original stores a float, uses no FMA, and keeps the original's operand order.
  - An engine change is checked against the reference corpus.
  - Spell "color" the American way.
  - Lines of Rust are at most 100 columns, enforced by nightly rustfmt (`rustfmt.toml`). Long string literals are split by hand (`\` continuation or `concat!`); rustfmt does not wrap them.

## Commit messages

Subject: `<area>: <what>`, at most 72 characters. The area is one of `engine`, `player`, `cli`, `ui`, `tools`, `tests`, `docs` or `backlog`; `player` is the real-time player and audio output (`orb-player`), `ui` the desktop UI (`orb-ui`, `orb-ui-art`), `tools` the Python tools and scripts. A change to several areas names them comma-separated, without spaces, the main one first: `player,cli,ui: <what>` (`scripts/changelog.sh` lists it under the first).

**Which areas the subject names.** Name the areas of the change itself, not every area it touches. Most commits also update docs (a knowledge document, the task's notes, a comment), and that does not make them `docs` commits: leave `docs` out unless the docs change is a main part of the commit (`engine: ...`, not `engine,docs: ...`, for an engine fix that also updates `docs/`). Likewise leave out `tests` when the tests only cover the change. A commit that changes only documentation (`docs/`, `README.md`, `AGENTS.md`, doc comments or text in scripts) is `docs: <what>`. A commit that changes only `backlog/` is `backlog: <what>`.

**No `#<number>` in a subject or body** unless it names a GitHub issue or pull request: GitHub links every `#N` in a pushed commit to issue or PR N. Write `303 1` or `the first 303`, `AC 1` or `criterion 1`, `step 3`, not `303 #1` or `AC #1`.

Body, in this order:
1. **Change**: what and where.
2. **Result**: the numbers before and after, what works now, and the corpus result for an engine change.
3. **Testing**: `cargo test N pass`, the corpus comparison, the tool run, or none.
4. `Task: task-NNN`, plus `Decision: task-NNN` when a decision was applied.
5. The attribution line the harness gives.

Everything else goes into the task's notes or a knowledge document.

## Build and test

The Rust workspace is at the repository root (`crates/rbs`, `crates/rbm`, `crates/orb-engine`, `crates/orb-cli`, whose binary is `orb`, `orb-player`, `orb-ui`, `orb-ui-art`, and `orb-testkit`; `rbs` and `rbm` keep their names because they are ReBirth's file formats). The toolchain is pinned in `rust-toolchain.toml`.

- Build: `cargo build --release`
- Test: `cargo test`. It builds with `[profile.test]` of the workspace `Cargo.toml`: opt-level 3 with debug assertions and overflow checks kept (inherited from dev; `debug = "line-tables-only"`), for the workspace crates, the test binaries and the dependencies, so the corpus tests run their full workloads (the 41-minute shipped songs, all 164 export_equal entries, 400 merge cases; whole workspace about 1.5 minutes on this Mac, a clean build 3 minutes, against 4.5 and 7.5 minutes unoptimized, docs/building.md) and `cargo test --release` is only for the timing measurements marked `--ignored`. Nothing in a test branches on `debug_assertions`; there is no reduced workload. Tests that run `tools/*.py` find Python 3 through `tests/common/python.rs`: `ORB_PYTHON` (a program path, or a command split on whitespace such as `py -3`) if set, else `python3`, `python` or `py -3` on PATH; none is a failure naming `ORB_PYTHON`, not a skip.
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format: `cargo +nightly fmt --all`; check: `cargo +nightly fmt --all --check`. `rustfmt.toml` uses unstable options (the 100-column limit, comment wrapping), so formatting needs nightly rustfmt. CI pins `nightly-2026-10-18` (`rustup toolchain install nightly-2026-10-18 --profile minimal --component rustfmt`, then `cargo +nightly-2026-10-18 fmt --all --check`); any recent nightly with rustfmt gives the same result locally. Plain `cargo fmt` (stable) still formats, but does not enforce the limit and warns about the unstable options. Only formatting uses nightly; the build and clippy use the pinned stable toolchain.
- Packages: `scripts/package.sh TARGET` builds `orb` and `OpenRB-338` for one of the six targets (x86_64/aarch64 for `unknown-linux-gnu`, `pc-windows-msvc`, `apple-darwin`) into `dist/<target>/` as `.tar.gz` (`.zip` on Windows); `scripts/build-all.sh` does all the targets this machine can build and lists the skipped ones. Linux targets need a running Docker off Linux, Windows targets need `cargo-xwin` off Windows. CI: `.github/workflows/ci.yml` (nightly fmt, clippy, tests on Linux, Windows and macOS) and `release.yml` (the six packages on native runners, on a `v*` tag or by hand). No signing (the macOS app is ad-hoc signed only). `scripts/package-dmg.sh` TARGET makes `dist/<target>/OpenRB-338-<YYYY.MMDD.HHMM>-<target>.dmg`, one single-architecture image per macOS target (package names carry the UTC build time, not the Cargo version; docs/building.md) (`scripts/macos-dev-app.sh` wraps the dev build into `target/OpenRB-338.app`). docs/building.md has the tools to install, the limits and the environment (`SOURCE_DATE_EPOCH`, `ORB_BUILD_BRANCH`) and the table of every `ORB_*` variable (the old `RB_*` names are gone, with no alias).
- Run: `cargo run --release -p orb-cli -- <args>`
- Golden test: `cargo test -p orb-engine --test corpus_golden` renders every corpus entry (diag, app at its fitted N, shipped) and prints each failing song's first difference. Plain `cargo test` runs it with the shipped songs too (about 2 s).
- Mods: orb loads only recrypted mods (`orb mod recrypt --rb20ful RB20FUL.DAT IN.rbm -o OUT.rbm`, the one command that reads `RB20FUL.DAT`; docs/rbm.md 12.4). `render`, `compare`, `play` and the mod tests take a folder of recrypted mods (`--mod-dir` / `ORB_MOD_DIR`) and no `--rb20ful`.
- The built-in kit: orb embeds the standard mod `assets/Standard.rbm` ("Standard ReBirth",
  the 46 drum samples of ReBirth.dll and the panel of the CD's Rebirth.exe; assets/README.md),
  so `render`, `compare`, `play` and OpenRB-338 (the UI) need no kit option, variable or file
  (`--standard-mod` and the old standard-mod variable are gone). `orb mod pack-standard --rebirth-dll
  PATH/ReBirth.dll --rebirth-exe CD-Rebirth.exe -o assets/Standard.rbm` rebuilds it byte for
  byte (the one command that reads ReBirth.dll and Rebirth.exe; `--iso` reads them from the CD
  image, and the gated test takes them from it; docs/rbm.md 13).
- External test inputs: the tests read exactly three variables (the three below), and every test that needs one
  skips with a message when it is not set (CI sets none). `ORB_CD_ISO` is the ReBirth 2.01 CD
  image: the crate `orb-testkit` takes from it, once per test process, the DAT, `ReBirth.dll`,
  `Rebirth.exe` and the four shipped mods (each checked against its pinned SHA-256) and the four
  mods recrypted (pinned too), so no test needs the original's files, `RB20FUL.DAT` or a mod folder.
  `ORB_THIRDPARTY_MODS_DIR` is the user's folder of RECRYPTED third-party mods and
  `ORB_THIRDPARTY_SONGS_DIR` the user's folder of songs, both read in place (docs/rbm.md 11):
  `cargo test -p orb-cli --test thirdparty -- --nocapture`. The mods test checks the
  folder against the committed hash manifest `tests/refs/thirdparty_mods.json` and fails on a
  `.rbm` the manifest does not list, so regenerate it when the collection changes with
  `tools/thirdparty_mods_manifest.py --orig MODS.ORIG --mods MODS --dat RB20FUL.DAT` (it first
  recrypts the originals with the current orb and requires them to equal MODS byte for byte; the
  originals and the DAT are arguments, not variables). To re-verify the recryptor on the real
  collection, run `tools/thirdparty_mods_manifest.py --check --orig MODS.ORIG --dat RB20FUL.DAT`
  (recrypts the originals and compares with the manifest; exit 1 on a difference). The songs
  test walks the songs folder recursively and requires each song's `orb render` to hash as
  rbhost's render in `tests/refs/thirdparty_songs.json`, failing on a song file it does not list;
  regenerate it on the test machine with `tools/rbhost/thirdparty_songs.py --songs SONGS --mods
  MODS --rb20ful RB20FUL.DAT` (batched and resumable; docs/rbm.md 11.5). Not test
  inputs: `ORB_LIVE_OUT` (orb-player's live_messages: an output folder), `RBM_TEST_DAT` /
  `RBM_TEST_MODS` (set by a cargo test for its child process only, `tools/rbm_test.py`).
- Song metadata: `orb info SONG.rbs [--mod-dir DIR] [--json]` prints the facts File > Info shows (format and version, title, text, web page, copyright, the mod and whether it is the built-in kit, a file of `--mod-dir` / `ORB_MOD_DIR`, missing, or not checked, tempo, shuffle, mode, loop, synth sound) for an RBS 4.x or a ReBirth 1.x song; `--json` keys are in `orb info --help`. The code is `crates/orb-cli/src/info.rs`, shared with orb-ui.
- Corpus summary: `cargo run --release -p orb-cli -- compare --manifest tests/refs/manifest.json [--mod-dir DIR] [--set diag,app,shipped] [NAME...]` (the 11 mod songs need `--mod-dir` with the four recrypted shipped mods; `orb mod recrypt --iso "$ORB_CD_ISO" -o DIR` makes them from the CD image) prints per song `EQUAL` or the first difference (frame, time, bar, channel, both values) and exits 1 on any difference. One song: `orb compare SONG.rbs --reference REF.flac|REF.wav [--idle-blocks N]`.
