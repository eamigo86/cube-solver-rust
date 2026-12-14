# Feature: notation-click-modes

## Objective
In the Notation tab:
- a left click on a move jumps the cube straight to that step;
- a right click animates there move by move, forward or backward;
- every animation follows the speed slider, live.

(User request and decisions, 2026-12-14.)

## Rules (agreed with the user)
`i` = moves applied. The highlighted ("current") badge is `i-1`. Clicking badge `k` targets `T = k+1`.

1. **Left click on another step (T != i):** no animation. The cube is drawn at `state_at(T)` at once, and `nav` = T.
2. **Right click on another step:** animates one solution move at a time toward T.
   - Forward plays `moves[i]`; backward undoes `moves[i-1]`.
   - The highlight and the step card advance with each move, as with Play, instead of jumping to T at the start.
3. **Any click on the current step (T == i):** no movement. If Play or a right-click animation is running, it stops after the turn in flight.
4. **Any click while Play is running:** pauses Play, then does its own action.
5. **A new click during a right-click animation:** replaces it.
   - A left click jumps at once and cancels the turn in flight.
   - A right click starts a new animation from where the cube actually is: the turn in flight finishes, with no visual snap.
6. **Speed:** every animation uses the slider speed only, so the old extra 2x for multi-move jumps is removed. Changing the slider mid-turn re-times the turn in flight at once, keeping its current progress, with no jump.
7. **Next/Prev and the Step by step tab** keep their semantics.
   - Their turns also follow the live speed.
   - A press during a turn in flight lets that turn finish, then plays.
8. **Play/Pause:**
   - The button shows Pause only during Play, not during a right-click animation.
   - Pressing Play during a right-click animation switches to Play from the current position.
9. **Back to the scrambled start:** badges cannot return to the state before the first move (unchanged); Previous in Step by step can.
10. **Hint text:**
    - EN: "Click a move to jump to it · right-click to animate up to it"
    - ES: "Haz clic en un movimiento para saltar a él · clic derecho para animar hasta él"

## Scope
- In:
  - the application play/travel state machine;
  - the `CubeView` turn clock (live speed) and seamless queueing;
  - result-screen click wiring and i18n.
- Out: a context menu, a "back to start" control, any change to the Step by step tab.

## Constraints
Strict TDD for logic; comments only when necessary; clean layers; English artifacts; no AI attribution in commits.

## Modes
- TDD: enabled (user + global CLAUDE.md); runner `cargo test`.
- RDD: off.
- Delivery: commits on `chore/gpui-kit-1.0`, so they ship in PR B with the gpui-kit 1.0 migration (agreed with the user, 2026-12-14).

## Tasks
- [x] N1 Application: `Playback` click handling (jump / animate / no-op on the current step) and a single auto-advance model for Play and right-click travel (per-move paths, the target reached, stop rules); remove `Path::fast`. Route: delegated writer.
- [x] N2 UI clock: turn duration = base ÷ live speed; a mid-turn speed change keeps progress continuous (pure, tested); `CubeView` finishes the turn in flight before a new path from the same state, and an instant jump cancels it. Route: delegated writer.
- [x] N3 Result screen: left vs right click on badges, Play button states, EN/ES hint text. Route: delegated writer.
- [x] N4 Visual check with the user (window captures). Route: inline.

## Acceptance criteria
- Every rule above is covered by unit tests where it is logic: application state and the clock.
- Applying a right-click travel's paths to their `from` states reaches `state_at(T)` for every start and target.
- 0 failures in `cargo test`; fmt and clippy are clean.

## Progress / evidence
- Delegated writer, on branch `chore/gpui-kit-1.0`:
  - `55e5b9c` feat(app): jump or travel to a clicked move (+325/-163).
    - Adds `Auto { Idle, Playing, Traveling }`, `click_move`, `advance` and `ClickResult`; removes `Path::fast`.
    - RED: 51 compile errors.
  - `1e1d058` feat(ui): follow the live speed mid-turn (+115/-14). `TurnClock` (pure, 5 tests), and a seamless append in `CubeView::play`. RED: missing `TurnClock` methods.
  - `48389ef` feat(ui): left-click jumps, right-click animates in Notation (+10/-4). Uses `on_aux_click` + `is_right_click()`, plus the EN/ES hint.
- 7 obsolete jump/fast tests were removed. At HEAD 170 + 2 pass, and each commit passes on its own (`git archive`).
- Known detail: during a backward travel, the step card shows the last applied move. This is consistent with the Notation highlight.
- N4 (2026-12-14): the user tested on macOS: "todo funciona bien". Window captures were deleted.

## Next step
Done; ships in PR B.
