mod frame;

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use gpui_kit::*;
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType,
};
use nokhwa::Camera;

/// Latest converted frame (stale ones are overwritten) plus a frame counter.
#[derive(Default)]
struct Shared {
    latest: Mutex<Option<Arc<RenderImage>>>,
    frames: AtomicU64,
}

struct Preview {
    shared: Arc<Shared>,
    res: (u32, u32),
    image: Option<Arc<RenderImage>>,
    ui_frames: u64,
    hud: String,
}

/// Tries 1280x720@30 in each decodable pixel format, then the best 30 fps mode.
fn open_camera(index: u32) -> Result<Camera, String> {
    let ask = |t| RequestedFormat::new::<RgbFormat>(t);
    let mut requests: Vec<_> = [FrameFormat::MJPEG, FrameFormat::YUYV, FrameFormat::NV12]
        .into_iter()
        .map(|f| RequestedFormatType::Closest(CameraFormat::new_from(1280, 720, f, 30)))
        .collect();
    requests.push(RequestedFormatType::HighestFrameRate(30));
    let mut last_err = String::new();
    for t in requests {
        match Camera::new(CameraIndex::Index(index), ask(t)) {
            Ok(cam) => return Ok(cam),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

/// Runs on its own thread because `Camera` is not `Send`.
fn capture(index: u32, shared: Arc<Shared>, ready: mpsc::Sender<Result<(u32, u32), String>>) {
    let mut cam = match open_camera(index).and_then(|mut c| {
        c.open_stream().map_err(|e| e.to_string())?;
        Ok(c)
    }) {
        Ok(c) => c,
        Err(e) => return drop(ready.send(Err(e))),
    };
    let res = cam.resolution();
    let _ = ready.send(Ok((res.width(), res.height())));
    println!("camera format: {}", cam.camera_format());
    while let Ok(buf) = cam.frame() {
        let Ok(rgb) = buf.decode_image::<RgbFormat>() else {
            continue;
        };
        let (w, h) = (rgb.width(), rgb.height());
        let bgra = frame::rgb_to_bgra_mirrored(rgb.as_raw(), w as usize, h as usize);
        let Some(buffer) = image::RgbaImage::from_raw(w, h, bgra) else {
            continue;
        };
        // GPUI's RenderImage expects BGRA bytes; the Rgba type is just a container.
        let img = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
        *shared.latest.lock().unwrap() = Some(img);
        shared.frames.fetch_add(1, Relaxed);
    }
}

impl Preview {
    fn new(shared: Arc<Shared>, res: (u32, u32), cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            let (mut seen, mut cam0, mut ui0, mut t0) = (0, 0, 0, Instant::now());
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(5))
                    .await;
                let alive = this.update(cx, |p, cx| {
                    let n = p.shared.frames.load(Relaxed);
                    if n != seen {
                        seen = n;
                        cx.notify();
                    }
                    let dt = t0.elapsed().as_secs_f64();
                    if dt >= 1.0 {
                        let (cam, ui) = ((n - cam0) as f64 / dt, (p.ui_frames - ui0) as f64 / dt);
                        p.hud = format!(
                            "camera {cam:.1} fps | ui {ui:.1} fps | {}x{}",
                            p.res.0, p.res.1
                        );
                        println!(
                            "fps camera={cam:.1} ui={ui:.1} res={}x{} frames={n}",
                            p.res.0, p.res.1
                        );
                        (cam0, ui0, t0) = (n, p.ui_frames, Instant::now());
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            shared,
            res,
            image: None,
            ui_frames: 0,
            hud: String::new(),
        }
    }
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if let Some(new) = self.shared.latest.lock().unwrap().take() {
            // Release the previous frame's GPU atlas entry, otherwise the atlas grows per frame.
            if let Some(old) = self.image.replace(new) {
                let _ = window.drop_image(old);
            }
        }
        self.ui_frames += 1;

        let vp = window.viewport_size();
        let (vw, vh) = (f32::from(vp.width), f32::from(vp.height));
        let (iw, ih) = (self.res.0 as f32, self.res.1 as f32);
        let scale = (vw / iw).min(vh / ih);
        let (dw, dh) = (iw * scale, ih * scale);
        let (left, top) = ((vw - dw) / 2.0, (vh - dh) / 2.0);
        let side = 0.4 * dw.min(dh);
        let (gx, gy) = (left + (dw - side) / 2.0, top + (dh - side) / 2.0);

        let line = || div().absolute().bg(white());
        let mut grid = div()
            .absolute()
            .left(px(gx))
            .top(px(gy))
            .size(px(side))
            .border_2()
            .border_color(white());
        for k in 1..3 {
            let off = side * k as f32 / 3.0 - 1.0;
            grid = grid
                .child(line().left(px(off)).top_0().w(px(2.0)).h_full())
                .child(line().top(px(off)).left_0().h(px(2.0)).w_full());
        }

        let mut root = div().relative().size_full().bg(black());
        if let Some(image) = &self.image {
            root = root.child(
                img(ImageSource::Render(image.clone()))
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(dw))
                    .h(px(dh)),
            );
        }
        root.child(grid).child(
            div()
                .absolute()
                .top_2()
                .left_2()
                .px_2()
                .bg(black().opacity(0.6))
                .text_color(white())
                .text_sm()
                .child(self.hud.clone()),
        )
    }
}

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
