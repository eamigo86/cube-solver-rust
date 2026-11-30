use super::color::CubeColor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanStep {
    pub center: CubeColor,
    pub top: CubeColor,
}

pub const SCAN_SEQUENCE: [ScanStep; 6] = [
    ScanStep {
        center: CubeColor::Yellow,
        top: CubeColor::Blue,
    },
    ScanStep {
        center: CubeColor::Green,
        top: CubeColor::Yellow,
    },
    ScanStep {
        center: CubeColor::Orange,
        top: CubeColor::Yellow,
    },
    ScanStep {
        center: CubeColor::Blue,
        top: CubeColor::Yellow,
    },
    ScanStep {
        center: CubeColor::Red,
        top: CubeColor::Yellow,
    },
    ScanStep {
        center: CubeColor::White,
        top: CubeColor::Red,
    },
];

/// 54 stickers in URFDLB order, as the solver expects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facelets(String);

impl Facelets {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[cfg(test)]
    pub(crate) fn from_letters(letters: &str) -> Self {
        Self(letters.to_string())
    }
}

fn face_letter(color: CubeColor) -> char {
    match color {
        CubeColor::Yellow => 'U',
        CubeColor::Blue => 'R',
        CubeColor::Orange => 'F',
        CubeColor::White => 'D',
        CubeColor::Green => 'L',
        CubeColor::Red => 'B',
    }
}

fn rotate_up<T: Copy>(o: [T; 9]) -> [T; 9] {
    [o[6], o[3], o[0], o[7], o[4], o[1], o[8], o[5], o[2]]
}

fn rotate_down<T: Copy>(o: [T; 9]) -> [T; 9] {
    std::array::from_fn(|i| o[8 - i])
}

/// `scanned` holds the classified faces in `SCAN_SEQUENCE` order.
pub fn facelets(scanned: &[[CubeColor; 9]; 6]) -> Facelets {
    const SOLVER_ORDER: [CubeColor; 6] = [
        CubeColor::Yellow,
        CubeColor::Blue,
        CubeColor::Orange,
        CubeColor::White,
        CubeColor::Green,
        CubeColor::Red,
    ];
    let letters = SOLVER_ORDER.iter().flat_map(|&center| {
        let step = SCAN_SEQUENCE
            .iter()
            .position(|s| s.center == center)
            .unwrap();
        let face = match center {
            CubeColor::Yellow => rotate_up(scanned[step]),
            CubeColor::White => rotate_down(scanned[step]),
            _ => scanned[step],
        };
        face.map(face_letter)
    });
    Facelets(letters.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use CubeColor::*;

    fn color_of(letter: char) -> CubeColor {
        match letter {
            'U' => Yellow,
            'R' => Blue,
            'F' => Orange,
            'D' => White,
            'L' => Green,
            'B' => Red,
            _ => unreachable!(),
        }
    }

    /// What the user captures for a known facelet string: orientation corrections undone.
    fn scan_of(facelets: &str) -> [[CubeColor; 9]; 6] {
        let letters: Vec<char> = facelets.chars().collect();
        std::array::from_fn(|step| {
            let center = SCAN_SEQUENCE[step].center;
            let face = ['U', 'R', 'F', 'D', 'L', 'B']
                .iter()
                .position(|&l| color_of(l) == center)
                .unwrap();
            let f: [CubeColor; 9] = std::array::from_fn(|i| color_of(letters[face * 9 + i]));
            match center {
                Yellow => [f[2], f[5], f[8], f[1], f[4], f[7], f[0], f[3], f[6]],
                White => std::array::from_fn(|i| f[8 - i]),
                _ => f,
            }
        })
    }

    fn after(moves: &str) -> String {
        min2phase::from_moves(&moves.to_string()).unwrap()
    }

    #[test]
    fn solved_scan_gives_solved_facelets() {
        let scan = std::array::from_fn(|step| [SCAN_SEQUENCE[step].center; 9]);
        assert_eq!(
            facelets(&scan).as_str(),
            "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB"
        );
    }

    #[test]
    fn single_move_scan_round_trips() {
        let expected = "UUFUUFUUFRRRRRRRRRFFDFFDFFDDDBDDBDDBLLLLLLLLLUBBUBBUBB";
        assert_eq!(after("R"), expected);
        assert_eq!(facelets(&scan_of(expected)).as_str(), expected);
    }

    #[test]
    fn scramble_scan_round_trips() {
        let expected = after("R U F' L2 D B'");
        assert_eq!(facelets(&scan_of(&expected)).as_str(), expected);
    }

    #[test]
    fn up_is_rotated_clockwise_and_down_half_a_turn() {
        let ids: [usize; 9] = std::array::from_fn(|i| i);
        assert_eq!(rotate_up(ids), [6, 3, 0, 7, 4, 1, 8, 5, 2]);
        assert_eq!(rotate_down(ids), [8, 7, 6, 5, 4, 3, 2, 1, 0]);
    }
}
