use std::collections::VecDeque;
use std::time::Instant;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Disableable as _, Icon, Sizable as _};
use gpui_kit::*;

use super::cube3d::{build_scene, project_scene, Camera};
use super::geometry::Rect;
use super::i18n::{self, Lang};
use super::palette::rgb_color;
use super::turn_clock::TurnClock;
use crate::application::solution::Path;
use crate::application::speed::AnimationSpeed;
use crate::domain::cube_state::CubeState;
use crate::domain::moves::Move;

const PANEL_MIN_HEIGHT: f32 = 320.0;
const PANEL_RADIUS: f32 = 12.0;
const CONTROLS_BAND: f32 = 64.0;
const SLIDER_WIDTH: f32 = 180.0;
const SPEED_LABEL_WIDTH: f32 = 36.0;

struct Animation {
    queue: VecDeque<Move>,
    clock: TurnClock,
    last_tick: Instant,
}

pub enum CubeEvent {
    TogglePlay,
    /// The animation queue ran dry.
    Drained,
}

pub struct CubeView {
    lang: Lang,
    state: CubeState,
    camera: Camera,
    animation: Option<Animation>,
    speed: AnimationSpeed,
    speed_slider: Entity<SliderState>,
    playing: bool,
    can_play: bool,
    last_drag: Option<Point<Pixels>>,
    _speed_subscription: Subscription,
}

impl CubeView {
    pub fn new(state: CubeState, cx: &mut Context<Self>) -> Self {
        let speed = AnimationSpeed::default();
        let speed_slider = cx.new(|_| {
            SliderState::new()
                .min(AnimationSpeed::MIN)
                .max(AnimationSpeed::MAX)
                .step(AnimationSpeed::STEP)
                .default_value(speed.value())
        });
        let _speed_subscription =
            cx.subscribe(&speed_slider, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.speed = AnimationSpeed::new(value.end());
                    cx.notify();
                }
            });
        Self {
            lang: Lang::En,
            state,
            camera: Camera::default(),
            animation: None,
            speed,
            speed_slider,
            playing: false,
            can_play: false,
            last_drag: None,
            _speed_subscription,
        }
    }

    pub fn set_play_state(&mut self, playing: bool, can_play: bool, cx: &mut Context<Self>) {
        self.playing = playing;
        self.can_play = can_play;
        cx.notify();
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

    /// Turns the quarters of `path`. If a turn is in flight and `path.from` is where the
    /// running queue ends, the queue keeps going into `path` without a snap; otherwise it is
    /// replaced and starts from `path.from`.
    pub fn play(&mut self, path: Path, cx: &mut Context<Self>) {
        if let Some(animation) = self.animation.as_mut() {
            let mut end = self.state.clone();
            for &mv in &animation.queue {
                end.apply(mv);
            }
            if end == path.from {
                animation.queue.extend(path.turns);
                cx.notify();
                return;
            }
        }
        self.state = path.from;
        self.animation = Some(Animation {
            queue: path.turns.into(),
            clock: TurnClock::default(),
            last_tick: Instant::now(),
        });
        cx.notify();
    }

    /// The in-flight quarter turn and its linear progress; lands finished turns using the live
    /// speed.
    fn progress(&mut self, cx: &mut Context<Self>) -> Option<(Move, f32)> {
        let speed = self.speed;
        let animation = self.animation.as_mut()?;
        let now = Instant::now();
        animation.clock.advance(
            now - std::mem::replace(&mut animation.last_tick, now),
            speed,
        );
        for _ in 0..animation.clock.take_completed() {
            let Some(done) = animation.queue.pop_front() else {
                break;
            };
            self.state.apply(done);
        }
        let Some(&mv) = animation.queue.front() else {
            self.animation = None;
            cx.emit(CubeEvent::Drained);
            return None;
        };
        Some((mv, animation.clock.progress()))
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        if self.last_drag.take().is_some() {
            cx.notify();
        }
    }
}

impl EventEmitter<CubeEvent> for CubeView {}

impl Render for CubeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = self.progress(cx);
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
                    h: f32::from(bounds.size.height) - CONTROLS_BAND,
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
                // Only a press on the cube itself starts a drag; the controls swallow theirs.
                if let Some(last) = this.last_drag.as_mut() {
                    let delta = event.position - std::mem::replace(last, event.position);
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
                v_flex()
                    .absolute()
                    .bottom(px(8.))
                    .left_0()
                    .right_0()
                    .items_center()
                    .gap_1()
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("play-pause")
                                    .small()
                                    .icon(Icon::new(if self.playing {
                                        IconName::Pause
                                    } else {
                                        IconName::Play
                                    }))
                                    .label(if self.playing {
                                        i18n::pause_label(self.lang)
                                    } else {
                                        i18n::play_label(self.lang)
                                    })
                                    .disabled(!self.playing && !self.can_play)
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(CubeEvent::TogglePlay);
                                    })),
                            )
                            // gpui-kit's Slider is `flex_1`: it needs a sized parent or it
                            // collapses to its thumb inside a content-sized row.
                            .child(
                                div().w(px(SLIDER_WIDTH)).child(
                                    Slider::new(&self.speed_slider)
                                        .accessibility_label(i18n::speed_label(self.lang)),
                                ),
                            )
                            .child(
                                div()
                                    .w(px(SPEED_LABEL_WIDTH))
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.speed.label()),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(hint_color)
                            .child(i18n::drag_hint(self.lang)),
                    ),
            )
    }
}
