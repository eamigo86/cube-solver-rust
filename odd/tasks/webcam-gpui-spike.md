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
- [ ] T4 Run >= 3 min; record camera fps, UI fps, RSS samples. Route: inline (parent).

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
- T4 attempt 1: launched from the Claude agent shell, exited at once with "camera access not granted". macOS TCC attributes camera access to the launching app and denied it without a prompt. The spike must be run from the user's own terminal (or a bundled .app with `NSCameraUsageDescription`).
- T4 attempt 2: sampler waited 10 min; the user did not launch the binary. Pending.

## Next step
T4: user runs `./target/release/cube_solver_rust` from their own terminal while the parent samples RSS and reads the fps log.
