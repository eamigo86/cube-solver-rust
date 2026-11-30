use super::color::{CubeColor, Hsv};

pub struct FaceScan {
    pub center: CubeColor,
    /// Row-major; index 4 is the center sticker.
    pub samples: [Hsv; 9],
}

const ITERATIONS: usize = 5;
const FACE_SIZE: usize = 9;

/// Assigns every sticker to a face so each face gets exactly 9, closest pairs first,
/// re-centering each face on the mean of its stickers between rounds.
pub fn classify(scans: &[FaceScan; 6]) -> [[CubeColor; 9]; 6] {
    let stickers: Vec<Hsv> = scans.iter().flat_map(|s| s.samples).collect();
    let mut references: [Hsv; 6] = std::array::from_fn(|f| scans[f].samples[4]);
    let mut owner = [0usize; 54];

    for _ in 0..ITERATIONS {
        let mut pairs: Vec<(f32, usize, usize)> = stickers
            .iter()
            .enumerate()
            .flat_map(|(i, s)| {
                references
                    .iter()
                    .enumerate()
                    .map(move |(f, r)| (s.distance(r), i, f))
            })
            .collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));

        let mut assigned: [Option<usize>; 54] = [None; 54];
        let mut count = [1usize; 6];
        for face in 0..6 {
            assigned[face * FACE_SIZE + 4] = Some(face);
        }
        for (_, i, face) in pairs {
            if assigned[i].is_none() && count[face] < FACE_SIZE {
                assigned[i] = Some(face);
                count[face] += 1;
            }
        }
        owner = assigned.map(|a| a.expect("54 slots fit 6 faces of 9"));

        for (face, reference) in references.iter_mut().enumerate() {
            let members: Vec<Hsv> = (0..54)
                .filter(|&i| owner[i] == face)
                .map(|i| stickers[i])
                .collect();
            *reference = Hsv::cone_mean(&members);
        }
    }

    std::array::from_fn(|f| std::array::from_fn(|i| scans[owner[f * FACE_SIZE + i]].center))
}

#[cfg(test)]
mod tests {
    use super::*;
    use CubeColor::*;

    const ALL: [CubeColor; 6] = [White, Yellow, Red, Orange, Blue, Green];

    fn reference(color: CubeColor) -> Hsv {
        let (h, s, v) = match color {
            White => (0.0, 10.0, 240.0),
            Yellow => (30.0, 220.0, 230.0),
            Red => (178.0, 220.0, 200.0),
            Orange => (12.0, 230.0, 240.0),
            Blue => (110.0, 220.0, 180.0),
            Green => (65.0, 220.0, 180.0),
        };
        Hsv { h, s, v }
    }

    /// Each color appears 9 times, each center holds its own color, the rest is shuffled.
    fn scrambled_cube() -> [[CubeColor; 9]; 6] {
        let pool: Vec<CubeColor> = ALL.iter().flat_map(|&c| [c; 8]).collect();
        let mut cube = [[White; 9]; 6];
        let mut k = 0;
        for (face, stickers) in cube.iter_mut().enumerate() {
            for (i, sticker) in stickers.iter_mut().enumerate() {
                *sticker = if i == 4 {
                    ALL[face]
                } else {
                    k += 1;
                    pool[(k * 7) % 48]
                };
            }
        }
        cube
    }

    fn scans(
        cube: &[[CubeColor; 9]; 6],
        sample: impl Fn(CubeColor, usize) -> Hsv,
    ) -> [FaceScan; 6] {
        let mut n = 0;
        std::array::from_fn(|face| FaceScan {
            center: ALL[face],
            samples: std::array::from_fn(|i| {
                n += 1;
                sample(cube[face][i], n)
            }),
        })
    }

    fn wobble(n: usize, salt: usize, amplitude: f32) -> f32 {
        let x = (n * 7919 + salt * 104729) % 1000;
        (x as f32 / 999.0 * 2.0 - 1.0) * amplitude
    }

    #[test]
    fn classifies_an_exact_synthetic_cube() {
        let cube = scrambled_cube();
        let scans = scans(&cube, |c, _| reference(c));
        assert_eq!(classify(&scans), cube);
    }

    #[test]
    fn tolerates_jitter() {
        let cube = scrambled_cube();
        let scans = scans(&cube, |c, n| {
            let r = reference(c);
            Hsv {
                h: (r.h + wobble(n, 1, 4.0)).rem_euclid(180.0),
                s: (r.s + wobble(n, 2, 20.0)).clamp(0.0, 255.0),
                v: (r.v + wobble(n, 3, 20.0)).clamp(0.0, 255.0),
            }
        });
        assert_eq!(classify(&scans), cube);
    }

    #[test]
    fn red_hue_wraps_around_zero() {
        let cube = scrambled_cube();
        let scans = scans(&cube, |c, n| {
            let mut hsv = reference(c);
            if c == Red {
                hsv.h = if n % 2 == 0 { 1.0 } else { 179.0 };
            }
            hsv
        });
        assert_eq!(classify(&scans), cube);
    }

    #[test]
    fn capacity_overrides_nearest_center() {
        let cube = scrambled_cube();
        let (face, idx) = (0..6)
            .flat_map(|f| (0..9).map(move |i| (f, i)))
            .find(|&(f, i)| i != 4 && cube[f][i] == Orange)
            .unwrap();
        let mut scans = scans(&cube, |c, _| reference(c));
        let ambiguous = Hsv {
            h: 4.0,
            ..reference(Orange)
        };
        assert!(ambiguous.distance(&reference(Red)) < ambiguous.distance(&reference(Orange)));
        scans[face].samples[idx] = ambiguous;

        let result = classify(&scans);
        assert_eq!(result, cube);
        for color in ALL {
            let count = result.iter().flatten().filter(|&&c| c == color).count();
            assert_eq!(count, 9, "{color:?}");
        }
    }

    #[test]
    fn centers_keep_their_own_color() {
        let cube = scrambled_cube();
        let scans = scans(&cube, |_, _| reference(White));
        let result = classify(&scans);
        for (face, stickers) in result.iter().enumerate() {
            assert_eq!(stickers[4], ALL[face]);
        }
    }
}
