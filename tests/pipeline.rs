use cube_solver::application::solve_cube::solve_cube;
use cube_solver::domain::color::{CubeColor, Hsv};
use cube_solver::domain::cube::SCAN_SEQUENCE;
use cube_solver::infrastructure::min2phase_solver::Min2PhaseSolver;

const SOLVED: &str = "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB";
const SOLVER_FACES: [char; 6] = ['U', 'R', 'F', 'D', 'L', 'B'];

fn color_of(letter: char) -> CubeColor {
    match letter {
        'U' => CubeColor::Yellow,
        'R' => CubeColor::Blue,
        'F' => CubeColor::Orange,
        'D' => CubeColor::White,
        'L' => CubeColor::Green,
        'B' => CubeColor::Red,
        _ => unreachable!(),
    }
}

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

fn jitter(n: usize, salt: usize, amplitude: f32) -> f32 {
    let x = (n * 7919 + salt * 104729) % 1000;
    (x as f32 / 999.0 * 2.0 - 1.0) * amplitude
}

/// What the camera sees for a facelet string: orientation corrections undone, colors jittered.
fn scanned_samples(facelets: &str) -> [[Hsv; 9]; 6] {
    let letters: Vec<char> = facelets.chars().collect();
    let mut n = 0;
    std::array::from_fn(|step| {
        let center = SCAN_SEQUENCE[step].center;
        let face = SOLVER_FACES
            .iter()
            .position(|&l| color_of(l) == center)
            .unwrap();
        let f: [char; 9] = std::array::from_fn(|i| letters[face * 9 + i]);
        let seen = match center {
            CubeColor::Yellow => [f[2], f[5], f[8], f[1], f[4], f[7], f[0], f[3], f[6]],
            CubeColor::White => std::array::from_fn(|i| f[8 - i]),
            _ => f,
        };
        seen.map(|letter| {
            n += 1;
            let r = reference(color_of(letter));
            Hsv {
                h: (r.h + jitter(n, 1, 4.0)).rem_euclid(180.0),
                s: (r.s + jitter(n, 2, 15.0)).clamp(0.0, 255.0),
                v: (r.v + jitter(n, 3, 15.0)).clamp(0.0, 255.0),
            }
        })
    })
}

#[test]
fn scanned_scrambles_are_solved() {
    for scramble in [
        "R U F' L2 D B'",
        "U2 R' F2 D L B2 U' R",
        "F R U' B2 L' D2 F U",
    ] {
        let cube = min2phase::from_moves(&scramble.to_string()).unwrap();
        let outcome = solve_cube(&scanned_samples(&cube), &Min2PhaseSolver);
        let solution: Vec<String> = outcome
            .moves
            .unwrap()
            .iter()
            .map(|m| m.to_string())
            .collect();
        let replay = format!("{scramble} {}", solution.join(" "));
        assert_eq!(
            min2phase::from_moves(&replay).unwrap(),
            SOLVED,
            "{scramble}"
        );
    }
}

#[test]
fn an_impossible_scan_still_reports_the_classified_faces() {
    let mut cube: Vec<char> = SOLVED.chars().collect();
    cube.swap(7, 19);
    let cube: String = cube.into_iter().collect();
    let outcome = solve_cube(&scanned_samples(&cube), &Min2PhaseSolver);
    // U8 sits at index 5 of the scanned up face (rotated 90 degrees clockwise).
    assert!(outcome.moves.is_err());
    assert_eq!(outcome.faces[0][5], CubeColor::Orange);
}
