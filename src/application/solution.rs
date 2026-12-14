use super::solve_cube::SolveError;
use crate::domain::cube_state::CubeState;
use crate::domain::moves::Move;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveState {
    Solving,
    Solved(Vec<Move>),
    Failed,
}

impl SolveState {
    pub fn from_result(result: Result<Vec<Move>, SolveError>) -> Self {
        result.map_or(Self::Failed, Self::Solved)
    }
}

pub fn notation(moves: &[Move]) -> String {
    let tokens: Vec<String> = moves.iter().map(Move::to_string).collect();
    tokens.join(" ")
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SolutionMode {
    #[default]
    Notation,
    Steps,
}

impl SolutionMode {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Steps,
            _ => Self::Notation,
        }
    }
}

/// Position in the guided solution: one stop per move, then a final "done" stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepNav {
    index: usize,
    total: usize,
}

impl StepNav {
    pub fn new(total: usize) -> Self {
        Self { index: 0, total }
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn is_done(&self) -> bool {
        self.index == self.total
    }

    pub fn can_prev(&self) -> bool {
        self.index > 0
    }

    pub fn can_next(&self) -> bool {
        !self.is_done()
    }

    pub fn next(&mut self) {
        if self.can_next() {
            self.index += 1;
        }
    }

    pub fn prev(&mut self) {
        if self.can_prev() {
            self.index -= 1;
        }
    }

    pub fn seek(&mut self, index: usize) {
        self.index = index.min(self.total);
    }

    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            return 100.0;
        }
        self.index as f32 * 100.0 / self.total as f32
    }
}

/// Quarter turns to animate from `from`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub from: CubeState,
    pub turns: Vec<Move>,
}

/// What the cube must do after a click on a move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClickResult {
    Nothing,
    Jump(CubeState),
    Animate(Path),
}

/// Who drives the cube after each turn: Play, a right-click travel to `target`, or nobody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Auto {
    Idle,
    Playing,
    Traveling { target: usize },
}

/// The guided solution played over the cube: `nav.index()` moves are already applied, counting
/// the one whose turn is in flight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playback {
    initial: CubeState,
    moves: Vec<Move>,
    nav: StepNav,
    auto: Auto,
}

impl Playback {
    pub fn new(initial: CubeState, moves: Vec<Move>) -> Self {
        let nav = StepNav::new(moves.len());
        Self {
            initial,
            moves,
            nav,
            auto: Auto::Idle,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.auto == Auto::Playing
    }

    /// Starts auto-play from the current position (also taking over a travel), or pauses it.
    /// Does nothing at the end.
    pub fn toggle_play(&mut self) -> Option<Path> {
        if self.is_playing() {
            self.auto = Auto::Idle;
            return None;
        }
        let path = self.forward();
        self.auto = if path.is_some() {
            Auto::Playing
        } else {
            Auto::Idle
        };
        path
    }

    /// Called when the cube finishes its queue: the next path while playing or travelling, and a
    /// stop at the end of the solution or the travel target.
    pub fn advance(&mut self) -> Option<Path> {
        let path = match self.auto {
            Auto::Idle => None,
            Auto::Playing => self.forward(),
            Auto::Traveling { target } => self.step_toward(target),
        };
        if path.is_none() {
            self.auto = Auto::Idle;
        }
        path
    }

    pub fn nav(&self) -> &StepNav {
        &self.nav
    }

    pub fn moves(&self) -> &[Move] {
        &self.moves
    }

    /// The move to show as the next instruction, if any.
    pub fn upcoming(&self) -> Option<Move> {
        self.moves.get(self.nav.index()).copied()
    }

    /// Index of the move the step card shows: the one turning while auto-advance runs, else the
    /// next one to do.
    pub fn card_move(&self) -> Option<usize> {
        let index = if self.auto == Auto::Idle {
            self.nav.index()
        } else {
            self.current_move()?
        };
        (index < self.moves.len()).then_some(index)
    }

    /// Index of the move last applied, for highlighting.
    pub fn current_move(&self) -> Option<usize> {
        self.nav.index().checked_sub(1)
    }

    pub fn state_at(&self, index: usize) -> CubeState {
        let mut state = self.initial.clone();
        for &mv in &self.moves[..index.min(self.moves.len())] {
            state.apply(mv);
        }
        state
    }

    pub fn step_forward(&mut self) -> Option<Path> {
        self.auto = Auto::Idle;
        self.forward()
    }

    pub fn step_back(&mut self) -> Option<Path> {
        self.auto = Auto::Idle;
        self.backward()
    }

    /// A click on move `index`, which targets the position right after it. Any click first stops
    /// Play and a running travel. Left (`animate == false`) jumps there; right travels there
    /// one move at a time.
    pub fn click_move(&mut self, index: usize, animate: bool) -> ClickResult {
        self.auto = Auto::Idle;
        let target = index + 1;
        if index >= self.moves.len() || target == self.nav.index() {
            return ClickResult::Nothing;
        }
        if !animate {
            self.nav.seek(target);
            return ClickResult::Jump(self.state_at(target));
        }
        self.auto = Auto::Traveling { target };
        self.step_toward(target)
            .map_or(ClickResult::Nothing, ClickResult::Animate)
    }

    fn step_toward(&mut self, target: usize) -> Option<Path> {
        match target.cmp(&self.nav.index()) {
            std::cmp::Ordering::Greater => self.forward(),
            std::cmp::Ordering::Less => self.backward(),
            std::cmp::Ordering::Equal => None,
        }
    }

    fn forward(&mut self) -> Option<Path> {
        let mv = self.upcoming()?;
        let from = self.state_at(self.nav.index());
        self.nav.next();
        Some(Path {
            from,
            turns: mv.quarters(),
        })
    }

    fn backward(&mut self) -> Option<Path> {
        let mv = *self.moves.get(self.current_move()?)?;
        let from = self.state_at(self.nav.index());
        self.nav.prev();
        Some(Path {
            from,
            turns: mv.undo_quarters(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{notation, Auto, ClickResult, Path, Playback, SolutionMode, SolveState, StepNav};
    use crate::application::solve_cube::{CubeSolver, SolveError};
    use crate::domain::cube_state::CubeState;
    use crate::domain::moves::{parse_moves, Move, Turn};
    use crate::infrastructure::min2phase_solver::Min2PhaseSolver;

    fn moves(text: &str) -> Vec<Move> {
        parse_moves(text).unwrap()
    }

    #[test]
    fn a_successful_solve_keeps_its_moves() {
        let state = SolveState::from_result(Ok(moves("R U")));
        assert_eq!(state, SolveState::Solved(moves("R U")));
    }

    #[test]
    fn a_solver_error_becomes_failed() {
        let state = SolveState::from_result(Err(SolveError::InvalidCube(3)));
        assert_eq!(state, SolveState::Failed);
    }

    #[test]
    fn mode_round_trips_through_tab_indexes() {
        assert_eq!(SolutionMode::default(), SolutionMode::Notation);
        for mode in [SolutionMode::Notation, SolutionMode::Steps] {
            assert_eq!(SolutionMode::from_index(mode.index()), mode);
        }
        assert_eq!(SolutionMode::from_index(9), SolutionMode::Notation);
    }

    #[test]
    fn navigation_starts_at_the_first_move_and_cannot_go_back() {
        let nav = StepNav::new(3);
        assert_eq!((nav.index(), nav.total()), (0, 3));
        assert!(!nav.can_prev());
        assert!(nav.can_next());
        assert!(!nav.is_done());
    }

    #[test]
    fn next_walks_through_every_move_then_reaches_done() {
        let mut nav = StepNav::new(2);
        nav.next();
        assert_eq!(nav.index(), 1);
        assert!(!nav.is_done());
        nav.next();
        assert!(nav.is_done());
        assert!(!nav.can_next());
        nav.next();
        assert_eq!(nav.index(), 2);
    }

    #[test]
    fn prev_steps_back_from_done_and_stops_at_the_start() {
        let mut nav = StepNav::new(2);
        nav.next();
        nav.next();
        nav.prev();
        assert_eq!(nav.index(), 1);
        nav.prev();
        nav.prev();
        assert_eq!(nav.index(), 0);
    }

    #[test]
    fn progress_is_the_share_of_moves_already_shown() {
        let mut nav = StepNav::new(4);
        assert_eq!(nav.percent(), 0.0);
        nav.next();
        assert_eq!(nav.percent(), 25.0);
        for _ in 0..3 {
            nav.next();
        }
        assert_eq!(nav.percent(), 100.0);
    }

    #[test]
    fn notation_is_the_space_separated_moves() {
        assert_eq!(notation(&moves("R U2 F'")), "R U2 F'");
        assert_eq!(notation(&[]), "");
    }

    fn scrambled(scramble: &str) -> CubeState {
        let mut state = CubeState::solved();
        for mv in moves(scramble) {
            state.apply(mv);
        }
        state
    }

    fn solved_playback(scramble: &str) -> Playback {
        let initial = scrambled(scramble);
        let solution = Min2PhaseSolver.solve(&initial.to_facelets()).unwrap();
        Playback::new(initial, solution)
    }

    fn apply_path(path: &Path) -> CubeState {
        let mut state = path.from.clone();
        for &turn in &path.turns {
            state.apply(turn);
        }
        state
    }

    fn shown(path: &Path) -> Vec<String> {
        path.turns.iter().map(Move::to_string).collect()
    }

    fn is_quarter(mv: &Move) -> bool {
        mv.turn != Turn::Double
    }

    #[test]
    fn seek_moves_the_position_and_clamps_to_the_total() {
        let mut nav = StepNav::new(3);
        nav.seek(2);
        assert_eq!(nav.index(), 2);
        nav.seek(9);
        assert!(nav.is_done());
    }

    #[test]
    fn playback_starts_at_the_scanned_state_with_nothing_played() {
        let playback = solved_playback("R U F' L2");
        assert_eq!(playback.state_at(0), scrambled("R U F' L2"));
        assert_eq!(playback.nav().index(), 0);
        assert_eq!(playback.current_move(), None);
    }

    #[test]
    fn next_returns_the_path_to_animate_and_advances() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        let path = playback.step_forward().unwrap();
        assert_eq!(
            (path.from.clone(), shown(&path)),
            (scrambled("R U"), vec!["U'".to_string()])
        );
        assert_eq!(playback.current_move(), Some(0));
        let path = playback.step_forward().unwrap();
        assert_eq!(
            (path.from.clone(), shown(&path)),
            (scrambled("R"), vec!["R'".to_string()])
        );
        assert_eq!(playback.current_move(), Some(1));
        assert!(playback.step_forward().is_none());
        assert!(playback.nav().is_done());
    }

    #[test]
    fn next_splits_a_half_turn_into_two_quarters() {
        let mut playback = Playback::new(scrambled("R2"), moves("R2"));
        let path = playback.step_forward().unwrap();
        assert_eq!(shown(&path), ["R", "R"]);
        assert!(apply_path(&path).is_solved());
    }

    #[test]
    fn prev_rewinds_and_stops_at_the_start() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        assert!(playback.step_back().is_none());
        playback.step_forward();
        playback.step_forward();
        let path = playback.step_back().unwrap();
        assert_eq!(
            (path.from.clone(), shown(&path)),
            (scrambled(""), vec!["R".to_string()])
        );
        assert_eq!(playback.nav().index(), 1);
        assert_eq!(playback.current_move(), Some(0));
        playback.step_back().unwrap();
        assert_eq!(playback.current_move(), None);
        assert!(playback.step_back().is_none());
    }

    #[test]
    fn prev_rewinds_a_half_turn_counter_clockwise() {
        let mut playback = Playback::new(scrambled("R2"), moves("R2"));
        playback.step_forward();
        let path = playback.step_back().unwrap();
        assert_eq!(shown(&path), ["R'", "R'"]);
        assert_eq!(apply_path(&path), scrambled("R2"));
    }

    #[test]
    fn next_and_prev_paths_end_on_the_new_position() {
        let mut playback = solved_playback("R U F' L2 D B' U2 R");
        while let Some(path) = playback.step_forward() {
            assert!(path.turns.iter().all(is_quarter));
            assert_eq!(apply_path(&path), playback.state_at(playback.nav().index()));
        }
        while let Some(path) = playback.step_back() {
            assert!(path.turns.iter().all(is_quarter));
            assert_eq!(apply_path(&path), playback.state_at(playback.nav().index()));
        }
    }

    fn long_playback() -> Playback {
        solved_playback("R U F' L2 D B' U2 R F2 D' L B2 U R2")
    }

    fn chain_to(playback: &mut Playback, start: usize, first: Path, target: usize) {
        let (mut prev, mut path) = (start, first);
        loop {
            let after = playback.nav().index();
            assert_eq!(after.abs_diff(prev), 1);
            assert!(path.turns.iter().all(is_quarter));
            assert_eq!(path.from, playback.state_at(prev));
            assert_eq!(apply_path(&path), playback.state_at(after));
            prev = after;
            match playback.advance() {
                Some(next) => path = next,
                None => break,
            }
        }
        assert_eq!(playback.nav().index(), target);
        assert!(!playback.is_playing());
    }

    #[test]
    fn a_left_click_jumps_straight_to_the_clicked_step() {
        let mut playback = long_playback();
        assert_eq!(
            playback.click_move(3, false),
            ClickResult::Jump(playback.state_at(4))
        );
        assert_eq!(playback.nav().index(), 4);
        assert_eq!(playback.current_move(), Some(3));
        assert_eq!(
            playback.click_move(0, false),
            ClickResult::Jump(playback.state_at(1))
        );
        assert_eq!(playback.nav().index(), 1);
    }

    #[test]
    fn a_click_on_the_current_step_moves_nothing() {
        let mut playback = long_playback();
        playback.click_move(2, false);
        for animate in [false, true] {
            assert_eq!(playback.click_move(2, animate), ClickResult::Nothing);
            assert_eq!(playback.nav().index(), 3);
        }
    }

    #[test]
    fn a_click_outside_the_solution_does_nothing() {
        let mut playback = long_playback();
        let total = playback.nav().total();
        assert_eq!(playback.click_move(total, true), ClickResult::Nothing);
        assert_eq!(playback.nav().index(), 0);
    }

    #[test]
    fn a_click_on_the_current_step_stops_play() {
        let mut playback = long_playback();
        playback.click_move(1, false);
        playback.toggle_play();
        assert_eq!(playback.nav().index(), 3);
        assert_eq!(playback.click_move(2, false), ClickResult::Nothing);
        assert!(!playback.is_playing());
        assert!(playback.advance().is_none());
    }

    #[test]
    fn a_click_on_the_current_step_stops_a_travel_after_the_turn_in_flight() {
        let mut playback = long_playback();
        playback.click_move(5, true);
        playback.advance();
        assert_eq!(playback.nav().index(), 2);
        assert_eq!(playback.click_move(1, true), ClickResult::Nothing);
        assert!(playback.advance().is_none());
        assert_eq!(playback.nav().index(), 2);
    }

    #[test]
    fn a_click_during_play_pauses_it_and_does_its_own_action() {
        let mut playback = long_playback();
        playback.toggle_play();
        let jump = playback.click_move(6, false);
        assert!(matches!(jump, ClickResult::Jump(_)));
        assert!(!playback.is_playing());
        assert!(playback.advance().is_none());

        playback.toggle_play();
        assert!(matches!(
            playback.click_move(0, true),
            ClickResult::Animate(_)
        ));
        assert!(!playback.is_playing());
    }

    #[test]
    fn a_right_click_travels_one_move_at_a_time_to_any_step() {
        let mut playback = long_playback();
        let total = playback.nav().total();
        for start in 0..=total {
            for target in 0..total {
                playback.nav.seek(start);
                playback.auto = Auto::Idle;
                match playback.click_move(target, true) {
                    ClickResult::Nothing => assert_eq!(start, target + 1),
                    ClickResult::Animate(first) => {
                        chain_to(&mut playback, start, first, target + 1);
                    }
                    ClickResult::Jump(_) => panic!("a right click never jumps"),
                }
            }
        }
    }

    #[test]
    fn a_travel_updates_the_highlight_with_every_move() {
        let mut playback = long_playback();
        playback.click_move(3, true);
        assert_eq!(playback.current_move(), Some(0));
        assert_eq!(playback.card_move(), Some(0));
        playback.advance();
        assert_eq!(playback.current_move(), Some(1));
        playback.advance();
        playback.advance();
        assert_eq!(playback.current_move(), Some(3));
        assert!(playback.advance().is_none());
        assert_eq!(playback.nav().index(), 4);
    }

    #[test]
    fn a_backward_travel_undoes_the_applied_moves() {
        let mut playback = Playback::new(scrambled("R U F"), moves("F' U2 R'"));
        playback.click_move(2, false);
        let first = match playback.click_move(0, true) {
            ClickResult::Animate(path) => path,
            other => panic!("{other:?}"),
        };
        assert_eq!(first.from, playback.state_at(3));
        assert_eq!(shown(&first), ["R"]);
        let second = playback.advance().unwrap();
        assert_eq!(shown(&second), ["U'", "U'"]);
        assert!(playback.advance().is_none());
        assert_eq!(playback.nav().index(), 1);
    }

    #[test]
    fn a_right_click_during_a_travel_retargets_from_the_current_position() {
        let mut playback = long_playback();
        playback.click_move(7, true);
        playback.advance();
        playback.advance();
        assert_eq!(playback.nav().index(), 3);
        let path = match playback.click_move(0, true) {
            ClickResult::Animate(path) => path,
            other => panic!("{other:?}"),
        };
        assert_eq!(path.from, playback.state_at(3));
        assert_eq!(playback.nav().index(), 2);
        chain_to(&mut playback, 3, path, 1);
    }

    #[test]
    fn a_left_click_during_a_travel_jumps_and_cancels_it() {
        let mut playback = long_playback();
        playback.click_move(7, true);
        playback.advance();
        let jump = playback.click_move(4, false);
        assert_eq!(jump, ClickResult::Jump(playback.state_at(5)));
        assert!(playback.advance().is_none());
        assert_eq!(playback.nav().index(), 5);
    }

    #[test]
    fn a_travel_is_not_reported_as_playing() {
        let mut playback = long_playback();
        playback.click_move(4, true);
        assert!(!playback.is_playing());
    }

    #[test]
    fn play_during_a_travel_continues_playing_from_the_current_position() {
        let mut playback = long_playback();
        playback.click_move(2, true);
        playback.advance();
        assert_eq!(playback.nav().index(), 2);
        let path = playback.toggle_play().unwrap();
        assert!(playback.is_playing());
        assert_eq!(path.from, playback.state_at(2));
        assert_eq!(playback.nav().index(), 3);
        let total = playback.nav().total();
        while playback.advance().is_some() {}
        assert_eq!(playback.nav().index(), total);
        assert!(!playback.is_playing());
    }

    #[test]
    fn pausing_play_lets_the_turn_in_flight_finish() {
        let mut playback = long_playback();
        playback.toggle_play();
        assert!(playback.toggle_play().is_none());
        assert!(playback.advance().is_none());
        assert_eq!(playback.nav().index(), 1);
    }

    #[test]
    fn next_and_prev_stop_a_travel() {
        let mut playback = long_playback();
        playback.click_move(6, true);
        playback.step_forward();
        assert!(playback.advance().is_none());
        playback.click_move(0, true);
        playback.step_back();
        assert!(playback.advance().is_none());
    }

    #[test]
    fn toggle_play_starts_with_the_next_move() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        let path = playback.toggle_play().unwrap();
        assert_eq!(shown(&path), vec!["U'".to_string()]);
        assert!(playback.is_playing());
        assert_eq!(playback.nav().index(), 1);
    }

    #[test]
    fn toggle_play_again_pauses_without_a_path() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        playback.toggle_play();
        assert!(playback.toggle_play().is_none());
        assert!(!playback.is_playing());
        assert_eq!(playback.nav().index(), 1);
        assert!(playback.advance().is_none());
    }

    #[test]
    fn toggle_play_does_nothing_when_no_move_is_left() {
        let mut playback = Playback::new(scrambled("R"), moves("R'"));
        playback.step_forward();
        assert!(playback.toggle_play().is_none());
        assert!(!playback.is_playing());
    }

    #[test]
    fn advance_walks_every_remaining_move_then_stops() {
        let mut playback = Playback::new(scrambled("R U F"), moves("F' U' R'"));
        playback.step_forward();
        let mut shown_moves = vec![shown(&playback.toggle_play().unwrap())];
        while let Some(path) = playback.advance() {
            shown_moves.push(shown(&path));
        }
        assert_eq!(
            shown_moves,
            vec![vec!["U'".to_string()], vec!["R'".to_string()]]
        );
        assert!(!playback.is_playing());
        assert!(playback.nav().is_done());
    }

    #[test]
    fn the_step_card_follows_the_turning_move_while_playing() {
        let mut playback = Playback::new(scrambled("R U F"), moves("F' U' R'"));
        assert_eq!(playback.card_move(), Some(0));
        playback.step_forward();
        assert_eq!(playback.card_move(), Some(1));

        playback.toggle_play();
        assert_eq!(playback.card_move(), Some(1));
        playback.advance();
        assert_eq!(playback.card_move(), Some(2));

        playback.toggle_play();
        assert_eq!(playback.card_move(), None);
    }

    #[test]
    fn the_step_card_shows_done_once_play_reaches_the_end() {
        let mut playback = Playback::new(scrambled("R"), moves("R'"));
        playback.toggle_play();
        assert_eq!(playback.card_move(), Some(0));
        assert!(playback.advance().is_none());
        assert_eq!(playback.card_move(), None);
    }

    #[test]
    fn advance_is_idle_when_not_playing() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        assert!(playback.advance().is_none());
        assert_eq!(playback.nav().index(), 0);
    }

    #[test]
    fn manual_navigation_pauses_auto_play() {
        let mut playback = Playback::new(scrambled("R U F"), moves("F' U' R'"));
        playback.toggle_play();
        playback.step_forward();
        assert!(!playback.is_playing());
        playback.toggle_play();
        playback.step_back();
        assert!(!playback.is_playing());
        playback.toggle_play();
        playback.click_move(2, false);
        assert!(!playback.is_playing());
    }

    #[test]
    fn playing_the_whole_solution_reaches_the_solved_cube() {
        let playback = solved_playback("R U F' L2 D B' U2 R");
        assert!(playback.state_at(playback.nav().total()).is_solved());
        assert!(!playback.state_at(0).is_solved());
    }
}
