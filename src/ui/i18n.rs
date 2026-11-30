use crate::domain::color::CubeColor;
use crate::domain::cube::ScanStep;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

impl Lang {
    pub fn toggled(self) -> Self {
        match self {
            Lang::En => Lang::Es,
            Lang::Es => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        pick(self, "EN", "ES")
    }
}

fn pick(lang: Lang, en: &'static str, es: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::Es => es,
    }
}

pub const APP_TITLE: &str = "Cube Solver";

/// `dark` is the current theme; the tooltip names the one the button switches to.
pub fn theme_toggle_tooltip(lang: Lang, dark: bool) -> &'static str {
    match (lang, dark) {
        (Lang::En, true) => "Switch to light theme",
        (Lang::En, false) => "Switch to dark theme",
        (Lang::Es, true) => "Cambiar a tema claro",
        (Lang::Es, false) => "Cambiar a tema oscuro",
    }
}

pub fn language_toggle_tooltip(lang: Lang) -> &'static str {
    pick(lang, "Change language", "Cambiar idioma")
}

pub fn camera_starting(lang: Lang) -> &'static str {
    pick(lang, "Starting camera…", "Iniciando cámara…")
}

pub fn camera_unavailable(lang: Lang) -> &'static str {
    pick(lang, "Camera unavailable", "Cámara no disponible")
}

pub fn camera_unavailable_hint(lang: Lang) -> &'static str {
    pick(
        lang,
        "On macOS, allow camera access in System Settings > Privacy & Security > Camera. You can also pick another camera.",
        "En macOS, permite el acceso a la cámara en Ajustes del Sistema > Privacidad y seguridad > Cámara. También puedes elegir otra cámara.",
    )
}

pub fn camera_selector_label(lang: Lang) -> &'static str {
    pick(lang, "Camera", "Cámara")
}

/// `index` is zero-based.
pub fn step_header(lang: Lang, index: usize, total: usize) -> String {
    match lang {
        Lang::En => format!("Face {} of {total}", index + 1),
        Lang::Es => format!("Cara {} de {total}", index + 1),
    }
}

pub fn color_name(lang: Lang, color: CubeColor) -> &'static str {
    let (en, es) = match color {
        CubeColor::White => ("White", "Blanco"),
        CubeColor::Yellow => ("Yellow", "Amarillo"),
        CubeColor::Red => ("Red", "Rojo"),
        CubeColor::Orange => ("Orange", "Naranja"),
        CubeColor::Blue => ("Blue", "Azul"),
        CubeColor::Green => ("Green", "Verde"),
    };
    pick(lang, en, es)
}

pub fn scan_instruction(lang: Lang, step: ScanStep) -> String {
    let center = color_name(lang, step.center).to_uppercase();
    let top = color_name(lang, step.top).to_uppercase();
    match lang {
        Lang::En => format!(
            "Show the face with the {center} center to the camera, with the {top} center on top."
        ),
        Lang::Es => format!(
            "Muestra a la cámara la cara con el centro {center}, con el centro {top} arriba."
        ),
    }
}

pub fn capture_label(lang: Lang) -> &'static str {
    pick(lang, "Capture", "Capturar")
}

pub fn capture_key_hint(lang: Lang) -> &'static str {
    pick(lang, "Space", "Espacio")
}

pub fn center_label(lang: Lang) -> &'static str {
    pick(lang, "Center", "Centro")
}

pub fn top_label(lang: Lang) -> &'static str {
    pick(lang, "Top", "Arriba")
}

pub fn undo_label(lang: Lang) -> &'static str {
    pick(lang, "Undo", "Deshacer")
}

pub fn restart_label(lang: Lang) -> &'static str {
    pick(lang, "Restart", "Reiniciar")
}

pub fn lighting_tip(lang: Lang) -> &'static str {
    pick(
        lang,
        "Tip: use even, bright lighting and avoid glare on the stickers.",
        "Consejo: usa una iluminación uniforme y evita los reflejos en las pegatinas.",
    )
}

pub fn all_captured(lang: Lang) -> &'static str {
    pick(lang, "All faces captured", "Todas las caras capturadas")
}

pub fn solving(lang: Lang) -> &'static str {
    pick(lang, "Solving…", "Resolviendo…")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::color::CubeColor;
    use crate::domain::cube::SCAN_SEQUENCE;

    const ALL_COLORS: [CubeColor; 6] = [
        CubeColor::White,
        CubeColor::Yellow,
        CubeColor::Red,
        CubeColor::Orange,
        CubeColor::Blue,
        CubeColor::Green,
    ];

    #[test]
    fn every_color_has_a_name_in_both_languages() {
        for lang in [Lang::En, Lang::Es] {
            for color in ALL_COLORS {
                assert!(!color_name(lang, color).is_empty());
            }
        }
    }

    #[test]
    fn spanish_color_names_are_distinct() {
        let names: std::collections::HashSet<_> = ALL_COLORS
            .iter()
            .map(|&c| color_name(Lang::Es, c))
            .collect();
        assert_eq!(names.len(), 6);
    }

    #[test]
    fn step_header_counts_faces() {
        assert_eq!(step_header(Lang::En, 1, 6), "Face 2 of 6");
        assert_eq!(step_header(Lang::Es, 1, 6), "Cara 2 de 6");
    }

    #[test]
    fn scan_instruction_names_center_and_top() {
        assert_eq!(
            scan_instruction(Lang::En, SCAN_SEQUENCE[1]),
            "Show the face with the GREEN center to the camera, with the YELLOW center on top."
        );
        assert_eq!(
            scan_instruction(Lang::Es, SCAN_SEQUENCE[1]),
            "Muestra a la cámara la cara con el centro VERDE, con el centro AMARILLO arriba."
        );
    }

    #[test]
    fn every_scan_step_has_an_instruction_in_both_languages() {
        for lang in [Lang::En, Lang::Es] {
            for step in SCAN_SEQUENCE {
                assert!(scan_instruction(lang, step)
                    .contains(&color_name(lang, step.top).to_uppercase()));
            }
        }
    }

    #[test]
    fn language_toggles_between_en_and_es() {
        assert_eq!(Lang::En.toggled(), Lang::Es);
        assert_eq!(Lang::Es.toggled(), Lang::En);
        assert_eq!((Lang::En.code(), Lang::Es.code()), ("EN", "ES"));
    }

    #[test]
    fn theme_tooltip_names_the_target_theme() {
        assert_eq!(
            theme_toggle_tooltip(Lang::En, true),
            "Switch to light theme"
        );
        assert_eq!(
            theme_toggle_tooltip(Lang::En, false),
            "Switch to dark theme"
        );
        assert_eq!(theme_toggle_tooltip(Lang::Es, true), "Cambiar a tema claro");
        assert_eq!(
            theme_toggle_tooltip(Lang::Es, false),
            "Cambiar a tema oscuro"
        );
    }

    #[test]
    fn camera_texts_match_in_both_languages() {
        assert_eq!(camera_starting(Lang::En), "Starting camera…");
        assert_eq!(camera_starting(Lang::Es), "Iniciando cámara…");
        assert_eq!(camera_unavailable(Lang::Es), "Cámara no disponible");
        assert!(camera_unavailable_hint(Lang::En)
            .contains("System Settings > Privacy & Security > Camera"));
        assert!(camera_unavailable_hint(Lang::Es)
            .contains("Ajustes del Sistema > Privacidad y seguridad > Cámara"));
    }

    #[test]
    fn action_labels_match_in_both_languages() {
        assert_eq!(capture_label(Lang::En), "Capture");
        assert_eq!(capture_label(Lang::Es), "Capturar");
        assert_eq!(capture_key_hint(Lang::En), "Space");
        assert_eq!(capture_key_hint(Lang::Es), "Espacio");
        assert_eq!(center_label(Lang::En), "Center");
        assert_eq!(center_label(Lang::Es), "Centro");
        assert_eq!(top_label(Lang::En), "Top");
        assert_eq!(top_label(Lang::Es), "Arriba");
        assert_eq!(undo_label(Lang::Es), "Deshacer");
        assert_eq!(restart_label(Lang::Es), "Reiniciar");
        assert_eq!(all_captured(Lang::Es), "Todas las caras capturadas");
        assert_eq!(solving(Lang::En), "Solving…");
        assert_eq!(solving(Lang::Es), "Resolviendo…");
    }
}
