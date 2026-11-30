use std::collections::VecDeque;
use std::time::Instant;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;

use super::cube3d::{build_scene, project_scene, turn_duration, Camera};
use super::geometry::Rect;
use super::i18n::{self, Lang};
use super::palette::rgb_color;
use crate::application::solution::Path;
use crate::domain::cube_state::CubeState;
use crate::domain::moves::Move;

const PANEL_MIN_HEIGHT: f32 = 320.0;
const PANEL_RADIUS: f32 = 12.0;
const HINT_BAND: f32 = 24.0;

struct Animation {
    queue: VecDeque<Move>,
    fast: bool,
    start: Instant,
}

pub struct CubeView {
    lang: Lang,
    state: CubeState,
    camera: Camera,
    animation: Option<Animation>,
    last_drag: Option<Point<Pixels>>,
}

impl CubeView {
    pub fn new(state: CubeState) -> Self {
        Self {
            lang: Lang::En,
            state,
            camera: Camera::default(),
            animation: None,
            last_drag: None,
        }
    }

    pub fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }

    /// Shows `state` immediately and cancels any running animation.
    pub fn set_state(&mut self, state: CubeState, cx: &mut Context<Self>) {
        self.state = state;
        self.animation = None;
        cx.notify();
    }

    /// Shows `path.from` and turns its quarters one after another. A running animation is
    /// replaced.
    pub fn play(&mut self, path: Path, cx: &mut Context<Self>) {
        self.state = path.from;
        self.animation = Some(Animation {
            queue: path.turns.into(),
            fast: path.fast,
            start: Instant::now(),
        });
        cx.notify();
    }

    /// The in-flight quarter turn and its linear progress; lands finished turns and starts the
    /// next queued one.
    fn progress(&mut self) -> Option<(Move, f32)> {
        let animation = self.animation.as_mut()?;
        let total = turn_duration(animation.fast);
        while animation.start.elapsed() >= total {
            let Some(done) = animation.queue.pop_front() else {
                break;
            };
            self.state.apply(done);
            animation.start += total;
        }
        let Some(&mv) = animation.queue.front() else {
            self.animation = None;
            return None;
        };
        Some((
            mv,
            animation.start.elapsed().as_secs_f32() / total.as_secs_f32(),
        ))
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        if self.last_drag.take().is_some() {
            cx.notify();
        }
    }
}

impl Render for CubeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = self.progress();
        let pieces = build_scene(&self.state, progress);
        if progress.is_some() {
            window.request_animation_frame();
        }
        let camera = self.camera;
        let theme = cx.theme();
        let hint_color = theme.muted_foreground;

        let scene = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let area = Rect {
                    x: f32::from(bounds.origin.x),
                    y: f32::from(bounds.origin.y),
                    w: f32::from(bounds.size.width),
                    h: f32::from(bounds.size.height) - HINT_BAND,
                };
                for polygon in project_scene(&pieces, camera, area) {
                    let mut points = polygon.points.iter().map(|&[x, y]| point(px(x), px(y)));
                    let mut builder = PathBuilder::fill();
                    builder.move_to(points.next().expect("polygon has vertices"));
                    for p in points {
                        builder.line_to(p);
                    }
                    builder.close();
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, rgb_color(polygon.rgb));
                    }
                }
            },
        )
        .size_full();

        div()
            .relative()
            .w_full()
            .flex_1()
            .min_h(px(PANEL_MIN_HEIGHT))
            .rounded(px(PANEL_RADIUS))
            .overflow_hidden()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            .cursor(if self.last_drag.is_some() {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.last_drag = Some(event.position);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button != Some(MouseButton::Left) {
                    return this.end_drag(cx);
                }
                if let Some(last) = this.last_drag.replace(event.position) {
                    let delta = event.position - last;
                    this.camera.drag(f32::from(delta.x), f32::from(delta.y));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| this.end_drag(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| this.end_drag(cx)),
            )
            .child(scene)
            .child(
                div()
                    .absolute()
                    .bottom(px(8.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .text_xs()
                    .text_color(hint_color)
                    .child(i18n::drag_hint(self.lang)),
            )
    }
}
