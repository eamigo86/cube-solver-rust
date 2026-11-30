use std::f32::consts::PI;

const VALUE_WEIGHT: f32 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CubeColor {
    White,
    Yellow,
    Red,
    Orange,
    Blue,
    Green,
}

/// OpenCV 8-bit scale: h in [0, 180), s and v in [0, 255].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

pub fn rgb_to_hsv([r, g, b]: [u8; 3]) -> Hsv {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let max = r.max(g).max(b);
    let diff = max - r.min(g).min(b);
    let s = if max == 0.0 { 0.0 } else { 255.0 * diff / max };
    let mut h = if diff == 0.0 {
        0.0
    } else if max == r {
        60.0 * (g - b) / diff
    } else if max == g {
        120.0 + 60.0 * (b - r) / diff
    } else {
        240.0 + 60.0 * (r - g) / diff
    };
    if h < 0.0 {
        h += 360.0;
    }
    Hsv {
        h: (h / 2.0).round() % 180.0,
        s: s.round(),
        v: max,
    }
}

impl Hsv {
    fn to_cone(self) -> [f32; 3] {
        let angle = self.h * PI / 90.0;
        [
            self.s * angle.cos(),
            self.s * angle.sin(),
            self.v * VALUE_WEIGHT,
        ]
    }

    fn from_cone([x, y, z]: [f32; 3]) -> Self {
        let mut h = y.atan2(x) * 90.0 / PI;
        if h < 0.0 {
            h += 180.0;
        }
        Self {
            h,
            s: x.hypot(y),
            v: z / VALUE_WEIGHT,
        }
    }

    /// Squared euclidean distance in cone space, where hue wraps and low saturation collapses it.
    pub fn distance(&self, other: &Self) -> f32 {
        let (a, b) = (self.to_cone(), other.to_cone());
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
    }

    pub fn cone_mean(colors: &[Self]) -> Self {
        let n = colors.len() as f32;
        let mut sum = [0.0; 3];
        for c in colors {
            for (acc, v) in sum.iter_mut().zip(c.to_cone()) {
                *acc += v;
            }
        }
        Self::from_cone(sum.map(|v| v / n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hsv(h: f32, s: f32, v: f32) -> Hsv {
        Hsv { h, s, v }
    }

    #[test]
    fn converts_reference_colors_like_opencv() {
        let cases = [
            ([255, 0, 0], hsv(0.0, 255.0, 255.0)),
            ([0, 255, 0], hsv(60.0, 255.0, 255.0)),
            ([0, 0, 255], hsv(120.0, 255.0, 255.0)),
            ([255, 255, 255], hsv(0.0, 0.0, 255.0)),
            ([0, 0, 0], hsv(0.0, 0.0, 0.0)),
            ([255, 128, 0], hsv(15.0, 255.0, 255.0)),
        ];
        for (rgb, want) in cases {
            assert_eq!(rgb_to_hsv(rgb), want, "{rgb:?}");
        }
    }

    #[test]
    fn hue_wraps_around_the_circle() {
        let red_low = hsv(2.0, 255.0, 255.0);
        let red_high = hsv(178.0, 255.0, 255.0);
        let orange = hsv(15.0, 255.0, 255.0);
        assert!(red_low.distance(&red_high) * 5.0 < red_low.distance(&orange));
    }

    #[test]
    fn low_saturation_ignores_hue() {
        let a = hsv(0.0, 10.0, 250.0);
        let b = hsv(90.0, 10.0, 250.0);
        let yellow = hsv(30.0, 255.0, 255.0);
        let white = hsv(0.0, 10.0, 250.0);
        assert!(a.distance(&b) * 100.0 < white.distance(&yellow));
    }

    #[test]
    fn cone_mean_averages_hue_across_the_wrap() {
        let m = Hsv::cone_mean(&[hsv(2.0, 255.0, 255.0), hsv(178.0, 255.0, 255.0)]);
        assert!(m.h < 1.0 || m.h > 179.0, "h = {}", m.h);
    }
}
