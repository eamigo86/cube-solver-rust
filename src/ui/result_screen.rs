use std::sync::Arc;

use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::progress::Progress;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{
    h_flex, v_flex, ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _,
};
use gpui_kit::*;

use super::i18n::{self, Lang};
use super::mini_face::{classified_cells, mini_face};
use super::palette::{rgb_color, sticker_rgb};
use crate::application::solution::{notation, SolutionMode, SolveState, StepNav};
use crate::application::solve_cube::{solve_cube, CubeSolver, SolveOutcome};
use crate::domain::color::{CubeColor, Hsv};
use crate::domain::moves::Move;

const KEY_CONTEXT: &str = "ResultScreen";
const FACES_COLUMN_WIDTH: f32 = 304.0;
const FACE_CELL: f32 = 22.0;

actions!(result, [NextStep, PrevStep]);

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("right", NextStep, Some(KEY_CONTEXT)),
        KeyBinding::new("space", NextStep, Some(KEY_CONTEXT)),
        KeyBinding::new("left", PrevStep, Some(KEY_CONTEXT)),
    ]);
}

pub struct ScanAgain;

pub type SharedSolver = Arc<dyn CubeSolver + Send + Sync>;

pub struct ResultScreen {
    lang: Lang,
    faces: Option<[[CubeColor; 9]; 6]>,
    state: SolveState,
    mode: SolutionMode,
    nav: StepNav,
    copied: bool,
    focus: FocusHandle,
}

impl EventEmitter<ScanAgain> for ResultScreen {}

fn chip(color: CubeColor, size: f32, cx: &App) -> Div {
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded(px(4.))
        .bg(rgb_color(sticker_rgb(color)))
        .border_1()
        .border_color(cx.theme().border)
}

impl ResultScreen {
    /// Solves on the background executor, because the first solve builds the solver tables.
    pub fn new(
        samples: [[Hsv; 9]; 6],
        solver: SharedSolver,
        lang: Lang,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { solve_cube(&samples, &*solver) })
                .await;
            this.update(cx, |this, cx| this.finish(outcome, cx)).ok();
        })
        .detach();
        Self {
            lang,
            faces: None,
            state: SolveState::Solving,
            mode: SolutionMode::default(),
            nav: StepNav::new(0),
            copied: false,
            focus: cx.focus_handle(),
        }
    }

    pub fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    fn finish(&mut self, outcome: SolveOutcome, cx: &mut Context<Self>) {
        self.faces = Some(outcome.faces);
        self.state = SolveState::from_result(outcome.moves);
        if let SolveState::Solved(moves) = &self.state {
            self.nav = StepNav::new(moves.len());
        }
        cx.notify();
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.mode != SolutionMode::Steps {
            return;
        }
        if forward {
            self.nav.next();
        } else {
            self.nav.prev();
        }
        cx.notify();
    }

    fn copy(&mut self, moves: &[Move], cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(notation(moves)));
        self.copied = true;
        cx.notify();
    }

    /// Keeps the arrow keys and Space bound to navigation after a click.
    fn refocus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn faces_column(&self, faces: &[[CubeColor; 9]; 6], cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let mut rows = v_flex().gap_2();
        for chunk in faces.chunks(3) {
            let mut row = h_flex().gap_2();
            for face in chunk {
                row = row.child(mini_face(&classified_cells(face), FACE_CELL, None, cx));
            }
            rows = rows.child(row);
        }
        v_flex()
            .w(px(FACES_COLUMN_WIDTH))
            .flex_shrink_0()
            .h_full()
            .p(px(24.))
            .gap_3()
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.muted_foreground)
                    .child(i18n::what_we_read(self.lang)),
            )
            .child(rows)
    }

    fn orientation_hint(&self, cx: &App) -> impl IntoElement {
        let (before, middle, after) = i18n::hold_cube(self.lang);
        let color = |color: CubeColor| {
            h_flex()
                .gap_1()
                .items_center()
                .child(chip(color, 14., cx))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::color_name(self.lang, color).to_uppercase()),
                )
        };
        h_flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .text_color(cx.theme().muted_foreground)
            .child(before)
            .child(color(CubeColor::Orange))
            .child(middle)
            .child(color(CubeColor::Yellow))
            .child(after)
    }

    fn mode_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang;
        h_flex().child(
            TabBar::new("solution-mode")
                .segmented()
                .selected_index(self.mode.index())
                .child(Tab::new().label(i18n::notation_tab(lang)))
                .child(Tab::new().label(i18n::steps_tab(lang)))
                .on_click(cx.listener(|this, index: &usize, window, cx| {
                    this.mode = SolutionMode::from_index(*index);
                    this.refocus(window, cx);
                    cx.notify();
                })),
        )
    }

    fn notation_view(&self, moves: &[Move], cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (badge_bg, mono) = (theme.secondary, theme.mono_font_family.clone());
        let badges = moves.iter().map(|mv| {
            div()
                .px_3()
                .py_1()
                .rounded(px(6.))
                .bg(badge_bg)
                .font_family(mono.clone())
                .text_lg()
                .child(mv.to_string())
        });
        let copy_label = if self.copied {
            i18n::copied_label(self.lang)
        } else {
            i18n::copy_label(self.lang)
        };
        let owned = moves.to_vec();
        v_flex()
            .gap_4()
            .items_start()
            .child(h_flex().flex_wrap().gap_2().children(badges))
            .child(
                Button::new("copy")
                    .label(copy_label)
                    .icon(if self.copied {
                        IconName::Check
                    } else {
                        IconName::Copy
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.copy(&owned, cx);
                        this.refocus(window, cx);
                    })),
            )
            .into_any_element()
    }

    fn steps_view(&self, moves: &[Move], cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let theme = cx.theme();
        let (muted, success, mono) = (
            theme.muted_foreground,
            theme.success,
            theme.mono_font_family.clone(),
        );
        let body = match moves.get(self.nav.index()) {
            Some(mv) => v_flex()
                .gap_3()
                .child(div().text_sm().text_color(muted).child(i18n::step_counter(
                    lang,
                    self.nav.index(),
                    self.nav.total(),
                )))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(chip(mv.face.center(), 36., cx))
                        .child(
                            div()
                                .text_2xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(i18n::turn_instruction(lang, *mv)),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .font_family(mono)
                        .child(mv.to_string()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(i18n::clockwise_hint(lang)),
                )
                .into_any_element(),
            None => h_flex()
                .gap_3()
                .items_center()
                .child(
                    Icon::new(IconName::CircleCheck)
                        .size_8()
                        .text_color(success),
                )
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::all_done(lang)),
                )
                .into_any_element(),
        };
        v_flex()
            .max_w(px(620.))
            .p_6()
            .gap_5()
            .rounded(px(12.))
            .border_1()
            .border_color(cx.theme().border)
            .child(body)
            .child(Progress::new("solution-progress").value(self.nav.percent()))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("prev")
                            .label(i18n::previous_label(lang))
                            .disabled(!self.nav.can_prev())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.step(false, cx);
                                this.refocus(window, cx);
                            })),
                    )
                    .child(
                        Button::new("next")
                            .primary()
                            .label(i18n::next_label(lang))
                            .disabled(!self.nav.can_next())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.step(true, cx);
                                this.refocus(window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn solution_view(&self, moves: &[Move], cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let mut view = v_flex().gap_5().child(
            div()
                .text_3xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::solved_headline(lang, moves.len())),
        );
        if moves.is_empty() {
            return view.into_any_element();
        }
        view = view
            .child(self.orientation_hint(cx))
            .child(self.mode_tabs(cx));
        view.child(match self.mode {
            SolutionMode::Notation => self.notation_view(moves, cx),
            SolutionMode::Steps => self.steps_view(moves, cx),
        })
        .into_any_element()
    }

    fn main_column(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang;
        let content = match &self.state {
            SolveState::Solving => div().into_any_element(),
            SolveState::Solved(moves) => self.solution_view(moves, cx),
            SolveState::Failed => Alert::warning("invalid-scan", i18n::invalid_scan_message(lang))
                .title(i18n::invalid_scan_title(lang))
                .max_w(px(560.))
                .into_any_element(),
        };
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(32.))
            .gap_5()
            .child(content)
            .child(div().flex_1())
            .child(
                h_flex().child(
                    Button::new("scan-again")
                        .primary()
                        .label(i18n::scan_again(lang))
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(ScanAgain))),
                ),
            )
    }

    fn solving(&self, cx: &App) -> AnyElement {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_3()
            .child(Spinner::new().large())
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(i18n::solving(self.lang)),
            )
            .into_any_element()
    }
}

impl Render for ResultScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = h_flex()
            .size_full()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &NextStep, _, cx| this.step(true, cx)))
            .on_action(cx.listener(|this, _: &PrevStep, _, cx| this.step(false, cx)));
        match (&self.state, self.faces) {
            (SolveState::Solving, _) | (_, None) => root.child(self.solving(cx)),
            (_, Some(faces)) => root
                .child(self.faces_column(&faces, cx))
                .child(self.main_column(cx)),
        }
    }
}
