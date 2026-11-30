use crate::domain::sampling::grid_rect;

pub const PANEL_WIDTH: f32 = 320.0;
pub const PREVIEW_PADDING: f32 = 16.0;
pub const PANEL_PADDING: f32 = 24.0;
pub const PANEL_BORDER: f32 = 1.0;

/// Width available to the side panel's children.
pub fn panel_content_width() -> f32 {
    PANEL_WIDTH - PANEL_BORDER - 2.0 * PANEL_PADDING
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Largest rect with the content's aspect ratio that fits the container, centered.
pub fn fit_rect(container: (f32, f32), content: (f32, f32)) -> Rect {
    let scale = (container.0 / content.0).min(container.1 / content.1);
    let (w, h) = (content.0 * scale, content.1 * scale);
    Rect {
        x: (container.0 - w) / 2.0,
        y: (container.1 - h) / 2.0,
        w,
        h,
    }
}

/// Where `sample_face_rgb`'s grid lands inside the camera image drawn at `fit`.
pub fn grid_display_rect(fit: Rect, cam: (u32, u32)) -> Rect {
    let scale = fit.w / cam.0 as f32;
    let g = grid_rect(cam.0 as usize, cam.1 as usize);
    Rect {
        x: fit.x + g.x as f32 * scale,
        y: fit.y + g.y as f32 * scale,
        w: g.size as f32 * scale,
        h: g.size as f32 * scale,
    }
}

/// Space left for the preview once the title bar, side panel and padding are taken out.
pub fn preview_area(viewport: (f32, f32), title_bar: f32, panel: f32, padding: f32) -> (f32, f32) {
    (
        (viewport.0 - panel - 2.0 * padding).max(0.0),
        (viewport.1 - title_bar - 2.0 * padding).max(0.0),
    )
}

/// Hint dot in the middle cell of a 3x3 grid.
pub fn center_dot(grid: Rect) -> Rect {
    let cell = grid.w / 3.0;
    let d = cell / 4.0;
    Rect {
        x: grid.x + cell + (cell - d) / 2.0,
        y: grid.y + cell + (cell - d) / 2.0,
        w: d,
        h: d,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_content_width_excludes_padding_and_border() {
        assert_eq!(panel_content_width(), 271.0);
    }

    #[test]
    fn fit_rect_letterboxes_a_wide_container_vertically_when_content_is_wider() {
        let fit = fit_rect((400.0, 900.0), (1280.0, 720.0));
        assert_eq!(
            fit,
            Rect {
                x: 0.0,
                y: 337.5,
                w: 400.0,
                h: 225.0
            }
        );
    }

    #[test]
    fn fit_rect_pillarboxes_when_the_container_is_wider() {
        let fit = fit_rect((1000.0, 360.0), (1280.0, 720.0));
        assert_eq!(
            fit,
            Rect {
                x: 180.0,
                y: 0.0,
                w: 640.0,
                h: 360.0
            }
        );
    }

    #[test]
    fn grid_display_rect_scales_the_sampled_square_into_the_fitted_image() {
        let fit = Rect {
            x: 10.0,
            y: 20.0,
            w: 640.0,
            h: 360.0,
        };
        let grid = grid_display_rect(fit, (1280, 720));
        assert_eq!(
            grid,
            Rect {
                x: 258.0,
                y: 128.0,
                w: 144.0,
                h: 144.0
            }
        );
    }

    #[test]
    fn preview_area_is_what_the_panel_title_bar_and_padding_leave() {
        assert_eq!(
            preview_area((1100.0, 720.0), 34.0, 320.0, 16.0),
            (748.0, 654.0)
        );
    }

    #[test]
    fn preview_area_never_goes_negative() {
        assert_eq!(preview_area((100.0, 40.0), 34.0, 320.0, 16.0), (0.0, 0.0));
    }

    #[test]
    fn center_dot_sits_in_the_middle_cell() {
        let grid = Rect {
            x: 258.0,
            y: 128.0,
            w: 144.0,
            h: 144.0,
        };
        assert_eq!(
            center_dot(grid),
            Rect {
                x: 324.0,
                y: 194.0,
                w: 12.0,
                h: 12.0
            }
        );
    }
}
