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

use super::cube_view::{CubeEvent, CubeView};
use super::i18n::{self, Lang};
use super::mini_face::{classified_cells, mini_face};
use super::palette::{rgb_color, sticker_rgb};
use crate::application::solution::{
    notation, ClickResult, Path, Playback, SolutionMode, SolveState,
};
use crate::application::solve_cube::{solve_cube, CubeSolver, SolveOutcome};
use crate::domain::color::{CubeColor, Hsv};
use crate::domain::cube_state::CubeState;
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
    playback: Option<Playback>,
    cube: Option<Entity<CubeView>>,
    _cube_subscription: Option<Subscription>,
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
            playback: None,
            cube: None,
            _cube_subscription: None,
            copied: false,
            focus: cx.focus_handle(),
        }
    }

    pub fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        if let Some(cube) = &self.cube {
            cube.update(cx, |cube, cx| cube.set_lang(lang, cx));
        }
        cx.notify();
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    fn finish(&mut self, outcome: SolveOutcome, cx: &mut Context<Self>) {
        self.faces = Some(outcome.faces);
        self.state = SolveState::from_result(outcome.moves);
        if let SolveState::Solved(moves) = &self.state {
            let initial = CubeState::from_facelets(&outcome.facelets);
            let playback = Playback::new(initial.clone(), moves.clone());
            let lang = self.lang;
            let cube = cx.new(|cx| {
                let mut cube = CubeView::new(initial, cx);
                cube.set_lang(lang, cx);
                cube.set_play_state(false, !moves.is_empty(), cx);
                cube
            });
            self._cube_subscription = Some(cx.subscribe(&cube, |this, _, event, cx| match event {
                CubeEvent::TogglePlay => this.toggle_play(cx),
                CubeEvent::Drained => this.advance(cx),
            }));
            self.cube = Some(cube);
            self.playback = Some(playback);
        }
        cx.notify();
    }

    fn play(&mut self, path: Option<Path>, cx: &mut Context<Self>) {
        if let Some(cube) = &self.cube {
            if let Some(path) = path {
                cube.update(cx, |cube, cx| cube.play(path, cx));
            }
            let (playing, can_play) = self
                .playback
                .as_ref()
                .map_or((false, false), |p| (p.is_playing(), p.upcoming().is_some()));
            cube.update(cx, |cube, cx| cube.set_play_state(playing, can_play, cx));
        }
        cx.notify();
    }

    fn toggle_play(&mut self, cx: &mut Context<Self>) {
        let path = self.playback.as_mut().and_then(Playback::toggle_play);
        self.play(path, cx);
    }

    fn advance(&mut self, cx: &mut Context<Self>) {
        let path = self.playback.as_mut().and_then(Playback::advance);
        self.play(path, cx);
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.mode != SolutionMode::Steps {
            return;
        }
        let Some(playback) = &mut self.playback else {
            return;
        };
        let path = if forward {
            playback.step_forward()
        } else {
            playback.step_back()
        };
        self.play(path, cx);
    }

    fn click_move(&mut self, index: usize, animate: bool, cx: &mut Context<Self>) {
        let Some(result) = self
            .playback
            .as_mut()
            .map(|playback| playback.click_move(index, animate))
        else {
            return;
        };
        let path = match result {
            ClickResult::Nothing => None,
            ClickResult::Jump(state) => {
                if let Some(cube) = &self.cube {
                    cube.update(cx, |cube, cx| cube.set_state(state, cx));
                }
                None
            }
            ClickResult::Animate(path) => Some(path),
        };
        self.play(path, cx);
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

    fn faces_column(
        &self,
        faces: &[[CubeColor; 9]; 6],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
            .child(
                h_flex().w_full().justify_center().pt_3().child(
                    Button::new("scan-again")
                        .primary()
                        .label(i18n::scan_again(self.lang))
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(ScanAgain))),
                ),
            )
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

    fn notation_view(&self, playback: &Playback, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (mono, muted, foreground) = (
            theme.mono_font_family.clone(),
            theme.muted_foreground,
            theme.foreground,
        );
        let (secondary, secondary_hover) = (theme.secondary, theme.secondary_hover);
        let (primary, primary_hover, on_primary) =
            (theme.primary, theme.primary_hover, theme.primary_foreground);
        let current = playback.current_move();
        let badges: Vec<_> = playback
            .moves()
            .iter()
            .enumerate()
            .map(|(index, mv)| {
                let (bg, hover, fg) = if current == Some(index) {
                    (primary, primary_hover, on_primary)
                } else if current.is_some_and(|played| index < played) {
                    (secondary, secondary_hover, muted)
                } else {
                    (secondary, secondary_hover, foreground)
                };
                div()
                    .id(("move", index))
                    .px_3()
                    .py_1()
                    .rounded(px(6.))
                    .bg(bg)
                    .text_color(fg)
                    .font_family(mono.clone())
                    .text_lg()
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .child(mv.to_string())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.click_move(index, false, cx);
                        this.refocus(window, cx);
                    }))
                    .on_aux_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        if event.is_right_click() {
                            this.click_move(index, true, cx);
                            this.refocus(window, cx);
                        }
                    }))
            })
            .collect();
        let copy_label = if self.copied {
            i18n::copied_label(self.lang)
        } else {
            i18n::copy_label(self.lang)
        };
        let owned = playback.moves().to_vec();
        v_flex()
            .gap_3()
            .items_start()
            .child(h_flex().flex_wrap().gap_2().children(badges))
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(i18n::click_move_hint(self.lang)),
            )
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

    fn steps_view(&self, playback: &Playback, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let theme = cx.theme();
        let (muted, success, mono) = (
            theme.muted_foreground,
            theme.success,
            theme.mono_font_family.clone(),
        );
        let nav = playback.nav();
        let card = playback
            .card_move()
            .map(|index| (index, playback.moves()[index]));
        let body = match card {
            Some((index, mv)) => v_flex()
                .gap_3()
                .child(div().text_sm().text_color(muted).child(i18n::step_counter(
                    lang,
                    index,
                    nav.total(),
                )))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(chip(mv.face.center(), 36., cx))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_2xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(i18n::turn_instruction(lang, mv)),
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
            .w_full()
            .p_6()
            .gap_5()
            .rounded(px(12.))
            .border_1()
            .border_color(cx.theme().border)
            .child(body)
            .child(Progress::new("solution-progress").value(nav.percent()))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("prev")
                            .label(i18n::previous_label(lang))
                            .disabled(!nav.can_prev())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.step(false, cx);
                                this.refocus(window, cx);
                            })),
                    )
                    .child(
                        Button::new("next")
                            .primary()
                            .label(i18n::next_label(lang))
                            .disabled(!nav.can_next())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.step(true, cx);
                                this.refocus(window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn solution_view(&self, playback: &Playback, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let moves = playback.moves();
        let mut view = v_flex().flex_shrink_0().gap_4().child(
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
            SolutionMode::Notation => self.notation_view(playback, cx),
            SolutionMode::Steps => self.steps_view(playback, cx),
        })
        .into_any_element()
    }

    fn main_column(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang;
        let content = match (&self.state, &self.playback) {
            (SolveState::Solved(_), Some(playback)) => self.solution_view(playback, cx),
            (SolveState::Solving | SolveState::Solved(_), _) => div().into_any_element(),
            (SolveState::Failed, _) => {
                Alert::warning("invalid-scan", i18n::invalid_scan_message(lang))
                    .title(i18n::invalid_scan_title(lang))
                    .max_w(px(560.))
                    .into_any_element()
            }
        };
        v_flex()
            .id("main-column")
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(24.))
            .gap_4()
            .overflow_y_scroll()
            .child(content)
            .children(self.cube.clone())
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
