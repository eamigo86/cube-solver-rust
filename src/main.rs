use std::sync::{mpsc, Arc};
use std::time::Duration;

use cube_solver::infrastructure::camera::{capture, Shared};
use cube_solver::ui::preview::Preview;
use gpui_kit::*;
use nokhwa::utils::ApiBackend;

fn die(msg: impl std::fmt::Display) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(1)
}

fn main() {
    // macOS camera authorization: wait for the permission callback before touching the camera.
    let (tx, rx) = mpsc::channel();
    nokhwa::nokhwa_initialize(move |ok| {
        let _ = tx.send(ok);
    });
    if !rx.recv_timeout(Duration::from_secs(60)).unwrap_or(false) {
        die("camera access not granted (check System Settings > Privacy & Security > Camera)");
    }
    let cameras = nokhwa::query(ApiBackend::Auto)
        .unwrap_or_else(|e| die(format!("cannot list cameras: {e}")));
    for c in &cameras {
        println!("camera {}: {}", c.index(), c.human_name());
    }
    let index: u32 = std::env::var("CAMERA_INDEX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let shared = Arc::new(Shared::default());
    let (ready_tx, ready_rx) = mpsc::channel();
    let s = shared.clone();
    std::thread::spawn(move || capture(index, s, ready_tx));
    let res = match ready_rx.recv() {
        Ok(Ok(res)) => res,
        Ok(Err(e)) => die(format!("cannot open camera {index}: {e}")),
        Err(_) => die(format!("camera {index} capture thread died")),
    };

    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|cx| Preview::new(shared, res, cx))
        })
        .expect("failed to open window");
        cx.activate(true);
    });
}
