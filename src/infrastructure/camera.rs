use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};

use gpui_kit::RenderImage;
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;

use super::frame;

/// Latest converted frame (stale ones are overwritten) plus a frame counter.
#[derive(Default)]
pub struct Shared {
    pub latest: Mutex<Option<Arc<RenderImage>>>,
    pub frames: AtomicU64,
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
pub fn capture(index: u32, shared: Arc<Shared>, ready: mpsc::Sender<Result<(u32, u32), String>>) {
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
