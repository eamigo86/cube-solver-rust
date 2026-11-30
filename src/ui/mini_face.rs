use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _};
use gpui_kit::*;

use super::palette::{rgb_color, sticker_rgb};
use crate::application::scan_session::CapturedFace;
use crate::domain::color::CubeColor;
use crate::domain::cube::SCAN_SEQUENCE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceProgress {
    Done,
    Current,
    Pending,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressFace {
    pub state: FaceProgress,
    /// Row-major display cells; `None` is an unscanned sticker.
    pub cells: [Option<[u8; 3]>; 9],
}

/// The preview is mirrored, so captured faces are shown mirrored too.
pub fn mirrored_index(row: usize, col: usize) -> usize {
    row * 3 + (2 - col)
}

pub fn progress_faces(captured: &[CapturedFace]) -> [ProgressFace; 6] {
    std::array::from_fn(|i| match captured.get(i) {
        Some(face) => ProgressFace {
            state: FaceProgress::Done,
            cells: std::array::from_fn(|c| Some(face.swatches[mirrored_index(c / 3, c % 3)])),
        },
        None => {
            let mut cells = [None; 9];
            cells[4] = Some(sticker_rgb(SCAN_SEQUENCE[i].center));
            let state = if i == captured.len() {
                FaceProgress::Current
            } else {
                FaceProgress::Pending
            };
            ProgressFace { state, cells }
        }
    })
}

/// Row-major display cells of a classified face, mirrored like the captured ones.
pub fn classified_cells(face: &[CubeColor; 9]) -> [Option<[u8; 3]>; 9] {
    std::array::from_fn(|c| Some(sticker_rgb(face[mirrored_index(c / 3, c % 3)])))
}

const STICKER_GAP: f32 = 2.0;
/// Padding plus border around the stickers; reserved on every face so the ring never shifts layout.
const FRAME: f32 = 5.0;

pub fn face_width(cell: f32) -> f32 {
    cell * 3.0 + STICKER_GAP * 2.0 + FRAME * 2.0
}

/// Largest whole-pixel sticker size so `columns` faces separated by `column_gap` fit in `total`.
pub fn fitted_cell(total: f32, columns: usize, column_gap: f32) -> f32 {
    let face = (total - column_gap * (columns - 1) as f32) / columns as f32;
    ((face - FRAME * 2.0 - STICKER_GAP * 2.0) / 3.0)
        .floor()
        .max(0.0)
}

/// A 3x3 face of `cell`-pixel stickers; `ring` outlines it.
pub fn mini_face(
    cells: &[Option<[u8; 3]>; 9],
    cell: f32,
    ring: Option<Hsla>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let outline = theme.muted_foreground.opacity(0.4);
    let mut face = v_flex()
        .gap(px(STICKER_GAP))
        .p(px(3.))
        .rounded(px(6.))
        .border_2()
        .border_color(ring.unwrap_or(gpui_kit::transparent_black()))
        .w(px(face_width(cell)));
    for row in cells.chunks(3) {
        let mut line = h_flex().gap(px(STICKER_GAP));
        for sticker in row {
            let chip = div()
                .size(px(cell))
                .rounded(px(2.))
                .border_1()
                .border_color(outline);
            line = line.child(match sticker {
                Some(rgb) => chip.bg(rgb_color(*rgb)),
                None => chip.bg(theme.secondary),
            });
        }
        face = face.child(line);
    }
    face
}

#[cfg(test)]
mod tests {
    use super::{
        classified_cells, face_width, fitted_cell, mirrored_index, progress_faces, FaceProgress,
    };
    use crate::application::scan_session::CapturedFace;
    use crate::domain::color::CubeColor;
    use crate::domain::cube::SCAN_SEQUENCE;
    use crate::ui::palette::sticker_rgb;

    fn face() -> CapturedFace {
        CapturedFace::from_swatches(std::array::from_fn(|i| [i as u8, 0, 0]))
    }

    #[test]
    fn display_cell_maps_to_the_mirrored_captured_cell() {
        assert_eq!(mirrored_index(0, 0), 2);
        assert_eq!(mirrored_index(1, 1), 4);
        assert_eq!(mirrored_index(2, 2), 6);
    }

    #[test]
    fn captured_faces_show_their_swatches_mirrored() {
        let faces = progress_faces(&[face()]);
        assert_eq!(faces[0].state, FaceProgress::Done);
        let reds: Vec<u8> = faces[0].cells.iter().map(|c| c.unwrap()[0]).collect();
        assert_eq!(reds, [2, 1, 0, 5, 4, 3, 8, 7, 6]);
    }

    #[test]
    fn current_and_pending_faces_only_hint_their_center() {
        let faces = progress_faces(&[face()]);
        assert_eq!(faces[1].state, FaceProgress::Current);
        for (i, f) in faces.iter().enumerate().skip(1) {
            let want = if i == 1 {
                FaceProgress::Current
            } else {
                FaceProgress::Pending
            };
            assert_eq!(f.state, want);
            let set: Vec<usize> = (0..9).filter(|&c| f.cells[c].is_some()).collect();
            assert_eq!(set, [4]);
            assert_eq!(f.cells[4], Some(sticker_rgb(SCAN_SEQUENCE[i].center)));
        }
    }

    #[test]
    fn a_complete_scan_has_no_current_face() {
        let faces = progress_faces(&vec![face(); 6]);
        assert!(faces.iter().all(|f| f.state == FaceProgress::Done));
    }

    #[test]
    fn classified_faces_show_sticker_colors_mirrored() {
        use CubeColor::{Blue, Red};
        let mut face = [Red; 9];
        face[0] = Blue;
        face[5] = Blue;
        let cells = classified_cells(&face);
        let blue = Some(sticker_rgb(Blue));
        let blues: Vec<usize> = (0..9).filter(|&c| cells[c] == blue).collect();
        assert_eq!(blues, [2, 3]);
        assert_eq!(cells[0], Some(sticker_rgb(Red)));
    }

    #[test]
    fn fitted_cells_make_the_columns_fill_the_width_without_overflow() {
        let (total, columns, gap) = (271.0, 2, 8.0);
        let cell = fitted_cell(total, columns, gap);
        assert_eq!(cell, 39.0);
        let used = columns as f32 * face_width(cell) + (columns - 1) as f32 * gap;
        assert!(used <= total && total - used < 2.0 * 3.0 * columns as f32);
    }

    #[test]
    fn fitted_cells_never_go_negative() {
        assert_eq!(fitted_cell(10.0, 2, 8.0), 0.0);
    }
}
