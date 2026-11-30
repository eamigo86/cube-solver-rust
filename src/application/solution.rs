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

/// A move to turn on the cube: it starts from `from` and ends on `from` with `mv` applied.
pub type Turning = (CubeState, Move);

/// The guided solution played over the cube: `nav.index()` moves are already applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playback {
    initial: CubeState,
    moves: Vec<Move>,
    nav: StepNav,
}

impl Playback {
    pub fn new(initial: CubeState, moves: Vec<Move>) -> Self {
        let nav = StepNav::new(moves.len());
        Self {
            initial,
            moves,
            nav,
        }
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

    pub fn step_forward(&mut self) -> Option<Turning> {
        let mv = self.upcoming()?;
        let from = self.state_at(self.nav.index());
        self.nav.next();
        Some((from, mv))
    }

    pub fn step_back(&mut self) -> Option<Turning> {
        let mv = self.moves.get(self.current_move()?)?.inverse();
        let from = self.state_at(self.nav.index());
        self.nav.prev();
        Some((from, mv))
    }

    /// Plays move `index` from the state before it and stops right after it.
    pub fn jump_to_move(&mut self, index: usize) -> Option<Turning> {
        let mv = *self.moves.get(index)?;
        self.nav.seek(index + 1);
        Some((self.state_at(index), mv))
    }
}

#[cfg(test)]
mod tests {
    use super::{notation, Playback, SolutionMode, SolveState, StepNav};
    use crate::application::solve_cube::{CubeSolver, SolveError};
    use crate::domain::cube_state::CubeState;
    use crate::domain::moves::{parse_moves, Move};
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

    fn ends_at_current_state(playback: &Playback, from: &CubeState, mv: Move) {
        let mut end = from.clone();
        end.apply(mv);
        assert_eq!(end, playback.state_at(playback.nav().index()));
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
    fn next_returns_the_move_to_animate_and_advances() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        let (from, mv) = playback.step_forward().unwrap();
        assert_eq!((from, mv), (scrambled("R U"), moves("U'")[0]));
        assert_eq!(playback.current_move(), Some(0));
        let (from, mv) = playback.step_forward().unwrap();
        assert_eq!((from, mv), (scrambled("R"), moves("R'")[0]));
        assert_eq!(playback.current_move(), Some(1));
        assert!(playback.step_forward().is_none());
        assert!(playback.nav().is_done());
    }

    #[test]
    fn prev_animates_the_inverse_and_stops_at_the_start() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        assert!(playback.step_back().is_none());
        playback.step_forward();
        playback.step_forward();
        let (from, mv) = playback.step_back().unwrap();
        assert_eq!((from, mv), (scrambled(""), moves("R")[0]));
        assert_eq!(playback.nav().index(), 1);
        assert_eq!(playback.current_move(), Some(0));
        playback.step_back().unwrap();
        assert_eq!(playback.current_move(), None);
        assert!(playback.step_back().is_none());
    }

    #[test]
    fn jump_plays_the_clicked_move_and_ends_right_after_it() {
        let mut playback = Playback::new(scrambled("R U"), moves("U' R'"));
        let (from, mv) = playback.jump_to_move(1).unwrap();
        assert_eq!((from, mv), (scrambled("R"), moves("R'")[0]));
        assert_eq!(playback.nav().index(), 2);
        assert_eq!(playback.current_move(), Some(1));
        assert!(playback.jump_to_move(2).is_none());
        assert_eq!(playback.nav().index(), 2);
    }

    #[test]
    fn every_animation_ends_on_the_state_of_the_new_position() {
        let mut playback = solved_playback("R U F' L2 D B' U2 R");
        let total = playback.nav().total();
        for step in [0, 1, 2, 1, 0, 3, 5, 2, 4, 1, 3] {
            let (from, mv) = match step % 3 {
                0 => playback.step_forward(),
                1 => playback.step_back(),
                _ => playback.jump_to_move(step % total),
            }
            .unwrap();
            ends_at_current_state(&playback, &from, mv);
        }
    }

    #[test]
    fn playing_the_whole_solution_reaches_the_solved_cube() {
        let playback = solved_playback("R U F' L2 D B' U2 R");
        assert!(playback.state_at(playback.nav().total()).is_solved());
        assert!(!playback.state_at(0).is_solved());
    }
}
