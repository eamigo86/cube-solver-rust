/// Animation speed multiplier: 0.5x to 3x in 0.5x steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationSpeed(f32);

impl AnimationSpeed {
    pub const MIN: f32 = 0.5;
    pub const MAX: f32 = 3.0;
    pub const STEP: f32 = 0.5;

    pub fn new(value: f32) -> Self {
        if value.is_nan() {
            return Self::default();
        }
        let snapped = (value / Self::STEP).round() * Self::STEP;
        Self(snapped.clamp(Self::MIN, Self::MAX))
    }

    pub fn value(self) -> f32 {
        self.0
    }

    pub fn label(self) -> String {
        if self.0.fract() == 0.0 {
            format!("{}x", self.0)
        } else {
            format!("{:.1}x", self.0)
        }
    }
}

impl Default for AnimationSpeed {
    fn default() -> Self {
        Self(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::AnimationSpeed;

    #[test]
    fn default_is_normal_speed() {
        assert_eq!(AnimationSpeed::default().value(), 1.0);
    }

    #[test]
    fn values_are_clamped_to_the_range() {
        assert_eq!(AnimationSpeed::new(0.0).value(), 0.5);
        assert_eq!(AnimationSpeed::new(9.0).value(), 3.0);
        assert_eq!(AnimationSpeed::new(f32::NAN).value(), 1.0);
    }

    #[test]
    fn values_snap_to_half_steps() {
        assert_eq!(AnimationSpeed::new(1.2).value(), 1.0);
        assert_eq!(AnimationSpeed::new(1.3).value(), 1.5);
        assert_eq!(AnimationSpeed::new(2.74).value(), 2.5);
    }

    #[test]
    fn label_drops_a_zero_fraction() {
        assert_eq!(AnimationSpeed::new(1.0).label(), "1x");
        assert_eq!(AnimationSpeed::new(1.5).label(), "1.5x");
        assert_eq!(AnimationSpeed::new(3.0).label(), "3x");
        assert_eq!(AnimationSpeed::new(0.5).label(), "0.5x");
    }
}
