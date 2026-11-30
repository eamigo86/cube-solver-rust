/// Converts tightly packed RGB to BGRA (GPUI's `RenderImage` byte order, alpha 255)
/// and mirrors each row horizontally (like OpenCV `cv::flip(frame, frame, 1)`).
pub fn rgb_to_bgra_mirrored(rgb: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * 4);
    for row in rgb.chunks_exact(width * 3).take(height) {
        for px in row.as_chunks::<3>().0.iter().rev() {
            out.extend_from_slice(&[px[2], px[1], px[0], 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrors_2x2_and_converts_to_bgra() {
        // rows: [R G] / [B W]
        let rgb = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        let out = rgb_to_bgra_mirrored(&rgb, 2, 2);
        // mirrored rows: [G R] / [W B], pixels as B,G,R,A
        assert_eq!(
            out,
            [0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255, 255, 0, 0, 255]
        );
    }

    #[test]
    fn reverses_3x1_row_and_sets_alpha() {
        let rgb = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        let out = rgb_to_bgra_mirrored(&rgb, 3, 1);
        assert_eq!(out, [9, 8, 7, 255, 6, 5, 4, 255, 3, 2, 1, 255]);
        assert_eq!(out.len(), 3 * 4);
    }
}
