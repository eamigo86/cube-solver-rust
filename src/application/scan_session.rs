use crate::domain::color::{rgb_to_hsv, Hsv};
use crate::domain::cube::{ScanStep, SCAN_SEQUENCE};
use crate::domain::sampling::{grid_rect, sample_face_rgb};

#[derive(Debug, Clone, PartialEq)]
pub struct CapturedFace {
    pub samples: [Hsv; 9],
    /// Median RGB per cell, kept for display.
    pub swatches: [[u8; 3]; 9],
}

impl CapturedFace {
    /// `rgb` is a raw, unmirrored camera frame.
    pub fn from_frame(rgb: &[u8], width: usize, height: usize) -> Self {
        Self::from_swatches(sample_face_rgb(
            rgb,
            width,
            height,
            grid_rect(width, height),
        ))
    }

    pub fn from_swatches(swatches: [[u8; 3]; 9]) -> Self {
        Self {
            samples: swatches.map(rgb_to_hsv),
            swatches,
        }
    }
}

/// Faces captured so far, in `SCAN_SEQUENCE` order.
#[derive(Debug, Default)]
pub struct ScanSession {
    captured: Vec<CapturedFace>,
}

impl ScanSession {
    pub fn current_step(&self) -> Option<ScanStep> {
        SCAN_SEQUENCE.get(self.captured.len()).copied()
    }

    pub fn captured(&self) -> &[CapturedFace] {
        &self.captured
    }

    pub fn is_complete(&self) -> bool {
        self.captured.len() == SCAN_SEQUENCE.len()
    }

    pub fn capture(&mut self, face: CapturedFace) {
        if !self.is_complete() {
            self.captured.push(face);
        }
    }

    pub fn undo(&mut self) {
        self.captured.pop();
    }

    pub fn restart(&mut self) {
        self.captured.clear();
    }

    /// Ready for `solve_cube`; `None` until all six faces are captured.
    pub fn samples(&self) -> Option<[[Hsv; 9]; 6]> {
        self.is_complete()
            .then(|| std::array::from_fn(|i| self.captured[i].samples))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::color::{rgb_to_hsv, CubeColor};
    use crate::domain::cube::SCAN_SEQUENCE;
    use crate::domain::sampling::grid_rect;

    fn face(shade: u8) -> CapturedFace {
        CapturedFace::from_swatches([[shade, 0, 0]; 9])
    }

    fn filled(n: u8) -> ScanSession {
        let mut session = ScanSession::default();
        for i in 0..n {
            session.capture(face(i));
        }
        session
    }

    #[test]
    fn captured_face_derives_hsv_from_swatches() {
        let swatches = [[10, 200, 30]; 9];
        let face = CapturedFace::from_swatches(swatches);
        assert_eq!(face.swatches, swatches);
        assert_eq!(face.samples, [rgb_to_hsv([10, 200, 30]); 9]);
    }

    #[test]
    fn captured_face_samples_the_grid_region_of_a_raw_frame() {
        let (w, h) = (300, 200);
        let grid = grid_rect(w, h);
        let mut rgb = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let cell = grid.size / 3;
                let inside = (grid.x + cell..grid.x + 2 * cell).contains(&x)
                    && (grid.y + cell..grid.y + 2 * cell).contains(&y);
                let px = if inside { [200, 10, 10] } else { [10, 10, 200] };
                rgb[(y * w + x) * 3..][..3].copy_from_slice(&px);
            }
        }
        let face = CapturedFace::from_frame(&rgb, w, h);
        assert_eq!(face.swatches[0], [10, 10, 200]);
        assert_eq!(face.swatches[1], [10, 10, 200]);
        assert_eq!(face.swatches[4], [200, 10, 10]);
        assert_eq!(face.samples[4], rgb_to_hsv([200, 10, 10]));
    }

    #[test]
    fn new_session_starts_at_the_first_step() {
        let session = ScanSession::default();
        assert_eq!(session.current_step(), Some(SCAN_SEQUENCE[0]));
        assert!(session.captured().is_empty());
        assert!(!session.is_complete());
        assert!(session.samples().is_none());
    }

    #[test]
    fn capture_advances_through_scan_sequence() {
        let mut session = ScanSession::default();
        session.capture(face(1));
        assert_eq!(session.current_step(), Some(SCAN_SEQUENCE[1]));
        assert_eq!(session.current_step().unwrap().center, CubeColor::Green);
        assert_eq!(session.captured(), &[face(1)]);
    }

    #[test]
    fn completes_after_six_faces_and_exposes_samples_in_scan_order() {
        let session = filled(6);
        assert!(session.is_complete());
        assert_eq!(session.current_step(), None);
        let samples = session.samples().unwrap();
        for (i, s) in samples.iter().enumerate() {
            assert_eq!(*s, face(i as u8).samples);
        }
    }

    #[test]
    fn capture_when_complete_is_a_no_op() {
        let mut session = filled(6);
        session.capture(face(99));
        assert_eq!(session.captured().len(), 6);
        assert_eq!(session.captured()[5], face(5));
    }

    #[test]
    fn undo_removes_last_face_and_reopens_its_step() {
        let mut session = filled(6);
        session.undo();
        assert!(!session.is_complete());
        assert_eq!(session.captured().len(), 5);
        assert_eq!(session.current_step(), Some(SCAN_SEQUENCE[5]));
        assert!(session.samples().is_none());
    }

    #[test]
    fn undo_on_empty_session_does_nothing() {
        let mut session = ScanSession::default();
        session.undo();
        assert!(session.captured().is_empty());
    }

    #[test]
    fn restart_clears_everything() {
        let mut session = filled(4);
        session.restart();
        assert!(session.captured().is_empty());
        assert_eq!(session.current_step(), Some(SCAN_SEQUENCE[0]));
    }
}
