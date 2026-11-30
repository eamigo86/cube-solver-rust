use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::*;

use super::geometry::{
    center_dot, fit_rect, grid_display_rect, preview_area, Rect, PANEL_WIDTH, PREVIEW_PADDING,
};
use super::palette::rgb_color;
use crate::infrastructure::camera::Shared;

const IMAGE_RADIUS: f32 = 12.0;

pub struct Preview {
    shared: Arc<Shared>,
    res: (u32, u32),
    image: Option<Arc<RenderImage>>,
    /// Expected color of the face center, drawn as a hint in the middle cell.
    hint: Option<[u8; 3]>,
}

impl Preview {
    pub fn new(
        shared: Arc<Shared>,
        res: (u32, u32),
        hint: Option<[u8; 3]>,
        cx: &mut Context<Self>,
    ) -> Self {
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
            hint,
        }
    }

    pub fn set_hint(&mut self, hint: Option<[u8; 3]>, cx: &mut Context<Self>) {
        self.hint = hint;
        cx.notify();
    }
}

/// White 2px lines over live video, so they stay white in both themes; the shadow keeps
/// them readable on bright scenes.
fn grid_overlay(grid: Rect, hint: Option<[u8; 3]>) -> Div {
    let line = || div().absolute().bg(white()).shadow_sm();
    let mut overlay = div()
        .absolute()
        .left(px(grid.x))
        .top(px(grid.y))
        .size(px(grid.w));
    for k in 0..=3 {
        let off = grid.w * k as f32 / 3.0 - 1.0;
        overlay = overlay
            .child(
                line()
                    .left(px(off))
                    .top(px(-1.0))
                    .w(px(2.0))
                    .h(px(grid.w + 2.0)),
            )
            .child(
                line()
                    .top(px(off))
                    .left(px(-1.0))
                    .h(px(2.0))
                    .w(px(grid.w + 2.0)),
            );
    }
    if let Some(rgb) = hint {
        let dot = center_dot(Rect {
            x: 0.0,
            y: 0.0,
            ..grid
        });
        overlay = overlay.child(
            div()
                .absolute()
                .left(px(dot.x))
                .top(px(dot.y))
                .size(px(dot.w))
                .rounded_full()
                .bg(rgb_color(rgb))
                .border_1()
                .border_color(black().opacity(0.5)),
        );
    }
    overlay
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(new) = self.shared.latest.lock().unwrap().take() {
            // Release the previous frame's GPU atlas entry, otherwise the atlas grows per frame.
            if let Some(old) = self.image.replace(new) {
                let _ = window.drop_image(old);
            }
        }

        let vp = window.viewport_size();
        let area = preview_area(
            (f32::from(vp.width), f32::from(vp.height)),
            f32::from(TITLE_BAR_HEIGHT),
            PANEL_WIDTH,
            PREVIEW_PADDING,
        );
        let cam = (self.res.0 as f32, self.res.1 as f32);
        let fit = fit_rect(area, cam);
        let local = Rect {
            x: 0.0,
            y: 0.0,
            ..fit
        };
        let grid = grid_display_rect(local, self.res);

        let mut root = div()
            .relative()
            .flex_shrink_0()
            .w(px(fit.w))
            .h(px(fit.h))
            .rounded(px(IMAGE_RADIUS))
            .overflow_hidden()
            .bg(cx.theme().secondary);
        if let Some(image) = &self.image {
            root = root.child(
                img(ImageSource::Render(image.clone()))
                    .size_full()
                    .rounded(px(IMAGE_RADIUS)),
            );
        }
        root.child(grid_overlay(grid, self.hint))
    }
}
