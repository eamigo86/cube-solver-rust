# Feature: webcam-gpui-spike

## Objective
Prove that a gpui-kit desktop window can show a live webcam feed at ~30 fps with a 3x3 scanning grid on top, with stable memory, before porting the rest of Cube_Solver to Rust.

## Problem / why
The viability study (reference: Szostak21/Cube_Solver) found one unproven risk: GPUI has no official video example. The only portable path is a CPU-uploaded `RenderImage` swapped every frame, with reported atlas/perf issues (gpui-kit#1689, gpui-kit#3168, zed#54659). Everything else in the port is low risk.

## Scope
- In: Cargo binary using `gpui-kit` 0.12 + `nokhwa` 0.10; camera capture thread; frame conversion (RGB -> BGRA, horizontal mirror like the original `cv::flip`); window rendering the feed; centered 3x3 grid overlay (40% of min(width, height)); camera/UI fps counters printed to stdout every second.
- Out: color sampling, clustering, solver, i18n, instructions mode.

## Constraints
- Minimal code, no speculative abstractions.
- Pin to the GPUI snapshot that gpui-kit re-exports; never mix in crates.io `gpui`.
- Technical artifacts in English.

## Modes
- TDD: enabled (source: user global CLAUDE.md "Strict TDD Mode: enabled"); runner: `cargo test`.
- RDD: off (global), so no native review.
- Delivery: forecast ~250 authored lines, under budget; single branch `feat/webcam-gpui-spike`, strategy `ask-on-risk`.

## Tasks
- [x] T1 Scaffold crate with gpui-kit + nokhwa; `cargo build` passes. Route: delegated writer (preparation reading of gpui-pre/nokhwa APIs).
- [x] T2 Frame conversion RGB -> BGRA mirrored, unit-tested RED -> GREEN. Route: delegated writer.
- [x] T3 Window with live feed, grid overlay, fps counters. Route: delegated writer.
- [x] T4 Run >= 3 min; record camera fps, UI fps, RSS samples. Route: inline (parent).

## Acceptance criteria
- Displayed feed >= 25 fps at the camera's 1280x720 or 640x480 mode.
- RSS has no steady upward trend over 3 minutes (growth < ~50 MB after warm-up).
- Grid stays centered when the window is resized; app closes cleanly.

## Checks
- `cargo test`, `cargo build --release`, `cargo clippy` (if installed), manual run with stdout fps log + `ps -o rss` sampling.

## Progress / evidence
- T2 RED: `error[E0425]: cannot find function rgb_to_bgra_mirrored`; GREEN: `cargo test` 2 passed, 0 failed (re-run by parent).
- T1/T3: `cargo build --release` ok; `cargo clippy --release -- -D warnings` ok (only a future-incompat note from dependency `block 0.1.6`). Reviewed by parent.
- Frame swap: `Arc<RenderImage>` per frame via `img(ImageSource::Render)`; previous frame released with `Window::drop_image` (gpui-pre 0.3.15 `window.rs:5697`).
- T1-T3 committed: `dfddc19` (feat: add webcam preview spike with gpui-kit and nokhwa).
- T4 attempt 1: launched from the Claude agent shell, exited at once with "camera access not granted". macOS TCC attributes camera access to the launching app and denied it without a prompt. The spike must be run from the user's own terminal (or a bundled .app with `NSCameraUsageDescription`).
- T4 attempt 2: sampler waited 10 min; the user did not launch the binary.
- T4 attempt 3 (user terminal, 220 s): cameras listed = Insta360 Link 2 Pro, Insta360 Virtual, OBS Virtual, FaceTime HD; negotiated `1280x720@60FPS, YUYV`.
  - Camera thread: steady 57-62 fps the whole run (decode + BGRA conversion on CPU keeps up at 60 fps).
  - UI: 46-56 fps in s2-s27 and s196-s215; 0 fps in s28-s194, including the 1 Hz HUD refresh, while the stdout loop kept running. GPUI reports a macOS window as `Hidden` when `NSWindow.occlusionState` says it is fully covered/minimized/on another Space (gpui-pre 0.3.15 `platform.rs:86-110`), so the gap is most likely the window being covered. Not confirmed with the user.
  - RSS: 270 MB at 10 s, ~277-279 MB plateau through the hidden phase, 285 MB at 220 s (+15 MB total). The last 20 s of rendering added ~7 MB; only ~47 s of visible rendering in total, so the memory criterion is not yet proven.
  - Verdict so far: fps criterion PASS (>= 25 fps, ~54 fps visible). Memory criterion INCONCLUSIVE; needs a run with the window visible for 3 min.

- T4 attempt 4 (user terminal, window kept visible, 220 s): same camera format.
  - Camera thread: avg 59.7 fps. UI: avg 48.8 fps, range 39-57, only s1 (startup) below 25. Latest-frame-wins drops the frames the UI cannot paint.
  - RSS: 275.1 MB at 10 s -> 276.5 MB at 220 s (+1.4 MB), with transient 279-280 MB spikes that return. No upward trend: `Window::drop_image` per frame keeps the atlas bounded.
  - Verdict: fps PASS, memory PASS. Not observed by the parent: grid centering on resize and clean close via the window (process was ended with SIGTERM by the sampler).

## Outcome
Spike succeeded: GPUI (via gpui-kit 0.12) sustains a 1280x720 webcam preview at ~50 fps with flat memory on macOS. The main risk from the viability study is retired.

## Next step
Port the scanning flow (6-face capture, HSV sampling, clustering, facelet string, min2phase solver) on top of this preview.
