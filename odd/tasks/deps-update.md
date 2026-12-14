# Feature: deps-update

## Objective
Update the project's libraries to their latest versions (user request, 2026-12-14).

## Problem / why
Direct dependencies on 2026-12-14:

| Crate | Current | Latest | Notes |
|---|---|---|---|
| gpui-kit | 0.12.0 | 1.0.0 (published 2026-12-14) | Major bump. 1.0 depends on `gpui =0.3.0` + `gpui-component ^1.0` instead of `gpui-pre`, and still on `image ^0.25`. |
| nokhwa | 0.10.11 | 0.10.11 | Up to date. |
| image | 0.25.10 | 0.25.10 | Up to date; must match GPUI's major version. |
| min2phase | 0.2.4 | 0.2.4 | Up to date. |
| winresource (Windows build) | 0.1.34 | 0.1.34 | Up to date. |

`cargo update --dry-run` within semver: 70 packages updated, 62 added and 17 removed, e.g. `gpui-fast` 0.1.20 -> 0.1.23.

## Scope
- In:
  - the compatible lockfile update;
  - migrating to gpui-kit 1.0 and fixing API breaks without changing behavior.
- Out:
  - new features;
  - UI redesign;
  - a release (the user decides that after the PRs).

## Constraints
- No behavior change; the existing tests (157 lib + 2 pipeline) are the safety net.
- Comments only when necessary, clean layers, English artifacts.
- A manual check of the app, because GPUI rendering is not unit-tested.

## Modes
- TDD: enabled (user + global CLAUDE.md); runner `cargo test`. Dependency bumps add no behavior, so RED/GREEN applies only if a migration needs new logic.
- RDD: off.
- Delivery: 2 PRs, chosen by the user (2026-12-14).
  - PR A: compatible updates.
  - PR B: gpui-kit 1.0, stacked on A.

## Tasks
- [x] U1 `cargo update`; fmt, clippy and tests pass; the cube preview renders. PR A on branch `chore/update-deps`. Route: inline (one mechanical lockfile change).
- [x] U2 Read the gpui-kit 0.13 and 1.0 release notes and breaking changes. Route: delegated research.
- [x] U3 Migrate to gpui-kit 1.0; fmt, clippy and tests pass. PR B on branch `chore/gpui-kit-1.0`. Route: delegated writer (API breaks across several UI files).
- [x] U4 Visual check of the migrated app: scan, solve, 3D cube, themes, languages. Route: user + window captures.

## Acceptance criteria
- Both PRs pass CI on macOS, Ubuntu and Windows.
- The app behaves as in v0.1.1: scan, solve, 3D cube, Play/Pause, slider, themes, languages.

## Progress / evidence
- U1 (2026-12-14):
  - `cargo update` locked 132 packages to the highest compatible versions.
  - `cargo fmt --check`: clean. `cargo clippy --all-targets -D warnings`: clean.
  - `cargo test`: 157 lib + 2 pipeline passed.
  - Parent window capture of `examples/cube_preview` (release): the cube rendered mid-turn with the Play button, slider and hint. The capture was then deleted.

- U2/U3 (2026-12-14), delegated writer, commit `15e86af` chore(deps): migrate to gpui-kit 1.0.
  - Only one break hit: `open_window` returns a `Task`, so `.expect` became `.detach_and_log_err(cx)` in `src/main.rs` and `examples/cube_preview.rs`.
  - `IconName` non-exhaustive: no exhaustive matches in the repo. The repo has no `Colorize::mix` use.
  - `gpui-pre` is gone from the tree; GPUI is 0.3.0.
  - fmt and clippy clean; 157 + 2 tests passed; release builds.
- U4 (2026-12-14): the user tested the migrated app (scan, solve, 3D cube, themes, languages): "todo funciona bien". The parent saw the scan screen with live video in a window capture; the captures were deleted.

## Next step
Done. PR A (#4) and PR B (`chore/gpui-kit-1.0`, which also carries notation-click-modes) await CI and merge.
