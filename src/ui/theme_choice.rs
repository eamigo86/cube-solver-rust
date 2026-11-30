/// Light/dark preference: tracks the system until the user toggles it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    #[default]
    System,
    Dark(bool),
}

impl ThemeChoice {
    pub fn resolve(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Dark(dark) => dark,
        }
    }

    /// `shown_dark` is the theme currently on screen.
    pub fn toggled(self, shown_dark: bool) -> Self {
        Self::Dark(!shown_dark)
    }

    pub fn follows_system(self) -> bool {
        self == Self::System
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_system_by_default() {
        let choice = ThemeChoice::default();
        assert!(choice.resolve(true));
        assert!(!choice.resolve(false));
    }

    #[test]
    fn toggling_pins_the_opposite_of_what_is_shown() {
        let from_dark = ThemeChoice::default().toggled(true);
        assert!(!from_dark.resolve(true));
        let from_light = ThemeChoice::default().toggled(false);
        assert!(from_light.resolve(false));
    }

    #[test]
    fn a_pinned_theme_ignores_system_changes() {
        let pinned = ThemeChoice::default().toggled(false);
        assert!(pinned.resolve(false));
        assert!(pinned.resolve(true));
        assert!(!pinned.follows_system());
    }

    #[test]
    fn toggling_again_flips_the_pinned_theme() {
        let pinned = ThemeChoice::default().toggled(false);
        assert!(!pinned.toggled(true).resolve(true));
    }
}
