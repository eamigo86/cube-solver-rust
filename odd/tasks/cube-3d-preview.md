# Feature: cube-3d-preview

## Objective
Add a 3D cube below the solution on the result screen. The user can rotate it by dragging with the cursor. Clicking a step animates the cube performing that move.

## Problem / why
The solution is currently text only: notation badges and a step card. A live 3D cube that shows the state at each step makes the guided solve much easier to follow (user request, 2026-11-30).

## Reference
The user's own Three.js prototype (`~/Documents/Mis Tests/rubik_tutorial_app/sources/js/rubik-viewer.js`, `rubik-core.js`):
- Geometry: cubies at integer positions -1..1, black body box 0.94, stickers 0.7 x 0.7 offset 0.475 from the cubie center.
- Camera: perspective, FOV 45, at (5.1, 4.6, 6.2) looking at the origin, so F, R and U are visible. The orbit is controlled by dragging.
- Animation: ease-out cubic `1 - (1 - t)^3`, 520 ms for quarter turns, 680 ms for half turns.
- Lighting: hemisphere + key directional + cyan rim. Approximated here with per-face Lambert shading.

## Key technical decision
GPUI has no 3D pipeline or custom shaders (confirmed in the viability study). The cube is rendered in software:
- rotate (yaw/pitch) and perspective-project the vertices;
- back-face cull;
- sort polygons by depth (painter's algorithm);
- paint with `window.paint_path` inside a `canvas`.

This is about 150 polygons per frame, which is trivial at 60 fps.

## Scope
- In:
  - A pure domain sticker model (cubie position + normal + color) built from `Facelets`, with `apply(Move)` as 3D layer rotations and conversion back to `Facelets`, verified against the `min2phase::from_moves` oracle.
  - Pure projection, culling, shading and depth-sort functions.
  - A cube view with drag rotation and animated moves.
  - Result-screen integration:
    - the cube shows the state at the current step;
    - Next and Prev animate the move (Prev animates the inverse);
    - clicking a notation badge or step jumps to the state before that move and animates it.
- Out: picking stickers, zoom, inertia/damping, a play-all button, lighting beyond simple shading, a cube in the scan screen.

## Constraints
Same as `cube-solver-app`:
- strict TDD;
- comments only when necessary;
- clean layers, with the model in `domain` and projection/rendering in `ui`;
- theme tokens for chrome;
- light and dark themes;
- English artifacts.

## Modes
- TDD: enabled (user + global CLAUDE.md); runner `cargo test`.
- RDD: off.
- Delivery: forecast ~700 authored lines, so `ask-on-risk` with the cached chain strategy `stacked-to-main` (user, 2026-11-30). Slices stack on `feat/cube-s8-ui-polish`.

## Tasks
- [x] D1 Domain `CubeState`: sticker model from `Facelets`, `apply(Move)` via layer rotation, `to_facelets()`. Oracle tests against `min2phase::from_moves`, and solution-applies-to-solved tests. Route: delegated writer.
- [x] D2 UI projection math (rotation, perspective, culling, Lambert shade, depth order, animated layer angle with easing) + `CubeView` canvas rendering + drag-to-rotate. Route: delegated writer.
- [x] D3 Result-screen integration: cube below the solution, state per step, animate on Next/Prev/badge click, keyboard steps animate too. Route: delegated writer.
- [x] D4 Visual check in light/dark with a real scan (user + window captures). Route: inline.
- [x] D5 Scan screen: higher-contrast Undo/Restart (lighter border/text in dark, darker in light). Route: delegated writer.
- [x] D6 Result layout: Scan again centered under the scanned faces in the left panel; the 3D cube fills the remaining height of the right column; the step card spans the column and wraps its text. Route: delegated writer.
- [x] D7 Half turns animate as two quarter turns (Next/Prev and clicks alike). Route: delegated writer.
- [x] D8 Clicking a badge k travels from the current position to "move k applied": forward plays each move, backward rewinds with inverses; paths longer than one move play at 2x speed. Route: delegated writer.
- [x] D9 Animation speed slider in the cube panel: 0.5x to 3x in 0.5x steps, default 1x. It scales every turn duration; jumps keep their extra 2x on top. Route: delegated writer.
- [x] D10 Play/Pause button in the cube panel. Play runs the remaining steps one by one from the current position at the chosen speed, and its icon and label switch to Pause. Pause stops after the turn in flight. Playback stops by itself at the end; Play is disabled when the cube is solved. Manual Next/Prev/badge clicks pause it. Route: delegated writer.
- [x] D11 The title bar shows the version: "Cube Solver (vX.Y.Z)" from `CARGO_PKG_VERSION`. The release workflow fails when the tag does not match `Cargo.toml`. Route: delegated writer.

## Slices
- S9: D1, branch `feat/cube-s9-cube-state`
- S10: D2, branch `feat/cube-s10-cube-view`
- S11: D3, branch `feat/cube-s11-cube-steps`
- S12: D5-D8 (user feedback after D4), branch `feat/cube-s12-playback-polish`
- S13: D9-D11, branch `feat/cube-s13-autoplay`

## Acceptance criteria
- `CubeState` round-trips facelets, and matches the oracle for random scrambles.
- Applying the app's solution to the scanned state yields the solved cube.
- The cube renders with F/R/U visible by default and rotates smoothly while dragging.
- Each step click animates the right layer in the right direction (U = Yellow, F = Orange, R = Blue...). The final state equals the next step's state.
- It looks good in light and dark themes, and it fits at the 1200x900 minimum window.

## Progress / evidence
- S9 `5c9cb1f` (`feat/cube-s9-cube-state`, ~286 lines): `domain/cube_state.rs` with `Sticker { cubie, normal, color }`, `CubeState::{solved, from_facelets, to_facelets, apply, is_solved}`, `facelet_position` and `Move::axis_and_layer() -> (axis, layer, angle)`.
  - Axes: +x = R, +y = U, +z = F.
  - TDD: RED was 12 compile errors; GREEN was 9 tests. The tests cover the round trip, distinct outward positions, all 18 moves plus 6 scrambles against `min2phase::from_moves`, move+inverse, applying the solver's solution reaching solved, and `axis_and_layer` against an f32 rotation.
  - Parent re-ran the suite: 105 lib + 2 pipeline passed.

- S10 (`feat/cube-s10-cube-view`): `d1f5a5f` projection math (520 lines incl. 243 test lines) + `831a6d6` `CubeView` + `drag_hint` i18n + `examples/cube_preview.rs` (254 lines).
  - TDD: RED 15 `todo!()` failures; GREEN 15 cube3d tests + 1 i18n test.
  - The tests cover: 27 U/F/R stickers visible by default; pitch clamp; centered and fitted projection; far-to-near order; animation at t=0 and t=1 equal to the pre- and post-`apply` geometry for all 18 moves; only the turning layer moves; easing; durations 520/680 ms; shading.
  - Parent re-split the commits so each builds on its own (the original first commit lacked its `mod` line). The first commit passes 120 tests in isolation (`git archive` + shared target); HEAD passes 121 lib + 2 pipeline.
  - Parent visual check (example window capture, light theme): yellow top, orange front, blue right; rounded stickers on a black body; natural perspective; the cube fills ~73% of the 320 px panel.
  - Not observed: animation frames, because the example window was occluded and GPUI stops presenting. Direction correctness is covered by the t=1 == `apply` tests.

- S11 (`feat/cube-s11-cube-steps`):
  - `ea07c03` (~214 lines): `Move::inverse`, `SolveOutcome.facelets`, and `Playback` wrapping `StepNav`, with `state_at`, `step_forward`, `step_back`, `jump_to_move`, `current_move` and `StepNav::seek`. RED 5 compile errors; GREEN 131 lib. It passes in isolation.
  - `779a1f4` (~184 lines): `CubeView` below the solution in both tabs (only on a successful solve); the main column scrolls; Next/Prev/keys animate; badges are clickable with current/past/future styling; `click_move_hint` EN/ES.
  - Semantics: `i` = moves applied. Next animates move `i`; Prev animates `inverse(i-1)`; clicking badge `k` plays move `k` from `state_at(k)` and sets `i = k+1`.
  - Parent re-ran tests: 131 lib + 2 pipeline passed.

- D4 (2026-11-30): the user scanned a real cube, rotated the 3D cube by dragging and followed the solution; drag and solve worked correctly. Window captures (reviewed, then deleted) showed the cube panel only ~320 px tall with Scan again below it, and the step title overflowing its card. The user asked for D5-D8.

- S12 (`feat/cube-s12-playback-polish`), delegated writer:
  - `6438eee` feat(app): play solution jumps as quarter-turn paths (+277/-79).
    - `Move::quarters`/`undo_quarters`, `Path { from, turns, fast }`, `turn_duration(fast)` 520/260 ms, and a `CubeView::play` queue.
    - RED: E0599 on the missing quarter methods, then 20 compile errors on `Path`.
    - GREEN: 141 lib + 2 pipeline. The invariant test checks every start i and every k over a real 14-move solution. Passes in isolation (`git archive`).
  - `fe83209` feat(ui): let the 3D cube fill the solution column (+19/-14). Scan again sits under the faces; the cube panel is `flex_1` with min height 320; the step card is full width and wraps.
  - `7694ad8` style(ui): raise Undo and Restart contrast (+13/-3). `ButtonCustomVariant` with a foreground border and text plus a 20% tint.
  - Parent re-ran `cargo test`: 141 + 2 passed.
  - The user tested the rebuilt app on 2026-11-30: "todo funciona bien".

- S13 (`feat/cube-s13-autoplay`), delegated writer plus parent fixes:
  - `d3e5833` feat(ui): add an animation speed slider to the 3D cube (+152/-18).
    - `application/speed.rs` `AnimationSpeed`: clamped to 0.5..=3, snapped to 0.5, default 1, label "1.5x".
    - `turn_duration(fast, speed)` = base ÷ speed.
    - RED: 5 `todo!()` failures.
  - `644e900` feat(app): auto-play the solution step by step (+187/-7).
    - `Playback::{is_playing, toggle_play, advance_playing}`; manual navigation clears `playing`.
    - `CubeEvent::{TogglePlay, Drained}`.
    - RED: 6 failures.
  - `166b8eb` feat(ui): show the app version in the title bar (+27/-8).
    - `i18n::versioned_title`/`app_title`.
    - `release.yml` fails on a tag that doesn't match `Cargo.toml`; README note added.
    - RED: 2 failures.
  - Each commit passes in isolation (155 lib + 2 at HEAD).
  - `707ffce` fix(ui): the user found the slider collapsed to its thumb. gpui-kit's `Slider` is `flex_1`, so it now sits in a 180 px container. The parent checked this in a window capture of the example.
  - `9d17638` fix(ui): the user found that dragging the slider rotated the cube. The cube's move handler started a drag without a press on the cube. A drag now needs `last_drag` to be set by a mouse-down on the panel. There is no automated test: the repo has no GPUI event-test harness. Pending a user check.
  - The user tested the slider and Play/Pause on 2026-11-30: they work.

## Path semantics (D7/D8)
- `i` = moves applied; the highlighted badge is `i-1`.
- Clicking badge `k` targets `T = k+1`:
  - `T > i` plays `moves[i..T]` forward;
  - `T < i` plays `inverse(moves[j])` for `j` from `i-1` down to `T`, so move `k` stays applied;
  - `T == i` replays move `k` from `state_at(k)`.
- A path that spans more than one solution move runs at 2x speed (260 ms per quarter). Next, Prev and single moves run at normal speed (520 ms per quarter).
- Every half turn is split into two quarter turns. When rewinding, a half turn plays as two counter-clockwise quarters.
- A new command replaces any queued animation and starts from the logical state.

## Release (2026-11-30)
- Publishing decisions (user):
  - public repo eamigo86/cube-solver-rust;
  - MIT license;
  - one PR instead of the stacked chain (`size:exception`, about 6.8k authored lines without `Cargo.lock`).
- Added before the release, at the user's request:
  - `2088ab0` docs: license the project under MIT. LICENSE ships in the DMG, zip and tar.gz.
  - `b2150b5` feat: add a Rubik's cube app icon:
    - `scripts/make-icons.swift` renders `packaging/icons/{AppIcon.icns, cube-solver.ico, cube-solver.png}`;
    - macOS: `CFBundleIconFile`;
    - Windows: `build.rs` + `winresource` embed the icon as resource ID 1, which GPUI loads;
    - Linux: the PNG goes in the tarball.
- PR #1 CI passed: macOS 4m45s, Ubuntu 4m36s, Windows 6m51s. These were the first Linux/Windows builds.
- Merged as `1f4d23d` (merge commit, history kept). Tagged `v0.1.0`, which triggered the Release workflow.

- The Release workflow passed (20m11s). "Cube Solver v0.1.0" is published, not a draft, with `CubeSolver-0.1.0-macos-universal.dmg` (24.1 MB), `-windows-x64.zip` (10.4 MB) and `-linux-x64.tar.gz` (20.0 MB).
- README (PR #2): Solve screenshots from a user session (window-only captures, dark theme), a section on the 3D cube controls, and the intro reworded without the "Inspired by" line (user request).

## Next step
Check the Windows icon on a Windows machine.
