use super::solve_cube::SolveError;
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

    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            return 100.0;
        }
        self.index as f32 * 100.0 / self.total as f32
    }
}

#[cfg(test)]
mod tests {
    use super::{notation, SolutionMode, SolveState, StepNav};
    use crate::application::solve_cube::SolveError;
    use crate::domain::moves::{parse_moves, Move};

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
}
