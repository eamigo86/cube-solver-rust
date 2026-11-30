//! Visual harness for the 3D cube: no camera or solver. Plays a fixed sequence in a loop.
use std::time::Duration;

use cube_solver::application::solution::Path;
use cube_solver::domain::cube_state::CubeState;
use cube_solver::domain::moves::parse_moves;
use cube_solver::ui::app::window_options;
use cube_solver::ui::cube_view::CubeView;
use gpui_kit::component::{v_flex, ActiveTheme as _};
use gpui_kit::*;

const SCRAMBLE: &str = "R U F' L2 D B'";
const DEMO: &str = "R U' F2 L D' B R2 U2 F' L' D B2";
const STEP_INTERVAL: Duration = Duration::from_millis(1200);

fn state_after(moves: &str) -> CubeState {
    let mut state = CubeState::solved();
    for mv in parse_moves(moves).expect("valid notation") {
        state.apply(mv);
    }
    state
}

struct Harness {
    cube: Entity<CubeView>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .justify_center()
            .p_8()
            .bg(cx.theme().background)
            .child(self.cube.clone())
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            gpui_kit::open_window(window_options(cx), cx, |_, cx| {
                let cube = cx.new(|cx| CubeView::new(state_after(SCRAMBLE), cx));
                let player = cube.clone();
                cx.spawn(async move |cx| {
                    let moves = parse_moves(DEMO).expect("valid notation");
                    let mut state = state_after(SCRAMBLE);
                    for mv in moves.into_iter().cycle() {
                        cx.background_executor().timer(STEP_INTERVAL).await;
                        let before = state.clone();
                        state.apply(mv);
                        player.update(cx, |view, cx| {
                            let path = Path {
                                from: before,
                                turns: mv.quarters(),
                                fast: false,
                            };
                            view.play(path, cx)
                        });
                    }
                })
                .detach();
                cx.new(|_| Harness { cube })
            })
            .expect("failed to open window");
            cx.activate(true);
        });
}
