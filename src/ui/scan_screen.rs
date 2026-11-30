use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::{
    h_flex, v_flex, ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _,
};
use gpui_kit::*;

use super::geometry::{panel_content_width, PANEL_PADDING, PANEL_WIDTH};
use super::i18n::{self, Lang};
use super::mini_face::{fitted_cell, mini_face, progress_faces, FaceProgress};
use super::palette::{rgb_color, sticker_rgb};
use super::preview::Preview;
use crate::application::scan_session::{CapturedFace, ScanSession};
use crate::domain::color::{CubeColor, Hsv};
use crate::domain::cube::SCAN_SEQUENCE;
use crate::infrastructure::camera::Shared;

const KEY_CONTEXT: &str = "ScanScreen";
const PROGRESS_COLUMNS: usize = 2;
const PROGRESS_GAP: f32 = 8.0;

actions!(scan, [Capture]);

pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("space", Capture, Some(KEY_CONTEXT))]);
}

/// Emitted once all six faces are captured; carries the HSV grids in scan order.
pub struct ScanCompleted(pub [[Hsv; 9]; 6]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanControls {
    pub can_capture: bool,
    pub can_undo: bool,
    pub can_restart: bool,
}

impl ScanControls {
    pub fn of(session: &ScanSession) -> Self {
        let started = !session.captured().is_empty();
        Self {
            can_capture: !session.is_complete(),
            can_undo: started,
            can_restart: started,
        }
    }
}

pub struct ScanScreen {
    lang: Lang,
    session: ScanSession,
    shared: Arc<Shared>,
    preview: Option<Entity<Preview>>,
    focus: FocusHandle,
}

impl EventEmitter<ScanCompleted> for ScanScreen {}

impl ScanScreen {
    pub fn new(shared: Arc<Shared>, cx: &mut Context<Self>) -> Self {
        Self {
            lang: Lang::En,
            session: ScanSession::default(),
            shared,
            preview: None,
            focus: cx.focus_handle(),
        }
    }

    pub fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }

    /// `Some(resolution)` while a camera is live; the scan progress survives camera changes.
    pub fn set_camera(&mut self, res: Option<(u32, u32)>, cx: &mut Context<Self>) {
        let (shared, hint) = (self.shared.clone(), self.center_hint());
        self.preview = res.map(|res| cx.new(|cx| Preview::new(shared, res, hint, cx)));
        cx.notify();
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    fn center_hint(&self) -> Option<[u8; 3]> {
        self.session.current_step().map(|s| sticker_rgb(s.center))
    }

    fn session_changed(&mut self, cx: &mut Context<Self>) {
        let hint = self.center_hint();
        if let Some(preview) = &self.preview {
            preview.update(cx, |p, cx| p.set_hint(hint, cx));
        }
        cx.notify();
    }

    fn capture(&mut self, cx: &mut Context<Self>) {
        if !ScanControls::of(&self.session).can_capture {
            return;
        }
        let Some(frame) = self.shared.raw.lock().unwrap().clone() else {
            return;
        };
        let (w, h) = (frame.width as usize, frame.height as usize);
        self.session
            .capture(CapturedFace::from_frame(&frame.rgb, w, h));
        self.session_changed(cx);
        if let Some(samples) = self.session.samples() {
            cx.emit(ScanCompleted(samples));
        }
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        self.session.undo();
        self.session_changed(cx);
    }

    pub fn restart(&mut self, cx: &mut Context<Self>) {
        self.session.restart();
        self.session_changed(cx);
    }

    fn info_row(&self, label: &'static str, color: CubeColor, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        h_flex()
            .gap_3()
            .items_center()
            .child(
                div()
                    .w(px(56.))
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(label),
            )
            .child(
                div()
                    .size(px(18.))
                    .rounded(px(4.))
                    .bg(rgb_color(sticker_rgb(color)))
                    .border_1()
                    .border_color(theme.border),
            )
            .child(div().text_sm().child(i18n::color_name(self.lang, color)))
    }

    fn progress(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let faces = progress_faces(self.session.captured());
        let cell = fitted_cell(panel_content_width(), PROGRESS_COLUMNS, PROGRESS_GAP);
        let mut rows = v_flex().gap(px(PROGRESS_GAP));
        for chunk in faces.chunks(PROGRESS_COLUMNS) {
            let mut row = h_flex().justify_between();
            for face in chunk {
                let ring = (face.state == FaceProgress::Current).then_some(theme.primary);
                row = row.child(mini_face(&face.cells, cell, ring, cx));
            }
            rows = rows.child(row);
        }
        rows
    }

    /// Refocusing after a click keeps Space bound to Capture instead of re-pressing the button.
    fn refocus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn actions(&self, controls: ScanControls, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        if !self.session.is_complete() {
            return v_flex()
                .gap_3()
                .child(
                    Button::new("capture")
                        .primary()
                        .large()
                        .w_full()
                        .label(i18n::capture_label(lang))
                        .child(Kbd::label(i18n::capture_key_hint(lang)))
                        .disabled(!controls.can_capture)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.capture(cx);
                            this.refocus(window, cx);
                        })),
                )
                .child(self.undo_restart(controls, cx))
                .into_any_element();
        }
        v_flex()
            .gap_3()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(i18n::all_captured(lang)),
            )
            .child(self.undo_restart(controls, cx))
            .into_any_element()
    }

    fn undo_restart(&self, controls: ScanControls, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_2()
            .child(div().flex_1().child(self.undo_button(controls, cx)))
            .child(div().flex_1().child(self.restart_button(controls, cx)))
    }

    /// Foreground-colored border and text: high contrast in both light and dark themes.
    fn strong_outline(cx: &App) -> ButtonCustomVariant {
        let foreground = cx.theme().foreground;
        ButtonCustomVariant::new(cx)
            .color(foreground)
            .foreground(foreground)
            .hover(foreground.opacity(0.3))
            .active(foreground.opacity(0.4))
    }

    fn undo_button(&self, controls: ScanControls, cx: &mut Context<Self>) -> Button {
        Button::new("undo")
            .custom(Self::strong_outline(cx))
            .w_full()
            .icon(Icon::new(IconName::Undo2))
            .label(i18n::undo_label(self.lang))
            .disabled(!controls.can_undo)
            .on_click(cx.listener(|this, _, window, cx| {
                this.undo(cx);
                this.refocus(window, cx);
            }))
    }

    fn restart_button(&self, controls: ScanControls, cx: &mut Context<Self>) -> Button {
        Button::new("restart")
            .custom(Self::strong_outline(cx))
            .w_full()
            .icon(Icon::new(IconName::RefreshCw))
            .label(i18n::restart_label(self.lang))
            .disabled(!controls.can_restart)
            .on_click(cx.listener(|this, _, window, cx| {
                this.restart(cx);
                this.refocus(window, cx);
            }))
    }

    fn panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang;
        let controls = ScanControls::of(&self.session);
        let theme = cx.theme();
        let (muted, border) = (theme.muted_foreground, theme.border);
        let mut panel = v_flex().min_h_full().w_full().p(px(PANEL_PADDING)).gap_5();
        if let Some(step) = self.session.current_step() {
            let index = self.session.captured().len();
            panel = panel
                .child(div().text_sm().text_color(muted).child(i18n::step_header(
                    lang,
                    index,
                    SCAN_SEQUENCE.len(),
                )))
                .child(
                    div()
                        .text_size(px(17.))
                        .line_height(relative(1.4))
                        .child(i18n::scan_instruction(lang, step)),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(self.info_row(i18n::center_label(lang), step.center, cx))
                        .child(self.info_row(i18n::top_label(lang), step.top, cx)),
                );
        }
        let panel = panel
            .child(self.actions(controls, cx))
            .child(self.progress(cx))
            .child(div().flex_1())
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(i18n::lighting_tip(lang)),
            );
        div()
            .id("scan-panel")
            .w(px(PANEL_WIDTH))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .border_l_1()
            .border_color(border)
            .child(panel)
    }
}

impl Render for ScanScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.panel(cx);
        h_flex()
            .size_full()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Capture, _, cx| this.capture(cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p(px(super::geometry::PREVIEW_PADDING))
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(self.preview.clone()),
            )
            .child(panel)
    }
}

#[cfg(test)]
mod tests {
    use super::ScanControls;
    use crate::application::scan_session::{CapturedFace, ScanSession};

    fn session(n: usize) -> ScanSession {
        let mut s = ScanSession::default();
        for _ in 0..n {
            s.capture(CapturedFace::from_swatches([[0; 3]; 9]));
        }
        s
    }

    #[test]
    fn a_fresh_scan_can_capture_but_not_undo_or_restart() {
        let c = ScanControls::of(&session(0));
        assert_eq!(
            (c.can_capture, c.can_undo, c.can_restart),
            (true, false, false)
        );
    }

    #[test]
    fn a_partial_scan_enables_everything() {
        let c = ScanControls::of(&session(3));
        assert_eq!(
            (c.can_capture, c.can_undo, c.can_restart),
            (true, true, true)
        );
    }

    #[test]
    fn a_complete_scan_cannot_capture_more() {
        let c = ScanControls::of(&session(6));
        assert_eq!(
            (c.can_capture, c.can_undo, c.can_restart),
            (false, true, true)
        );
    }
}
