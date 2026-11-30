# Feature: cube-solver-app

## Objective
Port Szostak21/Cube_Solver to a Rust desktop app on gpui-kit. The app scans the 6 faces of a Rubik's cube with the webcam, classifies sticker colors, solves the cube with the two-phase algorithm, and shows the solution as notation or as guided steps. Releases are compiled per platform by CI/CD.

## Problem / why
The webcam-gpui-spike (`odd/tasks/webcam-gpui-spike.md`) proved that GPUI sustains the live preview with flat memory. The scanning, classification and solving flow from the C++ original is still missing. Distribution is also missing: the original needs OpenCV, Python and a manual build.

## Scope
- In:
  - 6-face guided scan over the live preview.
  - HSV sampling and capacity-constrained classification (9 stickers per color).
  - Facelet string (URFDLB) and `min2phase` solver.
  - Result screen with cube net, notation and step-by-step modes, and a rescan path on invalid scans.
  - Light/dark theme (follows the system, with a toggle). EN/ES language toggle.
  - CI (fmt, clippy, test on macOS/Linux/Windows).
  - Tag-triggered release workflow with a macOS `.app` bundle (camera usage string, ad-hoc signed), a Windows `.exe` zip and a Linux tarball.
  - README with usage instructions.
- Out: manual sticker correction, 3D cube rendering, code signing/notarization with paid certificates, auto-update, persistence of preferences.

## Constraints (user, 2026-11-30)
- Strict TDD: observed RED -> GREEN -> REFACTOR for every behavior.
- Comments in code only when necessary (non-obvious why).
- Clean folder structure: `domain` (pure rules), `application` (use cases, ports, session state), `infrastructure` (camera, solver adapter, frame conversion), `ui` (gpui-kit views), composition in `main.rs`.
- Simple UI, clean design, light/dark theme.
- Technical artifacts in English.

## Assumptions (defaults, change if wrong)
- UI languages: English and Spanish (the original had EN/PL).
- macOS releases are ad-hoc signed (no paid Apple certificate), and the README documents the first-open Gatekeeper step.
- License file pending a user decision (original project is MIT).
- No GitHub remote exists yet. Workflows are written and linted locally, but cannot run until the repo is pushed (a user decision).

## Key technical notes
- Sampling order: sample the raw (unmirrored) frame in row-major order. This matches the original, where `cv::flip` mutated the shared buffer so `captureFace` read the mirrored image at `2 - col`.
- HSV uses the OpenCV 8-bit scale (H 0-180, S/V 0-255), so the original constants port as-is: cone angle `H*pi/90`, V weight 0.4, 5 refinement iterations.
- Scan order and orientation:

  | Face | Center | Top while scanning | Correction |
  |---|---|---|---|
  | U | Yellow | Blue | rotate 90 deg clockwise |
  | L | Green | Yellow | none |
  | F | Orange | Yellow | none |
  | R | Blue | Yellow | none |
  | B | Red | Yellow | none |
  | D | White | Red | rotate 180 deg |

- Solver: `min2phase::solve(&String, 21)` returns `"Error N"` on failure. Run it off the UI thread (static tables init on first call).

## Modes
- TDD: enabled (source: user request 2026-11-30 + global CLAUDE.md); runner: `cargo test`.
- RDD: off (global), so no native review.
- Delivery: forecast ~1900 authored lines, above the ~400 budget. Strategy `ask-on-risk`; chain strategy: `stacked-to-main` (user, 2026-11-30). Each slice branch stacks on the previous one and its PR targets main in order. The spike branch `feat/webcam-gpui-spike` is the base slice. Branches stay local until a GitHub remote exists.

## Tasks
- [x] T1 Reorganize spike into clean layers (behavior unchanged, tests green). Route: delegated writer.
- [x] T2 Domain color: RGB->HSV (OpenCV scale), cone distance, per-cell median sampling of a 3x3 grid. Route: delegated writer.
- [x] T3 Domain classifier: capacity-constrained assignment with iterative cone-mean refinement. Route: delegated writer.
- [x] T4 Domain cube: scan sequence, orientation corrections, facelet string. No separate color-count validation: the capacity-constrained classifier guarantees 9 per color by construction, and physically impossible states are reported by the solver. Route: delegated writer.
- [x] T5 Domain moves + guided steps; application `SolveCube` use case + `CubeSolver` port; `min2phase` adapter with round-trip integration test. Route: delegated writer.
- [x] T6a Application `ScanSession` (steps, capture, undo, restart, completion) + UI i18n EN/ES strings, TDD. Route: delegated writer.
- [x] T6b UI shell: title bar, light/dark (system default + toggle), language toggle. Async camera start with in-app "starting" and "unavailable/permission" states instead of a terminal exit. Camera selector. Route: delegated writer.
- [x] T6c Scan screen: mirrored preview with grid aligned to the sampled region at any window size, instruction panel, Capture (button + Space), Undo, Restart, 6-face progress with captured swatches. Route: delegated writer.
- [x] T7 UI result screen (cube net, notation, guided steps, invalid-scan rescan), async solve. Route: delegated writer.
- [x] T8 CI workflow: fmt, clippy, test on 3 OS. Route: delegated writer.
- [x] T9 Release workflow + macOS bundle (Info.plist with NSCameraUsageDescription) verified locally. Route: delegated writer.
- [x] T10 README with usage and build instructions. Route: delegated writer.
- [x] T12 Minor polish: language button shows the current language; no double spacing around color chips. Route: inline.
- [x] T11 Scan panel polish from user feedback (2026-11-30, light-theme screenshot). Route: delegated writer, plus an inline window-size fix.
  - Undo/Restart buttons look good in both themes.
  - Progress faces are larger, in 3 rows x 2 columns filling the panel width.
  - Pending gray cells are visible in the light theme.
  - Follow-up request: the default window is big enough for all faces, and that size is also the minimum.

## Slice forecast (authored lines)
- S0: `feat/webcam-gpui-spike` (done, spike)
- S1: T1 + T2 (~300), branch `feat/cube-s1-color`
- S2: T3 + T4 (~380), branch `feat/cube-s2-classifier`
- S3a: T5 moves (141 actual), branch `feat/cube-s3a-moves` (points at `1adf89c`)
- S3b: T5 use case + adapter + pipeline test (312 actual), branch `feat/cube-s3-solver`
- S4a: T6a + T6b, branch `feat/cube-s4a-shell`
- S4b: T6c, branch `feat/cube-s4b-scan-ui`
- S5: T7 (~300), branch `feat/cube-s5-result-ui`
- S6: T8 + T9 (~230), branch `feat/cube-s6-ci-release`
- S7: T10 (~150), branch `feat/cube-s7-readme`
- S8: T11 (~150), branch `feat/cube-s8-ui-polish`

## Acceptance criteria
- A full scan of a real cube produces a valid solution. A scrambled-state round trip in tests (scramble -> facelets -> solve -> apply) returns the solved cube.
- An invalid scan shows a clear message and lets the user rescan.
- The theme toggles between light and dark, and the default follows the system.
- `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` pass. Workflows pass `actionlint` (if available). The macOS bundle opens locally and asks for camera access.
- The README explains download, first open, scanning order and reading the solution.

## Checks
`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo build --release`, local macOS bundle smoke test (user-run for camera), `actionlint`.

## Progress / evidence
- S1 (`feat/cube-s1-color`):
  - T1 `1661c7d`: crate renamed to `cube-solver` (lib + bin), layers `domain/infrastructure/ui`. 2 existing tests green.
  - T2 `1cdc432`: TDD. RED was compile errors E0422/E0425/E0432/E0433 for the missing items; GREEN was `cargo test` 10 passed. The UI grid now uses domain `grid_rect`, so drawn = sampled (visual check pending).
  - Checks per commit: fmt, clippy `-D warnings`, test and release build all OK. Parent re-ran `cargo test`: 10 passed.

- S2 (`feat/cube-s2-classifier`, ~361 authored lines):
  - T3 `03e5ec0`: TDD. RED was 5x E0425 `classify`; GREEN was 5 passed. The capacity test would fail under plain nearest-center, because the ambiguous sticker is closer to red while red is already full (parent-reviewed).
  - T4 `db7e69c`: TDD. RED was 7 compile errors; GREEN was 4 passed. The `min2phase::from_moves` oracle (dev-dep) confirms the hand-derived R string and the `R U F' L2 D B'` round trip.
  - Checks: fmt, clippy, test (19 passed, re-run by parent) and release build all OK.

- S3 (~453 authored lines, over budget, so split into S3a/S3b at the commit boundary):
  - `1adf89c` moves parsing. RED E0422/E0433; GREEN 6 passed.
  - `57dfce7`: `CubeSolver` port, `solve_cube` use case (fake-solver tests), `Min2PhaseSolver` adapter, and the `tests/pipeline.rs` end-to-end test (scrambled HSV samples -> solve -> applying the moves gives the solved cube). RED E0425/E0432; GREEN lib 32 + pipeline 2 passed (re-run by parent).
  - Timings and quirks:
    - First solve with table init ~198 ms in a debug build.
    - `min2phase` emits `"B  D' L2 ..."`, and `"Error N"` on invalid cubes.
    - The library prints debug output to stdout. This is harmless for the GUI, and a future cleanup could silence it.

- S4a (`feat/cube-s4a-shell`):
  - T6a `816ca77` (397 lines): `ScanSession`, `sample_face_rgb`, EN/ES i18n. RED E0425/E0433 and 55 errors; GREEN 50 passed.
  - T6b `b775d62` (759 lines): title bar, `ThemeChoice` (follows the system until toggled), language toggle, `CameraState` with a generation counter, a stoppable `CaptureHandle` (stop flag + join; nokhwa `Drop` releases the camera), an off-startup camera init with in-app starting/unavailable states, and a camera `Select`. RED E0433/E0425/E0061/E0599; GREEN 65 total (re-run by parent).
  - T6b is over the 400 budget as one cohesive commit. It is a `size:exception` candidate when its PR is opened; the alternative is to re-split it into camera lifecycle + shell view.
  - Parent visual check: window-only capture (`screencapture -l <CGWindowID>`) in the no-camera state, with the system in dark mode. The title bar, disabled camera select, ES and theme buttons, and the "Camera unavailable" state with its hint all render cleanly. The light theme and a live camera are not checked yet.
  - Known gap: switching cameras leaks the previous frame's atlas entry (at most one frame per switch).

- S4b (`feat/cube-s4b-scan-ui`): T6c `18da3d4` (895 authored lines, one commit, so another `size:exception` candidate).
  - New pure, tested modules: `ui/geometry.rs` (fit/grid/center-dot math from viewport minus the panel and padding constants), `ui/palette.rs`, `ui/mini_face.rs` (mirrored index, progress faces), `ScanControls` enable rules, and `CapturedFace::from_frame`.
  - TDD: RED 12/22/7 compile errors per behavior group; GREEN 79 lib + 2 pipeline (re-run by parent).
  - Space capture comes from the `Capture` action bound to the `ScanScreen` key context; the title-bar Select is outside that context.
  - The raw RGB frame is published latest-frame-wins via an `Arc` move, with no copy.
  - Risk: the grid alignment relies on the `PANEL_WIDTH`/`PREVIEW_PADDING` constants matching the real layout.
  - Not checked visually yet: this needs a live camera, so the user has to look.

- S5 (`feat/cube-s5-result-ui`, ~910 authored lines in 2 commits; each commit is a slice candidate: S5a `70c42cc` 422, S5b `19b6c55` 489):
  - `70c42cc`: `SolveState`, `SolutionMode`, `StepNav`, notation and classified-cell mapping, plus EN/ES texts. RED E0432/E0425; GREEN 93 lib.
  - `19b6c55`: background solve (`cx.spawn` + `background_executor`), injected `Arc<dyn CubeSolver>` from `main.rs`, and a result screen with:
    - "What we read" faces;
    - segmented Notation / Step-by-step tabs, with Copy to clipboard;
    - a step card with progress and Left/Right/Space keys;
    - a warning alert on invalid scans, and "Scan again".
  - Parent re-ran tests: 93 lib + 2 pipeline passed. Not checked visually.

- S6 (`feat/cube-s6-ci-release`, ~230 authored lines):
  - `aaf07ee` CI (fmt on Linux; clippy + test on 3 OS). The Linux deps come from gpui-kit `script/install-linux.sh`, plus libclang for `v4l2-sys-mit` bindgen.
  - `2c5c9e7` release workflow. It produces a universal macOS DMG via `lipo` + `scripts/bundle-macos.sh` (Info.plist with NSCameraUsageDescription, ad-hoc codesign, deployment target 11.0), a Windows zip (`windows_subsystem` in release) and a Linux tar.gz. The release job publishes with `gh release create`, and it is the only job with `contents: write`.
  - `e991387` (parent): the version is passed via `env` rather than inline `${{ }}` in `run:`, and the DMG now includes an Applications symlink.
  - Local checks: bundle built; `plutil -lint` OK; `codesign --verify --deep --strict` OK (also inside the mounted DMG); YAML parses; cargo fmt/clippy/test OK.
  - Not verified: real runners (no remote), actionlint/shellcheck (not installed).

- S7 (`feat/cube-s7-readme`): `a3c1693` README (136 lines), cross-checked against code labels, keys, scan table and artifact names. Reported app quirks:
  - the language button shows the target language ("ES" while in English);
  - Space is bound screen-wide on the result screen (harmless).
- User session 1 (bundled `dist/Cube Solver.app` opened via `open`):
  - The camera permission was granted to the app itself (Insta360 Link 2 Pro).
  - A full 6-face scan produced "Solved in 20 moves", so the solver accepted the state as a physically valid cube.
  - The result screen in dark mode renders cleanly (parent window capture). Minor: extra spacing around the color chips in the orientation sentence.
  - Capture tooling note: the bundled app owns several layer-0 helper windows, so pick the largest window by area.
  - CONFIRMED by the user (2026-11-30): following the 20 moves solved the physical cube. The acceptance criterion "a full scan of a real cube produces a valid solution" passes, which also validates the orientation corrections and the sampling order end to end.
  - Still unconfirmed: scan-screen visuals (grid alignment on resize, Space capture), light theme, language switch.

- S8 (`feat/cube-s8-ui-polish`):
  - `9d05186`: TDD for `fitted_cell`/`face_width`/`panel_content_width` (RED E0432; GREEN 96 lib). Faces are 3x2 with 39 px cells, filling 270 of 271 px. Undo/Restart are `Button::outline` with `Undo2`/`RefreshCw` icons. Pending cells use a `secondary` fill plus a `muted_foreground` 40% outline, chosen from default-theme.json contrast. The panel scrolls with `overflow_y_scroll`.
  - `ae5f13b` (parent, inline): the window opens at 1200x900 and that is also its minimum size. The user's capture at 772 pt tall clipped the third row and the tip.
  - Parent window captures of the bundled app, EN dark at 900 pt: all 6 faces and the tip fit, with ~40 pt to spare; Undo/Restart read well, both disabled and enabled; a full scan still reaches the result screen.
  - The user confirmed (2026-11-30) that the light theme and ES look good at the new size. Captures were deleted after review.
  - Trade-off noted to the user: a 900 pt minimum height may exceed the usable height of a 13" laptop with the Dock visible.

- T12 minor polish (user chose it, 2026-11-30), on `feat/cube-s8-ui-polish`:
  - The language button now shows the current language ("EN" in English, confirmed in a window capture).
  - The orientation-sentence pieces no longer carry edge spaces, because the flex gap spaces them. TDD: the test was updated first, RED (assertion failed), then GREEN with 96 lib + 2 pipeline passed.

## Next step
New feature requested: 3D cube preview with drag rotation and animated moves on the result screen. Tracked in `odd/tasks/cube-3d-preview.md`.
- User decisions: license, and creating a GitHub remote so CI/release run on real runners.
