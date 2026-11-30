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
- [ ] D4 Visual check in light/dark with a real scan (user + window captures). Route: inline.

## Slices
- S9: D1, branch `feat/cube-s9-cube-state`
- S10: D2, branch `feat/cube-s10-cube-view`
- S11: D3, branch `feat/cube-s11-cube-steps`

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

## Next step
D4: user test with a real scan (light/dark, EN/ES, animations, drag, badge clicks).
