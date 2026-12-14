use crate::domain::color::CubeColor;
use crate::domain::cube::ScanStep;
use crate::domain::moves::{Move, Turn};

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

const APP_NAME: &str = "Cube Solver";

pub fn versioned_title(version: &str) -> String {
    format!("{APP_NAME} (v{version})")
}

pub fn app_title() -> String {
    versioned_title(env!("CARGO_PKG_VERSION"))
}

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

pub fn drag_hint(lang: Lang) -> &'static str {
    pick(lang, "Drag to rotate", "Arrastra para girar")
}

pub fn speed_label(lang: Lang) -> &'static str {
    pick(lang, "Animation speed", "Velocidad de animación")
}

pub fn play_label(lang: Lang) -> &'static str {
    pick(lang, "Play", "Reproducir")
}

pub fn pause_label(lang: Lang) -> &'static str {
    pick(lang, "Pause", "Pausar")
}

pub fn click_move_hint(lang: Lang) -> &'static str {
    pick(
        lang,
        "Click a move to jump to it · right-click to animate up to it",
        "Haz clic en un movimiento para saltar a él · clic derecho para animar hasta él",
    )
}

pub fn all_captured(lang: Lang) -> &'static str {
    pick(lang, "All faces captured", "Todas las caras capturadas")
}

pub fn solving(lang: Lang) -> &'static str {
    pick(lang, "Solving…", "Resolviendo…")
}

pub fn what_we_read(lang: Lang) -> &'static str {
    pick(lang, "What we read", "Lo que leímos")
}

pub fn solved_headline(lang: Lang, moves: usize) -> String {
    match (lang, moves) {
        (Lang::En, 0) => "Your cube is already solved".into(),
        (Lang::En, 1) => "Solved in 1 move".into(),
        (Lang::En, n) => format!("Solved in {n} moves"),
        (Lang::Es, 0) => "Tu cubo ya está resuelto".into(),
        (Lang::Es, 1) => "Resuelto en 1 movimiento".into(),
        (Lang::Es, n) => format!("Resuelto en {n} movimientos"),
    }
}

/// Text around the two color chips: facing color first, then the top color.
/// No edge spaces: the flex gap between the pieces provides the spacing.
pub fn hold_cube(lang: Lang) -> (&'static str, &'static str, &'static str) {
    match lang {
        Lang::En => (
            "Hold the cube with the",
            "center facing you and the",
            "center on top.",
        ),
        Lang::Es => (
            "Sostén el cubo con el centro",
            "hacia ti y el centro",
            "arriba.",
        ),
    }
}

pub fn notation_tab(lang: Lang) -> &'static str {
    pick(lang, "Notation", "Notación")
}

pub fn steps_tab(lang: Lang) -> &'static str {
    pick(lang, "Step by step", "Paso a paso")
}

pub fn copy_label(lang: Lang) -> &'static str {
    pick(lang, "Copy", "Copiar")
}

pub fn copied_label(lang: Lang) -> &'static str {
    pick(lang, "Copied", "Copiado")
}

/// `index` is zero-based.
pub fn step_counter(lang: Lang, index: usize, total: usize) -> String {
    match lang {
        Lang::En => format!("Step {} of {total}", index + 1),
        Lang::Es => format!("Paso {} de {total}", index + 1),
    }
}

pub fn turn_instruction(lang: Lang, mv: Move) -> String {
    let center = color_name(lang, mv.face.center()).to_uppercase();
    match (lang, mv.turn) {
        (Lang::En, Turn::Clockwise) => format!("Turn the face with the {center} center clockwise"),
        (Lang::En, Turn::Double) => format!("Turn the face with the {center} center twice"),
        (Lang::En, Turn::CounterClockwise) => {
            format!("Turn the face with the {center} center counter-clockwise")
        }
        (Lang::Es, Turn::Clockwise) => {
            format!("Gira la cara con el centro {center} en sentido horario")
        }
        (Lang::Es, Turn::Double) => format!("Gira la cara con el centro {center} dos veces"),
        (Lang::Es, Turn::CounterClockwise) => {
            format!("Gira la cara con el centro {center} en sentido antihorario")
        }
    }
}

pub fn clockwise_hint(lang: Lang) -> &'static str {
    pick(
        lang,
        "Clockwise means as seen looking straight at that face.",
        "Horario es el sentido visto mirando de frente a esa cara.",
    )
}

pub fn previous_label(lang: Lang) -> &'static str {
    pick(lang, "Previous", "Anterior")
}

pub fn next_label(lang: Lang) -> &'static str {
    pick(lang, "Next", "Siguiente")
}

pub fn all_done(lang: Lang) -> &'static str {
    pick(
        lang,
        "Done! Your cube is solved.",
        "¡Listo! Tu cubo está resuelto.",
    )
}

pub fn invalid_scan_title(lang: Lang) -> &'static str {
    pick(lang, "Invalid scan", "Escaneo no válido")
}

pub fn invalid_scan_message(lang: Lang) -> &'static str {
    pick(
        lang,
        "We couldn't read a valid cube. Compare the colors on the left with your cube, improve the lighting and scan again.",
        "No pudimos leer un cubo válido. Compara los colores de la izquierda con tu cubo, mejora la iluminación y escanea de nuevo.",
    )
}

pub fn scan_again(lang: Lang) -> &'static str {
    pick(lang, "Scan again", "Escanear de nuevo")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::color::CubeColor;
    use crate::domain::cube::SCAN_SEQUENCE;
    use crate::domain::moves::parse_moves;

    const ALL_COLORS: [CubeColor; 6] = [
        CubeColor::White,
        CubeColor::Yellow,
        CubeColor::Red,
        CubeColor::Orange,
        CubeColor::Blue,
        CubeColor::Green,
    ];

    #[test]
    fn drag_hint_is_translated() {
        assert_eq!(drag_hint(Lang::En), "Drag to rotate");
        assert_eq!(drag_hint(Lang::Es), "Arrastra para girar");
    }

    #[test]
    fn title_carries_the_version() {
        assert_eq!(versioned_title("0.1.0"), "Cube Solver (v0.1.0)");
    }

    #[test]
    fn app_title_uses_the_cargo_version() {
        assert!(app_title().ends_with(concat!("(v", env!("CARGO_PKG_VERSION"), ")")));
    }

    #[test]
    fn speed_label_is_translated() {
        assert_eq!(speed_label(Lang::En), "Animation speed");
        assert_eq!(speed_label(Lang::Es), "Velocidad de animación");
    }

    #[test]
    fn play_and_pause_are_translated() {
        assert_eq!(play_label(Lang::En), "Play");
        assert_eq!(play_label(Lang::Es), "Reproducir");
        assert_eq!(pause_label(Lang::En), "Pause");
        assert_eq!(pause_label(Lang::Es), "Pausar");
    }

    #[test]
    fn move_hint_is_translated() {
        assert_eq!(
            click_move_hint(Lang::En),
            "Click a move to jump to it · right-click to animate up to it"
        );
        assert_eq!(
            click_move_hint(Lang::Es),
            "Haz clic en un movimiento para saltar a él · clic derecho para animar hasta él"
        );
    }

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

    #[test]
    fn solved_headline_handles_zero_one_and_many_moves() {
        assert_eq!(solved_headline(Lang::En, 0), "Your cube is already solved");
        assert_eq!(solved_headline(Lang::En, 1), "Solved in 1 move");
        assert_eq!(solved_headline(Lang::En, 7), "Solved in 7 moves");
        assert_eq!(solved_headline(Lang::Es, 0), "Tu cubo ya está resuelto");
        assert_eq!(solved_headline(Lang::Es, 1), "Resuelto en 1 movimiento");
        assert_eq!(solved_headline(Lang::Es, 7), "Resuelto en 7 movimientos");
    }

    #[test]
    fn turn_instruction_names_the_face_and_the_turn() {
        let mv = |text: &str| parse_moves(text).unwrap()[0];
        assert_eq!(
            turn_instruction(Lang::En, mv("R")),
            "Turn the face with the BLUE center clockwise"
        );
        assert_eq!(
            turn_instruction(Lang::En, mv("U2")),
            "Turn the face with the YELLOW center twice"
        );
        assert_eq!(
            turn_instruction(Lang::En, mv("F'")),
            "Turn the face with the ORANGE center counter-clockwise"
        );
        assert_eq!(
            turn_instruction(Lang::Es, mv("L")),
            "Gira la cara con el centro VERDE en sentido horario"
        );
        assert_eq!(
            turn_instruction(Lang::Es, mv("D2")),
            "Gira la cara con el centro BLANCO dos veces"
        );
        assert_eq!(
            turn_instruction(Lang::Es, mv("B'")),
            "Gira la cara con el centro ROJO en sentido antihorario"
        );
    }

    #[test]
    fn orientation_hint_surrounds_the_two_colors_without_edge_spaces() {
        assert_eq!(
            hold_cube(Lang::En),
            (
                "Hold the cube with the",
                "center facing you and the",
                "center on top."
            )
        );
        assert_eq!(
            hold_cube(Lang::Es),
            (
                "Sostén el cubo con el centro",
                "hacia ti y el centro",
                "arriba."
            )
        );
    }

    #[test]
    fn step_counter_and_labels_match_in_both_languages() {
        assert_eq!(step_counter(Lang::En, 2, 9), "Step 3 of 9");
        assert_eq!(step_counter(Lang::Es, 2, 9), "Paso 3 de 9");
        assert_eq!(what_we_read(Lang::En), "What we read");
        assert_eq!(what_we_read(Lang::Es), "Lo que leímos");
        assert_eq!(notation_tab(Lang::Es), "Notación");
        assert_eq!(steps_tab(Lang::Es), "Paso a paso");
        assert_eq!(
            (copy_label(Lang::En), copied_label(Lang::En)),
            ("Copy", "Copied")
        );
        assert_eq!(
            (copy_label(Lang::Es), copied_label(Lang::Es)),
            ("Copiar", "Copiado")
        );
        assert_eq!(
            (previous_label(Lang::En), next_label(Lang::En)),
            ("Previous", "Next")
        );
        assert_eq!(
            (previous_label(Lang::Es), next_label(Lang::Es)),
            ("Anterior", "Siguiente")
        );
        assert_eq!(scan_again(Lang::En), "Scan again");
        assert_eq!(scan_again(Lang::Es), "Escanear de nuevo");
        assert_eq!(all_done(Lang::En), "Done! Your cube is solved.");
        assert_eq!(all_done(Lang::Es), "¡Listo! Tu cubo está resuelto.");
        assert!(clockwise_hint(Lang::En).contains("looking straight at that face"));
        assert!(clockwise_hint(Lang::Es).contains("de frente a esa cara"));
    }

    #[test]
    fn invalid_scan_message_tells_the_user_how_to_recover() {
        assert_eq!(invalid_scan_title(Lang::En), "Invalid scan");
        assert_eq!(invalid_scan_title(Lang::Es), "Escaneo no válido");
        assert_eq!(
            invalid_scan_message(Lang::En),
            "We couldn't read a valid cube. Compare the colors on the left with your cube, improve the lighting and scan again."
        );
        assert_eq!(
            invalid_scan_message(Lang::Es),
            "No pudimos leer un cubo válido. Compara los colores de la izquierda con tu cubo, mejora la iluminación y escanea de nuevo."
        );
    }
}
