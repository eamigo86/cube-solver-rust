use std::fmt;

use super::color::CubeColor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    U,
    R,
    F,
    D,
    L,
    B,
}

impl Face {
    pub fn center(self) -> CubeColor {
        match self {
            Face::U => CubeColor::Yellow,
            Face::R => CubeColor::Blue,
            Face::F => CubeColor::Orange,
            Face::D => CubeColor::White,
            Face::L => CubeColor::Green,
            Face::B => CubeColor::Red,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    Clockwise,
    Double,
    CounterClockwise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub face: Face,
    pub turn: Turn,
}

impl Move {
    pub fn inverse(self) -> Self {
        let turn = match self.turn {
            Turn::Clockwise => Turn::CounterClockwise,
            Turn::Double => Turn::Double,
            Turn::CounterClockwise => Turn::Clockwise,
        };
        Self { turn, ..self }
    }

    /// The quarter turns that make up this move; a half turn is two clockwise quarters.
    pub fn quarters(self) -> Vec<Move> {
        match self.turn {
            Turn::Double => vec![Self::quarter(self.face, Turn::Clockwise); 2],
            _ => vec![self],
        }
    }

    /// The quarter turns that undo this move; a half turn rewinds as two counter-clockwise quarters.
    pub fn undo_quarters(self) -> Vec<Move> {
        match self.turn {
            Turn::Double => vec![Self::quarter(self.face, Turn::CounterClockwise); 2],
            _ => vec![self.inverse()],
        }
    }

    fn quarter(face: Face, turn: Turn) -> Self {
        Self { face, turn }
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let suffix = match self.turn {
            Turn::Clockwise => "",
            Turn::Double => "2",
            Turn::CounterClockwise => "'",
        };
        write!(f, "{:?}{suffix}", self.face)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseMovesError(pub String);

impl fmt::Display for ParseMovesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid move: {}", self.0)
    }
}

impl std::error::Error for ParseMovesError {}

fn parse_move(token: &str) -> Option<Move> {
    let mut chars = token.chars();
    let face = match chars.next()? {
        'U' => Face::U,
        'R' => Face::R,
        'F' => Face::F,
        'D' => Face::D,
        'L' => Face::L,
        'B' => Face::B,
        _ => return None,
    };
    let turn = match chars.as_str() {
        "" | "1" => Turn::Clockwise,
        "2" => Turn::Double,
        "'" | "3" => Turn::CounterClockwise,
        _ => return None,
    };
    Some(Move { face, turn })
}

pub fn parse_moves(text: &str) -> Result<Vec<Move>, ParseMovesError> {
    text.split_whitespace()
        .map(|token| parse_move(token).ok_or_else(|| ParseMovesError(token.to_string())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_standard_notation() {
        let m = |face, turn| Move { face, turn }.to_string();
        assert_eq!(m(Face::R, Turn::Clockwise), "R");
        assert_eq!(m(Face::U, Turn::Double), "U2");
        assert_eq!(m(Face::B, Turn::CounterClockwise), "B'");
    }

    #[test]
    fn parses_the_solver_output_format() {
        let moves = parse_moves("R2 U' F L2 D' B ").unwrap();
        let shown: Vec<String> = moves.iter().map(Move::to_string).collect();
        assert_eq!(shown, ["R2", "U'", "F", "L2", "D'", "B"]);
    }

    #[test]
    fn accepts_numeric_turn_suffixes() {
        let moves = parse_moves("R1 U3").unwrap();
        assert_eq!(moves[0].turn, Turn::Clockwise);
        assert_eq!(moves[1].turn, Turn::CounterClockwise);
    }

    #[test]
    fn empty_input_is_an_empty_sequence() {
        assert_eq!(parse_moves("  "), Ok(vec![]));
    }

    #[test]
    fn rejects_unknown_tokens() {
        for bad in ["X", "R4", "R2'", "RU", "r"] {
            assert_eq!(
                parse_moves(bad),
                Err(ParseMovesError(bad.to_string())),
                "{bad}"
            );
        }
    }

    #[test]
    fn inverse_flips_quarter_turns_and_keeps_half_turns() {
        let inverse = |text: &str| parse_moves(text).unwrap()[0].inverse().to_string();
        assert_eq!(inverse("R"), "R'");
        assert_eq!(inverse("U'"), "U");
        assert_eq!(inverse("F2"), "F2");
    }

    fn shown(moves: Vec<Move>) -> Vec<String> {
        moves.iter().map(Move::to_string).collect()
    }

    #[test]
    fn quarters_split_half_turns_into_two_clockwise_quarters() {
        let quarters = |text: &str| shown(parse_moves(text).unwrap()[0].quarters());
        assert_eq!(quarters("R2"), ["R", "R"]);
        assert_eq!(quarters("U"), ["U"]);
        assert_eq!(quarters("F'"), ["F'"]);
    }

    #[test]
    fn undo_quarters_rewind_counter_clockwise() {
        let undo = |text: &str| shown(parse_moves(text).unwrap()[0].undo_quarters());
        assert_eq!(undo("R2"), ["R'", "R'"]);
        assert_eq!(undo("U"), ["U'"]);
        assert_eq!(undo("F'"), ["F"]);
    }

    #[test]
    fn faces_know_their_center_color() {
        assert_eq!(Face::U.center(), CubeColor::Yellow);
        assert_eq!(Face::R.center(), CubeColor::Blue);
        assert_eq!(Face::F.center(), CubeColor::Orange);
        assert_eq!(Face::D.center(), CubeColor::White);
        assert_eq!(Face::L.center(), CubeColor::Green);
        assert_eq!(Face::B.center(), CubeColor::Red);
    }
}
