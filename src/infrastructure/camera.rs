use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use gpui_kit::RenderImage;
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType,
};
use nokhwa::Camera;

use super::frame;

/// Raw camera frame as RGB, before mirroring: what a face capture samples.
pub struct RawFrame {
    pub rgb: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Latest converted frame and latest raw frame (stale ones are overwritten) plus a frame counter.
#[derive(Default)]
pub struct Shared {
    pub latest: Mutex<Option<Arc<RenderImage>>>,
    pub raw: Mutex<Option<Arc<RawFrame>>>,
    pub frames: AtomicU64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraInfo {
    pub index: u32,
    pub name: String,
}

/// Blocks until the user answers the macOS camera prompt, so call it off the UI thread.
pub fn request_access() -> bool {
    let (tx, rx) = mpsc::channel();
    nokhwa::nokhwa_initialize(move |ok| {
        let _ = tx.send(ok);
    });
    rx.recv_timeout(Duration::from_secs(60)).unwrap_or(false)
}

pub fn list_cameras() -> Result<Vec<CameraInfo>, String> {
    let cameras = nokhwa::query(ApiBackend::Auto).map_err(|e| e.to_string())?;
    Ok(cameras
        .iter()
        .filter_map(|c| {
            Some(CameraInfo {
                index: c.index().as_index().ok()?,
                name: c.human_name(),
            })
        })
        .collect())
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

/// A capture thread that exits, and releases the camera, once told to stop.
pub struct CaptureHandle {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl CaptureHandle {
    fn spawn(work: impl FnOnce(&AtomicBool) + Send + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        Self {
            stop,
            thread: Some(std::thread::spawn(move || work(&flag))),
        }
    }

    pub fn stop_and_join(mut self) {
        self.stop.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for CaptureHandle {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

/// Runs on its own thread because `Camera` is not `Send`. `previous` is stopped first so
/// two threads never hold the camera at once. `on_result` reports the open outcome with
/// the resolution, and an error again if the stream dies on its own.
pub fn start_capture(
    index: u32,
    shared: Arc<Shared>,
    previous: Option<CaptureHandle>,
    on_result: impl Fn(Result<(u32, u32), String>) + Send + 'static,
) -> CaptureHandle {
    CaptureHandle::spawn(move |stop| {
        if let Some(previous) = previous {
            previous.stop_and_join();
        }
        *shared.latest.lock().unwrap() = None;
        *shared.raw.lock().unwrap() = None;
        capture(index, &shared, stop, on_result);
    })
}

fn capture(
    index: u32,
    shared: &Shared,
    stop: &AtomicBool,
    on_result: impl Fn(Result<(u32, u32), String>),
) {
    let mut cam = match open_camera(index).and_then(|mut c| {
        c.open_stream().map_err(|e| e.to_string())?;
        Ok(c)
    }) {
        Ok(c) => c,
        Err(e) => return on_result(Err(e)),
    };
    let res = cam.resolution();
    on_result(Ok((res.width(), res.height())));
    while !stop.load(Relaxed) {
        let Ok(buf) = cam.frame() else {
            break;
        };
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
        *shared.raw.lock().unwrap() = Some(Arc::new(RawFrame {
            rgb: rgb.into_raw(),
            width: w,
            height: h,
        }));
        shared.frames.fetch_add(1, Relaxed);
    }
    if !stop.load(Relaxed) {
        on_result(Err("camera stream stopped".into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn spin_until_stopped(stop: &AtomicBool) {
        while !stop.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn stop_and_join_waits_for_the_worker_to_finish() {
        let finished = Arc::new(AtomicBool::new(false));
        let flag = finished.clone();
        let handle = CaptureHandle::spawn(move |stop| {
            spin_until_stopped(stop);
            flag.store(true, Relaxed);
        });
        handle.stop_and_join();
        assert!(finished.load(Relaxed));
    }

    #[test]
    fn dropping_the_handle_signals_the_worker_to_stop() {
        let (tx, rx) = mpsc::channel();
        let handle = CaptureHandle::spawn(move |stop| {
            spin_until_stopped(stop);
            let _ = tx.send(());
        });
        drop(handle);
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok());
    }
}
