---
id: TASK-254
title: >-
  The window opens with OpenGL (glow) when wgpu cannot start (from upstream's
  task-328)
status: Done
assignee: []
created_date: '2026-11-29T10:00:00Z'
updated_date: '2026-11-29T10:07:00Z'
labels:
  - ui
milestone: m-7
dependencies: []
references:
  - crates/orb-ui/src/main.rs
  - crates/orb-ui/Cargo.toml
  - tools/win_diag.ps1
  - docs/building.md
priority: medium
type: enhancement
ordinal: 268100
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: upstream's commit 937711d (its task-328, 2026-11-28) makes OpenRB-338 open its window again with eframe's OpenGL renderer, glow, when wgpu fails to start. Upstream's report was a MacBook Air on macOS 11 that showed only "WGPU error: Parent device is lost". The fork has had Windows start failures before (task-214, task-215, task-217: an Intel Vulkan driver crash on the user's Windows 10 PC, fixed by preferring DirectX 12). A second renderer covers the starts where wgpu returns an error rather than crashing: no DX12 or wgpu-OpenGL adapter, a device request that fails, a remote session without a DX12 surface.

The fork's main.rs differs from upstream's (the run log of task-214, the adapter rule of task-217 in orb_ui::graphics, the numpad message hook of task-225, ExitCode instead of eframe::Result), so the change is ported by hand, not cherry-picked. It is one of the two desktop changes in upstream's 49 commits after f83c54f (the rest is the web version, which the fork does not take; docs/accessibility_plan.md, Part 4, "The upstream merges").

What: eframe's glow feature (crates/orb-ui/Cargo.toml); main.rs runs eframe::run_native per renderer, wgpu then glow, retrying only on an eframe::Error::Wgpu before the app was made; ORB_RENDERER=wgpu|glow tries one; ORB_GPU_INFO=1 prints the renderer and the GL strings; the run log names each attempt, the retry and the renderer's adapter; one box lists both errors when both fail. The debug kit (tools/win_diag.ps1) gets -Renderer. docs/building.md gets the section and the variable rows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With nothing forced the window opens with wgpu as before (ORB_GPU_INFO=1 prints renderer: wgpu and the DX12 adapter)
- [x] #2 With WGPU_BACKEND=metal (wgpu fails on Windows) the window opens with glow, the run log has the wgpu error and the retry line, and the exit code is 0
- [x] #3 With ORB_RENDERER=wgpu and WGPU_BACKEND=metal the start fails with the one-error text and its WGPU_BACKEND hint, exit 1; with both renderers failing the text names each error (unit test)
- [x] #4 The accessibility tree (tools/uia_tree.ps1 -ScreenReader on -Dump) is the same under glow as under wgpu
- [x] #5 Unit tests of renderers(), retries() and start_error_text() pass; clippy -D warnings and nightly fmt are clean
- [x] #6 docs/building.md has the renderer section, the ORB_RENDERER and ORB_GPU_INFO rows and the run log's new lines; tools/win_diag.ps1 has -Renderer; CHANGELOG.md has a line
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read upstream's 937711d (main.rs, Cargo.toml, building.md) and the fork's main.rs (run log, graphics::Rule, numpad hook, ExitCode).
2. Enable eframe's glow feature; move the app creator into a shared Rc<RefCell<Option<AppCreator>>>; loop over the renderers with native_options(renderer, ...), keeping the numpad hook and the fork's wgpu options; retry only on eframe::Error::Wgpu before the app was made.
3. Run log: one stage per attempt, the retry line, the window's graphics for wgpu or glow (log_graphics); start_error_text over the failed attempts; ORB_RENDERER; ORB_GPU_INFO.
4. Port upstream's unit tests; add -Renderer to tools/win_diag.ps1 and the kit's readme.
5. Check: the four cases on this PC, the screenshots, uia_tree.ps1 under both renderers, win_diag -Renderer glow; cargo test, clippy, nightly fmt.
6. docs/building.md section and rows; CHANGELOG.md line.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch: task-254-glow-fallback (main checkout; one agent, no worktree).

Source: upstream 937711d (its task-328), fetched by URL into FETCH_HEAD (no upstream ref kept). Ported by hand: the fork's main.rs has the run log (task-214), orb_ui::graphics::Rule (task-217), the numpad message hook (task-225) and returns ExitCode.

Evidence on this PC (Windows 11, Intel UHD 630 + Quadro P2000; release build; --demo --size 624x510 --ppp 1 --screenshot, ORB_LOGO_T=10, ORB_UI_NO_CRASH_DIALOG=1, ORB_GPU_INFO=1, ORB_UI_CONFIG and ORB_UI_LOG_DIR in the scratchpad):
- default: renderer: wgpu / gpu: Dx12 DiscreteGpu NVIDIA Quadro P2000, exit 0
- ORB_RENDERER=glow: renderer: glow / gl: Intel, Intel(R) UHD Graphics 630, 3.3.0 - Build 31.0.101.2130, exit 0
- WGPU_BACKEND=metal: stderr "the wgpu renderer could not open the window (WGPU error: Failed to create surface for any enabled backend: {}); trying OpenGL (glow)", then glow, exit 0. Run log: 2 ms creating ... with wgpu; 22 ms eframe's error; 23 ms the retry line; 23 ms creating ... with OpenGL (glow); 136 ms window created; graphics: OpenGL (glow), "Intel", "Intel(R) UHD Graphics 630", version "3.3.0 - Build 31.0.101.2130"; 139 ms first frame drawn; 505 ms end: the screenshot was saved
- ORB_RENDERER=wgpu WGPU_BACKEND=metal: "OpenRB-338 could not open its window: WGPU error: Failed to create surface ..." plus the WGPU_BACKEND hint, exit 1
- screenshots 780x665: glow vs wgpu differ in 59,680 of 518,700 pixels, at most 3/255 (antialiased edges); the fallback's shot equals the forced glow one
- pwsh tools/uia_tree.ps1 -ScreenReader on -Dump: the output under ORB_RENDERER=glow equals the wgpu one line for line (Compare-Object empty): 595 elements, 200 focusable, all named
- pwsh tools/win_diag.ps1 -Runs 1 -Demo -Renderer glow: first frame after 0.2 s; report: "renderer: glow only", the run log's glow lines

Notes: under glow glutin's WGL context is on the integrated GPU, while wgpu's DX12 rule picks the discrete one. A driver crash (task-217's) is not an error and still cannot be retried; the DX12 rule stays the protection against it.

Tests: cargo test (workspace) 1254 pass, 0 fail, 9 ignored; cargo clippy --all-targets -- -D warnings clean; cargo +nightly fmt --all --check clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The window now opens with eframe's OpenGL renderer (glow) when wgpu fails to start with an error before the app is made; ORB_RENDERER=wgpu|glow tries one; ORB_GPU_INFO=1 prints the renderer and adapter or GL strings; the run log names each attempt, the retry and the window's graphics; when both fail one text lists both errors. Ported by hand from upstream's task-328 (937711d) into the fork's main.rs, keeping the run log, the DX12 rule and the numpad hook. tools/win_diag.ps1 has -Renderer. docs/building.md: "The window's renderer: OpenGL when wgpu cannot start", the variable rows, the run log lines; CHANGELOG.md line.

Verified on this PC: wgpu by default; glow forced; the fallback with WGPU_BACKEND=metal (exit 0, glow on the UHD 630); both failing (exit 1, the hint); the UIA tree identical under both renderers (595/200/200); screenshots differ by at most 3/255 on edges. cargo test 1254 pass, clippy and nightly fmt clean.

Risk: glow draws on the integrated GPU on hybrid laptops; it only runs when wgpu failed. Checklist item 42 (optional) is the user's by-ear check, TASK-244 criterion 14.
<!-- SECTION:FINAL_SUMMARY:END -->
