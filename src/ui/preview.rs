use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::*;

use crate::domain::sampling::grid_rect;
use crate::infrastructure::camera::Shared;

pub struct Preview {
    shared: Arc<Shared>,
    res: (u32, u32),
    image: Option<Arc<RenderImage>>,
}

impl Preview {
    pub fn new(shared: Arc<Shared>, res: (u32, u32), cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            let mut seen = 0;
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
        }
    }
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(new) = self.shared.latest.lock().unwrap().take() {
            // Release the previous frame's GPU atlas entry, otherwise the atlas grows per frame.
            if let Some(old) = self.image.replace(new) {
                let _ = window.drop_image(old);
            }
        }

        // The title bar is the only chrome above the preview; the scan screen will measure its own area.
        let vp = window.viewport_size();
        let (vw, vh) = (f32::from(vp.width), f32::from(vp.height - TITLE_BAR_HEIGHT));
        let (iw, ih) = (self.res.0 as f32, self.res.1 as f32);
        let scale = (vw / iw).min(vh / ih);
        let (dw, dh) = (iw * scale, ih * scale);
        let (left, top) = ((vw - dw) / 2.0, (vh - dh) / 2.0);
        let g = grid_rect(self.res.0 as usize, self.res.1 as usize);
        let side = g.size as f32 * scale;
        let (gx, gy) = (left + g.x as f32 * scale, top + g.y as f32 * scale);

        // Overlay on live video, so it stays white in both themes.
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

        let mut root = div().relative().size_full().bg(cx.theme().secondary);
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
        root.child(grid)
    }
}
