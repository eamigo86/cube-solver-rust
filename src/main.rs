#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::sync::Arc;

use cube_solver::infrastructure::camera::Shared;
use cube_solver::infrastructure::min2phase_solver::Min2PhaseSolver;
use cube_solver::ui::app::{window_options, CubeSolverApp};
use cube_solver::ui::{result_screen, scan_screen};
use gpui_kit::*;

fn main() {
    let shared = Arc::new(Shared::default());
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            scan_screen::init(cx);
            result_screen::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            gpui_kit::open_window(window_options(cx), cx, |window, cx| {
                cx.new(|cx| CubeSolverApp::new(shared, Arc::new(Min2PhaseSolver), window, cx))
            })
            .expect("failed to open window");
            cx.activate(true);
        });
}
