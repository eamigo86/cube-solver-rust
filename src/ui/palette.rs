use gpui_kit::{rgb, Rgba};

use crate::domain::color::CubeColor;

pub fn sticker_rgb(color: CubeColor) -> [u8; 3] {
    match color {
        CubeColor::White => [0xF4, 0xF4, 0xF4],
        CubeColor::Yellow => [0xFF, 0xD5, 0x00],
        CubeColor::Red => [0xC4, 0x1E, 0x3A],
        CubeColor::Orange => [0xFF, 0x58, 0x00],
        CubeColor::Blue => [0x00, 0x51, 0xBA],
        CubeColor::Green => [0x00, 0x9E, 0x60],
    }
}

pub fn rgb_color([r, g, b]: [u8; 3]) -> Rgba {
    rgb(u32::from_be_bytes([0, r, g, b]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::color::CubeColor;

    #[test]
    fn stickers_use_the_standard_cube_colors() {
        assert_eq!(sticker_rgb(CubeColor::White), [0xF4, 0xF4, 0xF4]);
        assert_eq!(sticker_rgb(CubeColor::Yellow), [0xFF, 0xD5, 0x00]);
        assert_eq!(sticker_rgb(CubeColor::Red), [0xC4, 0x1E, 0x3A]);
        assert_eq!(sticker_rgb(CubeColor::Orange), [0xFF, 0x58, 0x00]);
        assert_eq!(sticker_rgb(CubeColor::Blue), [0x00, 0x51, 0xBA]);
        assert_eq!(sticker_rgb(CubeColor::Green), [0x00, 0x9E, 0x60]);
    }

    #[test]
    fn rgb_triples_convert_to_gpui_colors() {
        assert_eq!(rgb_color([0x00, 0x51, 0xBA]), gpui_kit::rgb(0x0051BA));
    }
}
