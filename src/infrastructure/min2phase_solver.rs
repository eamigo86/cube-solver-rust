use crate::application::solve_cube::{CubeSolver, SolveError};
use crate::domain::cube::Facelets;
use crate::domain::moves::{parse_moves, Move};

const MAX_DEPTH: u8 = 21;

pub struct Min2PhaseSolver;

impl CubeSolver for Min2PhaseSolver {
    fn solve(&self, facelets: &Facelets) -> Result<Vec<Move>, SolveError> {
        let output = min2phase::solve(&facelets.as_str().to_string(), MAX_DEPTH);
        match output.strip_prefix("Error") {
            Some(code) => Err(SolveError::InvalidCube(code.trim().parse().unwrap_or(0))),
            None => Ok(parse_moves(&output).expect("min2phase emits standard notation")),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::domain::cube::Facelets;

    const SOLVED: &str = "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB";

    fn after(moves: &str) -> String {
        min2phase::from_moves(&moves.to_string()).unwrap()
    }

    fn solve(facelets: &str) -> Result<Vec<Move>, SolveError> {
        Min2PhaseSolver.solve(&Facelets::from_letters(facelets))
    }

    #[test]
    fn solved_cube_needs_no_moves() {
        let start = Instant::now();
        assert_eq!(solve(SOLVED), Ok(vec![]));
        eprintln!("first solve took {:?}", start.elapsed());
    }

    #[test]
    fn solutions_undo_their_scrambles() {
        for scramble in [
            "R U F' L2 D B'",
            "U2 R' F2 D L B2 U' R",
            "F R U' B2 L' D2 F U",
        ] {
            let moves = solve(&after(scramble)).unwrap();
            let solution: Vec<String> = moves.iter().map(Move::to_string).collect();
            assert_eq!(
                after(&format!("{scramble} {}", solution.join(" "))),
                SOLVED,
                "{scramble}"
            );
        }
    }

    #[test]
    fn swapped_edge_stickers_are_an_invalid_cube() {
        let mut stickers: Vec<char> = SOLVED.chars().collect();
        stickers.swap(7, 19);
        let facelets: String = stickers.into_iter().collect();
        assert!(matches!(solve(&facelets), Err(SolveError::InvalidCube(_))));
    }

    #[test]
    fn twisted_corner_is_an_invalid_cube() {
        let mut stickers: Vec<char> = SOLVED.chars().collect();
        let (a, b, c) = (8, 9, 20);
        let (ca, cb, cc) = (stickers[a], stickers[b], stickers[c]);
        stickers[a] = cb;
        stickers[b] = cc;
        stickers[c] = ca;
        let facelets: String = stickers.into_iter().collect();
        assert!(matches!(solve(&facelets), Err(SolveError::InvalidCube(_))));
    }
}
