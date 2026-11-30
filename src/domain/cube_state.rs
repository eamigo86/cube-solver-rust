use std::f32::consts::FRAC_PI_2;

use super::color::CubeColor;
use super::cube::Facelets;
use super::moves::{Face, Move, Turn};

/// Axes: +x = R, +y = U, +z = F (toward the viewer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sticker {
    pub cubie: [i8; 3],
    pub normal: [i8; 3],
    pub color: CubeColor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CubeState {
    pub stickers: [Sticker; 54],
}

const LETTERS: [char; 6] = ['U', 'R', 'F', 'D', 'L', 'B'];
const FACES: [Face; 6] = [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B];

/// Position of a facelet index (URFDLB, min2phase net: each face is read row-major from its
/// top-left corner as seen from outside, with U's top edge at B and D's top edge at F).
pub fn facelet_position(index: usize) -> ([i8; 3], [i8; 3]) {
    let (row, col) = ((index % 9 / 3) as i8, (index % 3) as i8);
    match index / 9 {
        0 => ([col - 1, 1, row - 1], [0, 1, 0]),
        1 => ([1, 1 - row, 1 - col], [1, 0, 0]),
        2 => ([col - 1, 1 - row, 1], [0, 0, 1]),
        3 => ([col - 1, -1, 1 - row], [0, -1, 0]),
        4 => ([-1, 1 - row, col - 1], [-1, 0, 0]),
        _ => ([1 - col, 1 - row, -1], [0, 0, -1]),
    }
}

/// Rotates `quarters` right-handed quarter turns about the +`axis` direction.
fn rotate(v: [i8; 3], axis: usize, quarters: u8) -> [i8; 3] {
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut out = v;
    for _ in 0..quarters {
        (out[b], out[c]) = (-out[c], out[b]);
    }
    out
}

impl Move {
    /// Axis index (0 = x, 1 = y, 2 = z), layer coordinate along it, and the signed right-handed
    /// rotation angle in radians that `CubeState::apply` performs on that layer.
    pub fn axis_and_layer(self) -> (usize, i8, f32) {
        let (axis, layer) = match self.face {
            Face::R => (0, 1),
            Face::L => (0, -1),
            Face::U => (1, 1),
            Face::D => (1, -1),
            Face::F => (2, 1),
            Face::B => (2, -1),
        };
        let clockwise_quarters = match self.turn {
            Turn::Clockwise => 1.0,
            Turn::Double => 2.0,
            Turn::CounterClockwise => -1.0,
        };
        (
            axis,
            layer,
            -f32::from(layer) * clockwise_quarters * FRAC_PI_2,
        )
    }
}

impl CubeState {
    pub fn from_facelets(facelets: &Facelets) -> Self {
        let mut letters = facelets.as_str().chars();
        let stickers = std::array::from_fn(|i| {
            let letter = letters.next().expect("54 facelets");
            let face = LETTERS
                .iter()
                .position(|&l| l == letter)
                .expect("URFDLB letter");
            let (cubie, normal) = facelet_position(i);
            Sticker {
                cubie,
                normal,
                color: FACES[face].center(),
            }
        });
        Self { stickers }
    }

    pub fn solved() -> Self {
        Self::from_facelets(&Facelets::from_letters(
            "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB",
        ))
    }

    pub fn is_solved(&self) -> bool {
        *self == Self::solved()
    }

    pub fn to_facelets(&self) -> Facelets {
        let mut letters = ['?'; 54];
        for s in &self.stickers {
            let i = (0..54)
                .find(|&i| facelet_position(i) == (s.cubie, s.normal))
                .expect("sticker sits on a facelet");
            let face = FACES.iter().position(|f| f.center() == s.color).unwrap();
            letters[i] = LETTERS[face];
        }
        Facelets::from_letters(&letters.iter().collect::<String>())
    }

    pub fn apply(&mut self, mv: Move) {
        let (axis, layer, angle) = mv.axis_and_layer();
        let quarters = (angle / FRAC_PI_2).round().rem_euclid(4.0) as u8;
        for s in self.stickers.iter_mut().filter(|s| s.cubie[axis] == layer) {
            s.cubie = rotate(s.cubie, axis, quarters);
            s.normal = rotate(s.normal, axis, quarters);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::f32::consts::FRAC_PI_2;

    use super::*;
    use crate::application::solve_cube::CubeSolver;
    use crate::domain::moves::{parse_moves, Face, Turn};
    use crate::infrastructure::min2phase_solver::Min2PhaseSolver;

    const SOLVED: &str = "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB";
    const SCRAMBLES: [&str; 6] = [
        "R U F' L2 D B'",
        "U2 R' F2 D L B2 U' R",
        "F R U' B2 L' D2 F U",
        "L' D2 B R2 U F' D' L2 B U2",
        "B2 L F' U2 R D' B L' F2 R2 U",
        "D R' U2 F B' L2 D2 R F' U'",
    ];
    const FACES: [Face; 6] = [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B];
    const TURNS: [Turn; 3] = [Turn::Clockwise, Turn::Double, Turn::CounterClockwise];

    fn oracle(moves: &str) -> String {
        min2phase::from_moves(&moves.to_string()).unwrap()
    }

    fn state_after(moves: &[Move]) -> CubeState {
        let mut state = CubeState::solved();
        for &mv in moves {
            state.apply(mv);
        }
        state
    }

    fn all_moves() -> impl Iterator<Item = Move> {
        FACES
            .into_iter()
            .flat_map(|face| TURNS.into_iter().map(move |turn| Move { face, turn }))
    }

    #[test]
    fn solved_state_matches_solved_facelets() {
        assert_eq!(CubeState::solved().to_facelets().as_str(), SOLVED);
        assert!(CubeState::solved().is_solved());
    }

    #[test]
    fn facelets_round_trip() {
        for facelets in std::iter::once(SOLVED.to_string()).chain(SCRAMBLES.map(oracle)) {
            let original = Facelets::from_letters(&facelets);
            assert_eq!(CubeState::from_facelets(&original).to_facelets(), original);
        }
    }

    #[test]
    fn facelet_positions_are_distinct_and_outward() {
        let positions: Vec<_> = (0..54).map(facelet_position).collect();
        let distinct: HashSet<_> = positions.iter().collect();
        assert_eq!(distinct.len(), 54);
        for (i, (cubie, normal)) in positions.into_iter().enumerate() {
            let axis = normal.iter().position(|&n| n != 0).unwrap();
            assert_eq!(normal.iter().map(|n| n.abs()).sum::<i8>(), 1);
            assert_eq!(cubie[axis], normal[axis], "facelet {i}");
            if i % 9 == 4 {
                assert_eq!(cubie, normal, "center {i}");
            }
        }
    }

    #[test]
    fn single_moves_match_the_oracle() {
        for mv in all_moves() {
            assert_eq!(
                state_after(&[mv]).to_facelets().as_str(),
                oracle(&mv.to_string()),
                "{mv}"
            );
        }
    }

    #[test]
    fn scrambles_match_the_oracle() {
        for scramble in SCRAMBLES {
            let moves = parse_moves(scramble).unwrap();
            assert_eq!(
                state_after(&moves).to_facelets().as_str(),
                oracle(scramble),
                "{scramble}"
            );
        }
    }

    #[test]
    fn a_move_then_its_inverse_restores_the_state() {
        let start = state_after(&parse_moves(SCRAMBLES[0]).unwrap());
        for mv in all_moves() {
            let inverse = Move {
                face: mv.face,
                turn: match mv.turn {
                    Turn::Clockwise => Turn::CounterClockwise,
                    Turn::Double => Turn::Double,
                    Turn::CounterClockwise => Turn::Clockwise,
                },
            };
            let mut state = start.clone();
            state.apply(mv);
            state.apply(inverse);
            assert_eq!(state, start, "{mv}");
        }
    }

    #[test]
    fn applying_the_solution_solves_the_cube() {
        for scramble in SCRAMBLES {
            let scrambled = state_after(&parse_moves(scramble).unwrap());
            let solution = Min2PhaseSolver.solve(&scrambled.to_facelets()).unwrap();
            let mut state = scrambled;
            for mv in solution {
                state.apply(mv);
            }
            assert!(state.is_solved(), "{scramble}");
        }
    }

    fn rotate_f32(v: [i8; 3], axis: usize, angle: f32) -> [i8; 3] {
        let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
        let (sin, cos) = angle.sin_cos();
        let (vb, vc) = (v[b] as f32, v[c] as f32);
        let mut out = v;
        out[b] = (vb * cos - vc * sin).round() as i8;
        out[c] = (vb * sin + vc * cos).round() as i8;
        out
    }

    #[test]
    fn axis_and_layer_agrees_with_apply() {
        let start = state_after(&parse_moves(SCRAMBLES[1]).unwrap());
        for mv in all_moves() {
            let (axis, layer, angle) = mv.axis_and_layer();
            let mut expected = start.clone();
            for s in expected.stickers.iter_mut() {
                if s.cubie[axis] == layer {
                    s.cubie = rotate_f32(s.cubie, axis, angle);
                    s.normal = rotate_f32(s.normal, axis, angle);
                }
            }
            let mut applied = start.clone();
            applied.apply(mv);
            assert_eq!(applied, expected, "{mv}");
        }
    }

    #[test]
    fn angles_follow_standard_notation() {
        let angle = |face, turn| Move { face, turn }.axis_and_layer().2;
        assert_eq!(angle(Face::U, Turn::Clockwise), -FRAC_PI_2);
        assert_eq!(angle(Face::D, Turn::Clockwise), FRAC_PI_2);
        assert_eq!(angle(Face::R, Turn::CounterClockwise), FRAC_PI_2);
        assert_eq!(angle(Face::B, Turn::Double).abs(), 2.0 * FRAC_PI_2);
    }
}
