use super::color::{rgb_to_hsv, Hsv};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridRect {
    pub x: usize,
    pub y: usize,
    pub size: usize,
}

pub fn grid_rect(width: usize, height: usize) -> GridRect {
    let size = (0.4 * width.min(height) as f32) as usize;
    GridRect {
        x: (width - size) / 2,
        y: (height - size) / 2,
        size,
    }
}

/// `rgb` is the raw, unmirrored camera frame; cells are returned row-major.
pub fn sample_face(rgb: &[u8], width: usize, height: usize, grid: GridRect) -> [Hsv; 9] {
    sample_face_rgb(rgb, width, height, grid).map(rgb_to_hsv)
}

/// Median RGB of the center patch of each cell, same order as `sample_face`.
pub fn sample_face_rgb(rgb: &[u8], width: usize, height: usize, grid: GridRect) -> [[u8; 3]; 9] {
    let cell = grid.size / 3;
    let half = (cell / 5).max(2);
    std::array::from_fn(|i| {
        let cx = grid.x + (i % 3) * cell + cell / 2;
        let cy = grid.y + (i / 3) * cell + cell / 2;
        let xs = cx.saturating_sub(half)..(cx + half).min(width);
        let ys = cy.saturating_sub(half)..(cy + half).min(height);
        let mut channels: [Vec<u8>; 3] = Default::default();
        for y in ys {
            for x in xs.clone() {
                for (c, ch) in channels.iter_mut().enumerate() {
                    ch.push(rgb[(y * width + x) * 3 + c]);
                }
            }
        }
        channels.map(median)
    })
}

fn median(mut values: Vec<u8>) -> u8 {
    if values.is_empty() {
        return 0;
    }
    let mid = values.len() / 2;
    *values.select_nth_unstable(mid).1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::color::{rgb_to_hsv, Hsv};

    const COLORS: [[u8; 3]; 9] = [
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [255, 255, 0],
        [255, 128, 0],
        [10, 200, 200],
        [200, 10, 200],
        [90, 90, 90],
        [250, 250, 250],
    ];

    fn frame(width: usize, height: usize, grid: GridRect) -> Vec<u8> {
        let mut rgb = vec![0u8; width * height * 3];
        let cell = grid.size / 3;
        for y in 0..height {
            for x in 0..width {
                let col = (x.saturating_sub(grid.x) / cell).min(2);
                let row = (y.saturating_sub(grid.y) / cell).min(2);
                rgb[(y * width + x) * 3..][..3].copy_from_slice(&COLORS[row * 3 + col]);
            }
        }
        rgb
    }

    #[test]
    fn grid_is_40_percent_of_short_side_and_centered() {
        let g = grid_rect(1280, 720);
        assert_eq!((g.size, g.x, g.y), (288, 496, 216));
    }

    #[test]
    fn samples_nine_cells_in_row_major_order() {
        let grid = grid_rect(300, 200);
        let rgb = frame(300, 200, grid);
        let want: Vec<Hsv> = COLORS.into_iter().map(rgb_to_hsv).collect();
        assert_eq!(sample_face(&rgb, 300, 200, grid).to_vec(), want);
    }

    #[test]
    fn sample_face_rgb_returns_median_rgb_per_cell() {
        let grid = grid_rect(300, 200);
        let rgb = frame(300, 200, grid);
        assert_eq!(sample_face_rgb(&rgb, 300, 200, grid), COLORS);
    }

    #[test]
    fn median_ignores_glare_pixels() {
        let grid = grid_rect(300, 200);
        let mut rgb = frame(300, 200, grid);
        let cell = grid.size / 3;
        let (cx, cy) = (grid.x + cell / 2, grid.y + cell / 2);
        for dx in 0..3 {
            rgb[(cy * 300 + cx + dx) * 3..][..3].copy_from_slice(&[255, 255, 255]);
        }
        assert_eq!(sample_face(&rgb, 300, 200, grid)[0], rgb_to_hsv(COLORS[0]));
    }

    #[test]
    fn grid_outside_a_tiny_frame_does_not_panic() {
        let rgb = vec![7u8; 4 * 4 * 3];
        let grid = GridRect {
            x: 2,
            y: 2,
            size: 30,
        };
        let _ = sample_face(&rgb, 4, 4, grid);
    }
}
