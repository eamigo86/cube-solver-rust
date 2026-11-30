use std::sync::{mpsc, Arc};
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::select::{Select, SelectEvent, SelectItem, SelectState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    h_flex, v_flex, ActiveTheme as _, Icon, IconName, IndexPath, Sizable as _, Theme, ThemeMode,
    TitleBar,
};
use gpui_kit::*;

use super::i18n::{self, Lang};
use super::result_screen::{ResultScreen, ScanAgain, SharedSolver};
use super::scan_screen::{ScanCompleted, ScanScreen};
use super::theme_choice::ThemeChoice;
use crate::application::camera_state::{CameraState, CameraStatus};
use crate::domain::color::Hsv;
use crate::infrastructure::camera::{
    list_cameras, request_access, start_capture, CameraInfo, CaptureHandle, Shared,
};

const POLL_INTERVAL: Duration = Duration::from_millis(50);

type CameraSelect = Entity<SelectState<Vec<CameraChoice>>>;

#[derive(Clone)]
struct CameraChoice {
    index: u32,
    name: SharedString,
}

impl SelectItem for CameraChoice {
    type Value = u32;

    fn title(&self) -> SharedString {
        self.name.clone()
    }

    fn value(&self) -> &u32 {
        &self.index
    }
}

impl From<CameraInfo> for CameraChoice {
    fn from(info: CameraInfo) -> Self {
        Self {
            index: info.index,
            name: info.name.into(),
        }
    }
}

enum Event {
    Cameras(Result<Vec<CameraInfo>, String>),
    Camera {
        generation: u64,
        result: Result<(u32, u32), String>,
    },
}

pub fn window_options(cx: &App) -> WindowOptions {
    let titlebar = TitlebarOptions {
        title: Some(i18n::APP_TITLE.into()),
        ..TitleBar::title_bar_options()
    };
    // Tall enough for the scan panel's three rows of progress faces plus the tip.
    let window_size = size(px(1200.), px(900.));
    WindowOptions {
        titlebar: Some(titlebar),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            window_size,
            cx,
        ))),
        window_min_size: Some(window_size),
        ..TitleBar::window_options()
    }
}

pub struct CubeSolverApp {
    lang: Lang,
    theme: ThemeChoice,
    camera: CameraState,
    shared: Arc<Shared>,
    capture: Option<CaptureHandle>,
    scan: Entity<ScanScreen>,
    solver: SharedSolver,
    result: Option<(Entity<ResultScreen>, Subscription)>,
    select: CameraSelect,
    events: mpsc::Sender<Event>,
    _subscriptions: Vec<Subscription>,
}

impl CubeSolverApp {
    pub fn new(
        shared: Arc<Shared>,
        solver: SharedSolver,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (events, inbox) = mpsc::channel();
        let select = cx.new(|cx| SelectState::new(Vec::new(), None, window, cx));
        let scan = cx.new(|cx| ScanScreen::new(shared.clone(), cx));
        let subscriptions = vec![
            cx.observe_window_appearance(window, |this, window, cx| this.apply_theme(window, cx)),
            cx.subscribe_in(
                &scan,
                window,
                |this, _, event: &ScanCompleted, window, cx| this.show_result(event.0, window, cx),
            ),
            cx.subscribe_in(
                &select,
                window,
                |this, _, event: &SelectEvent<_>, window, cx| {
                    if let SelectEvent::Confirm(Some(index)) = event {
                        this.switch_camera(*index, cx);
                        this.scan.read(cx).focus_handle().focus(window, cx);
                    }
                },
            ),
        ];
        let mut app = Self {
            lang: Lang::En,
            theme: ThemeChoice::default(),
            camera: CameraState::default(),
            shared,
            capture: None,
            scan,
            solver,
            result: None,
            select,
            events,
            _subscriptions: subscriptions,
        };
        app.apply_theme(window, cx);
        app.discover_cameras();
        app.poll_events(inbox, window, cx);
        app
    }

    fn show_result(&mut self, samples: [[Hsv; 9]; 6], window: &mut Window, cx: &mut Context<Self>) {
        let (solver, lang) = (self.solver.clone(), self.lang);
        let result = cx.new(|cx| ResultScreen::new(samples, solver, lang, cx));
        let subscription =
            cx.subscribe_in(&result, window, |this, _, _: &ScanAgain, window, cx| {
                this.result = None;
                this.scan.update(cx, |scan, cx| scan.restart(cx));
                this.scan.read(cx).focus_handle().focus(window, cx);
                cx.notify();
            });
        result.read(cx).focus_handle().focus(window, cx);
        self.result = Some((result, subscription));
        cx.notify();
    }

    fn discover_cameras(&self) {
        let events = self.events.clone();
        std::thread::spawn(move || {
            let cameras = if request_access() {
                list_cameras()
            } else {
                Err("camera access not granted".to_string())
            };
            let _ = events.send(Event::Cameras(cameras));
        });
    }

    fn poll_events(&self, inbox: mpsc::Receiver<Event>, window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(POLL_INTERVAL).await;
            let alive = this.update_in(cx, |this, window, cx| {
                while let Ok(event) = inbox.try_recv() {
                    this.handle(event, window, cx);
                }
            });
            if alive.is_err() {
                break;
            }
        })
        .detach();
    }

    fn handle(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            Event::Cameras(Ok(cameras)) if !cameras.is_empty() => {
                let first = cameras[0].index;
                let choices: Vec<CameraChoice> = cameras.into_iter().map(Into::into).collect();
                self.select.update(cx, |select, cx| {
                    select.set_items(choices, window, cx);
                    select.set_selected_index(Some(IndexPath::new(0)), window, cx);
                });
                self.switch_camera(first, cx);
            }
            Event::Cameras(result) => {
                let reason = result.err().unwrap_or_else(|| "no camera found".into());
                let attempt = self.camera.begin(0);
                self.camera_resolved(attempt, Err(reason), window, cx);
            }
            Event::Camera { generation, result } => {
                self.camera_resolved(generation, result, window, cx)
            }
        }
    }

    fn camera_resolved(
        &mut self,
        generation: u64,
        result: Result<(u32, u32), String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(reason) = &result {
            eprintln!("camera unavailable: {reason}");
        }
        if !self.camera.resolve(generation, result) {
            return;
        }
        let res = match self.camera.status() {
            CameraStatus::Live { width, height } => Some((*width, *height)),
            _ => None,
        };
        self.scan.update(cx, |scan, cx| scan.set_camera(res, cx));
        if res.is_some() {
            self.scan.read(cx).focus_handle().focus(window, cx);
        }
        cx.notify();
    }

    fn switch_camera(&mut self, index: u32, cx: &mut Context<Self>) {
        if !self.camera.wants_switch_to(index) {
            return;
        }
        let generation = self.camera.begin(index);
        self.scan.update(cx, |scan, cx| scan.set_camera(None, cx));
        let events = self.events.clone();
        self.capture = Some(start_capture(
            index,
            self.shared.clone(),
            self.capture.take(),
            move |result| {
                let _ = events.send(Event::Camera { generation, result });
            },
        ));
        cx.notify();
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let system_dark = ThemeMode::from(window.appearance()).is_dark();
        let mode = if self.theme.resolve(system_dark) {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.theme = self.theme.toggled(cx.theme().is_dark());
        self.apply_theme(window, cx);
    }

    fn title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang;
        let dark = cx.theme().is_dark();
        let theme_icon = if dark { IconName::Sun } else { IconName::Moon };
        TitleBar::new()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(i18n::APP_TITLE),
            )
            .child(
                h_flex()
                    .gap_2()
                    .pr_2()
                    .child(
                        Select::new(&self.select)
                            .small()
                            .w(px(240.))
                            .title_prefix(format!("{}: ", i18n::camera_selector_label(lang)))
                            .placeholder(i18n::camera_selector_label(lang))
                            .disabled(self.select.read(cx).selected_value().is_none()),
                    )
                    .child(
                        Button::new("language")
                            .ghost()
                            .small()
                            .label(lang.toggled().code())
                            .tooltip(i18n::language_toggle_tooltip(lang))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.lang = this.lang.toggled();
                                let lang = this.lang;
                                this.scan.update(cx, |scan, cx| scan.set_lang(lang, cx));
                                if let Some((result, _)) = &this.result {
                                    result.update(cx, |result, cx| result.set_lang(lang, cx));
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("theme")
                            .ghost()
                            .small()
                            .icon(theme_icon)
                            .tooltip(i18n::theme_toggle_tooltip(lang, dark))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.toggle_theme(window, cx)),
                            ),
                    ),
            )
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let muted = cx.theme().muted_foreground;
        if let Some((result, _)) = &self.result {
            return result.clone().into_any_element();
        }
        match self.camera.status() {
            CameraStatus::Starting => v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_3()
                .child(Spinner::new().large())
                .child(div().text_color(muted).child(i18n::camera_starting(lang)))
                .into_any_element(),
            CameraStatus::Unavailable(reason) => v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_2()
                .px_6()
                .child(
                    Icon::new(IconName::TriangleAlert)
                        .size_8()
                        .text_color(muted),
                )
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::camera_unavailable(lang)),
                )
                .child(
                    div()
                        .max_w(px(480.))
                        .text_center()
                        .text_color(muted)
                        .child(i18n::camera_unavailable_hint(lang)),
                )
                .child(div().text_xs().text_color(muted).child(reason.clone()))
                .into_any_element(),
            CameraStatus::Live { .. } => self.scan.clone().into_any_element(),
        }
    }
}

impl Render for CubeSolverApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (background, foreground) = (theme.background, theme.foreground);
        v_flex()
            .size_full()
            .bg(background)
            .text_color(foreground)
            .child(self.title_bar(cx))
            .child(div().flex_1().min_h_0().child(self.body(cx)))
    }
}
