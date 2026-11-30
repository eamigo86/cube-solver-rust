use crate::domain::classifier::{classify, FaceScan};
use crate::domain::color::{CubeColor, Hsv};
use crate::domain::cube::{facelets, Facelets, SCAN_SEQUENCE};
use crate::domain::moves::Move;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveError {
    /// Physically impossible or unsolvable state; carries the solver's error code.
    InvalidCube(u8),
}

pub trait CubeSolver {
    fn solve(&self, facelets: &Facelets) -> Result<Vec<Move>, SolveError>;
}

pub struct SolveOutcome {
    /// Classified stickers in scan order, kept even when solving fails.
    pub faces: [[CubeColor; 9]; 6],
    pub facelets: Facelets,
    pub moves: Result<Vec<Move>, SolveError>,
}

/// `samples` holds the HSV grid of each face in `SCAN_SEQUENCE` order.
pub fn solve_cube(samples: &[[Hsv; 9]; 6], solver: &(impl CubeSolver + ?Sized)) -> SolveOutcome {
    let scans = std::array::from_fn(|i| FaceScan {
        center: SCAN_SEQUENCE[i].center,
        samples: samples[i],
    });
    let faces = classify(&scans);
    let facelets = facelets(&faces);
    let moves = solver.solve(&facelets);
    SolveOutcome {
        faces,
        facelets,
        moves,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::domain::cube::facelets;
    use crate::domain::moves::{Face, Turn};

    const ALL: [CubeColor; 6] = [
        CubeColor::Yellow,
        CubeColor::Green,
        CubeColor::Orange,
        CubeColor::Blue,
        CubeColor::Red,
        CubeColor::White,
    ];

    fn reference(color: CubeColor) -> Hsv {
        let (h, s, v) = match color {
            CubeColor::White => (0.0, 10.0, 240.0),
            CubeColor::Yellow => (30.0, 220.0, 230.0),
            CubeColor::Red => (178.0, 220.0, 200.0),
            CubeColor::Orange => (12.0, 230.0, 240.0),
            CubeColor::Blue => (110.0, 220.0, 180.0),
            CubeColor::Green => (65.0, 220.0, 180.0),
        };
        Hsv { h, s, v }
    }

    /// Scan order; each face is its center color except for one swapped sticker pair.
    fn expected_faces() -> [[CubeColor; 9]; 6] {
        let mut faces: [[CubeColor; 9]; 6] = std::array::from_fn(|f| [ALL[f]; 9]);
        faces[0][0] = CubeColor::Green;
        faces[1][0] = CubeColor::Yellow;
        faces
    }

    fn samples_of(faces: &[[CubeColor; 9]; 6]) -> [[Hsv; 9]; 6] {
        faces.map(|face| face.map(reference))
    }

    struct FakeSolver {
        seen: RefCell<Option<Facelets>>,
        reply: Result<Vec<Move>, SolveError>,
    }

    impl FakeSolver {
        fn replying(reply: Result<Vec<Move>, SolveError>) -> Self {
            Self {
                seen: RefCell::new(None),
                reply,
            }
        }
    }

    impl CubeSolver for FakeSolver {
        fn solve(&self, facelets: &Facelets) -> Result<Vec<Move>, SolveError> {
            *self.seen.borrow_mut() = Some(facelets.clone());
            self.reply.clone()
        }
    }

    #[test]
    fn solver_receives_the_facelets_of_the_classified_scan() {
        let faces = expected_faces();
        let solver = FakeSolver::replying(Ok(vec![]));
        solve_cube(&samples_of(&faces), &solver);
        assert_eq!(solver.seen.borrow().clone(), Some(facelets(&faces)));
    }

    #[test]
    fn returns_classified_faces_and_the_solver_moves() {
        let faces = expected_faces();
        let moves = vec![Move {
            face: Face::R,
            turn: Turn::Double,
        }];
        let solver = FakeSolver::replying(Ok(moves.clone()));
        let outcome = solve_cube(&samples_of(&faces), &solver);
        assert_eq!(outcome.faces, faces);
        assert_eq!(outcome.moves, Ok(moves));
    }

    #[test]
    fn outcome_carries_the_facelets_the_solver_saw() {
        let faces = expected_faces();
        let outcome = solve_cube(&samples_of(&faces), &FakeSolver::replying(Ok(vec![])));
        assert_eq!(outcome.facelets, facelets(&faces));
    }

    #[test]
    fn solver_failure_still_reports_the_faces() {
        let faces = expected_faces();
        let solver = FakeSolver::replying(Err(SolveError::InvalidCube(4)));
        let outcome = solve_cube(&samples_of(&faces), &solver);
        assert_eq!(outcome.faces, faces);
        assert_eq!(outcome.moves, Err(SolveError::InvalidCube(4)));
    }
}
