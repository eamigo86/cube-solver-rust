use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

use super::geometry::Rect;
use super::palette::sticker_rgb;
use crate::application::speed::AnimationSpeed;
use crate::domain::color::CubeColor;
use crate::domain::cube_state::{CubeState, Sticker};
use crate::domain::moves::Move;

pub const CAMERA_DISTANCE: f32 = 9.25;
pub const DRAG_RADIANS_PER_PIXEL: f32 = 0.01;
pub const MAX_PITCH: f32 = 85.0 * PI / 180.0;

const BODY_HALF: f32 = 0.47;
const BODY_RGB: [u8; 3] = [0x18, 0x18, 0x1C];
const STICKER_HALF: f32 = 0.35;
const STICKER_OFFSET: f32 = 0.475;
const CORNER_RADIUS: f32 = 0.09;
const CORNER_SEGMENTS: usize = 3;
const AMBIENT: f32 = 0.55;
const KEY_LIGHT: [f32; 3] = [4.0, 7.0, 5.0];
/// Radius of the sphere around the cube that is fitted into the viewport, so the cube keeps its
/// size while it rotates.
const BOUNDING_RADIUS: f32 = 2.6;
const FIT_MARGIN: f32 = 0.92;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for Camera {
    /// The reference viewpoint (5.1, 4.6, 6.2): U, F and R are visible.
    fn default() -> Self {
        Self {
            yaw: 5.1_f32.atan2(6.2),
            pitch: 4.6_f32.atan2(5.1_f32.hypot(6.2)),
        }
    }
}

impl Camera {
    pub fn drag(&mut self, dx_px: f32, dy_px: f32) {
        self.yaw -= dx_px * DRAG_RADIANS_PER_PIXEL;
        self.pitch = (self.pitch + dy_px * DRAG_RADIANS_PER_PIXEL).clamp(-MAX_PITCH, MAX_PITCH);
    }
}

pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn turn_duration(fast: bool, speed: AnimationSpeed) -> Duration {
    let base_ms = if fast { 260.0 } else { 520.0 };
    Duration::from_millis((base_ms / speed.value()).round() as u64)
}

#[derive(Debug, Clone)]
pub struct Face3 {
    pub verts: Vec<[f32; 3]>,
    pub normal: [f32; 3],
    pub base: [u8; 3],
    pub sticker: Option<CubeColor>,
}

/// One cubie: its body faces and stickers, depth-sorted as a unit.
#[derive(Debug, Clone)]
pub struct Piece {
    pub center: [f32; 3],
    pub faces: Vec<Face3>,
}

fn rotate_about(v: [f32; 3], axis: usize, angle: f32) -> [f32; 3] {
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    let (sin, cos) = angle.sin_cos();
    let mut out = v;
    out[b] = cos * v[b] - sin * v[c];
    out[c] = sin * v[b] + cos * v[c];
    out
}

fn to_f32(v: [i8; 3]) -> [f32; 3] {
    v.map(f32::from)
}

fn add_scaled(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + b[i] * k)
}

fn normal_axis(normal: [f32; 3]) -> usize {
    (0..3)
        .find(|&i| normal[i] != 0.0)
        .expect("axis-aligned normal")
}

/// Counter-clockwise outline of a square with optionally rounded corners, in tangent space.
fn outline(half: f32, radius: f32) -> Vec<[f32; 2]> {
    if radius == 0.0 {
        return vec![[-half, -half], [half, -half], [half, half], [-half, half]];
    }
    let inner = half - radius;
    let mut points = Vec::new();
    for (corner, [sx, sy]) in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0_f32]]
        .into_iter()
        .enumerate()
    {
        for step in 0..=CORNER_SEGMENTS {
            let a = (corner as f32 + step as f32 / CORNER_SEGMENTS as f32) * FRAC_PI_2;
            points.push([inner * sx + a.cos() * radius, inner * sy + a.sin() * radius]);
        }
    }
    points
}

fn flat_face(
    center: [f32; 3],
    normal: [f32; 3],
    half: f32,
    radius: f32,
    base: [u8; 3],
    sticker: Option<CubeColor>,
) -> Face3 {
    let axis = normal_axis(normal);
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let verts = outline(half, radius)
        .into_iter()
        .map(|[a, b]| {
            let mut p = center;
            p[u] += a;
            p[v] += b;
            p
        })
        .collect();
    Face3 {
        verts,
        normal,
        base,
        sticker,
    }
}

fn piece(cubie: [i8; 3], stickers: &[&Sticker]) -> Piece {
    let center = to_f32(cubie);
    let mut faces = Vec::with_capacity(6 + stickers.len());
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            let mut normal = [0.0; 3];
            normal[axis] = sign;
            let face_center = add_scaled(center, normal, BODY_HALF);
            faces.push(flat_face(
                face_center,
                normal,
                BODY_HALF,
                0.0,
                BODY_RGB,
                None,
            ));
        }
    }
    for s in stickers {
        let normal = to_f32(s.normal);
        let face_center = add_scaled(center, normal, STICKER_OFFSET);
        faces.push(flat_face(
            face_center,
            normal,
            STICKER_HALF,
            CORNER_RADIUS,
            sticker_rgb(s.color),
            Some(s.color),
        ));
    }
    Piece { center, faces }
}

/// `anim` is an in-flight move and its linear progress in 0..=1; at 1 the geometry equals
/// the state after `apply`.
pub fn build_scene(state: &CubeState, anim: Option<(Move, f32)>) -> Vec<Piece> {
    let mut groups: Vec<([i8; 3], Vec<&Sticker>)> = Vec::new();
    for s in &state.stickers {
        match groups.iter_mut().find(|(cubie, _)| *cubie == s.cubie) {
            Some((_, stickers)) => stickers.push(s),
            None => groups.push((s.cubie, vec![s])),
        }
    }
    let turning = anim.map(|(mv, t)| {
        let (axis, layer, angle) = mv.axis_and_layer();
        (axis, layer, angle * ease_out_cubic(t))
    });
    groups
        .into_iter()
        .map(|(cubie, stickers)| {
            let mut piece = piece(cubie, &stickers);
            if let Some((axis, _, angle)) = turning.filter(|&(axis, layer, _)| cubie[axis] == layer)
            {
                piece.center = rotate_about(piece.center, axis, angle);
                for face in &mut piece.faces {
                    face.normal = rotate_about(face.normal, axis, angle);
                    for v in &mut face.verts {
                        *v = rotate_about(*v, axis, angle);
                    }
                }
            }
            piece
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct Polygon {
    pub points: Vec<[f32; 2]>,
    pub rgb: [u8; 3],
    pub sticker: Option<CubeColor>,
    pub depth: f32,
}

/// Yaw about +y, then pitch about +x; the camera ends up on +z.
fn to_view(camera: Camera, p: [f32; 3]) -> [f32; 3] {
    let (sy, cy) = camera.yaw.sin_cos();
    let (sp, cp) = camera.pitch.sin_cos();
    let (x, y, z) = (p[0] * cy - p[2] * sy, p[1], p[0] * sy + p[2] * cy);
    [x, y * cp - z * sp, y * sp + z * cp]
}

/// Pixels per unit of x/depth: the bounding sphere at the camera distance fills `FIT_MARGIN`
/// of the smaller viewport half-extent.
fn focal(area: Rect) -> f32 {
    let tangent = (CAMERA_DISTANCE.powi(2) - BOUNDING_RADIUS.powi(2)).sqrt();
    area.w.min(area.h) / 2.0 * FIT_MARGIN * tangent / BOUNDING_RADIUS
}

fn to_screen(area: Rect, focal: f32, v: [f32; 3]) -> [f32; 2] {
    let depth = CAMERA_DISTANCE - v[2];
    [
        area.x + area.w / 2.0 + focal * v[0] / depth,
        area.y + area.h / 2.0 - focal * v[1] / depth,
    ]
}

pub fn project_point(camera: Camera, area: Rect, p: [f32; 3]) -> [f32; 2] {
    to_screen(area, focal(area), to_view(camera, p))
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

/// Brightness factor for a world-space normal: ambient plus a diffuse key light.
pub fn lambert(normal: [f32; 3]) -> f32 {
    let light_len = dot(KEY_LIGHT, KEY_LIGHT).sqrt();
    let normal_len = dot(normal, normal).sqrt();
    AMBIENT + (1.0 - AMBIENT) * (dot(normal, KEY_LIGHT) / (light_len * normal_len)).max(0.0)
}

fn shade(rgb: [u8; 3], factor: f32) -> [u8; 3] {
    rgb.map(|c| (f32::from(c) * factor).round().min(255.0) as u8)
}

/// Visible faces, farthest cubie first; each cubie's body is followed by its stickers.
pub fn project_scene(pieces: &[Piece], camera: Camera, area: Rect) -> Vec<Polygon> {
    let focal = focal(area);
    let eye = [0.0, 0.0, CAMERA_DISTANCE];
    let mut ordered: Vec<(f32, &Piece)> = pieces
        .iter()
        .map(|p| (CAMERA_DISTANCE - to_view(camera, p.center)[2], p))
        .collect();
    ordered.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut polygons = Vec::new();
    for (depth, piece) in ordered {
        let mut visible: Vec<&Face3> = piece
            .faces
            .iter()
            .filter(|f| {
                let n = to_view(camera, f.normal);
                let v = to_view(camera, f.verts[0]);
                dot(n, add_scaled(eye, v, -1.0)) > 0.0
            })
            .collect();
        visible.sort_by_key(|f| f.sticker.is_some());
        polygons.extend(visible.into_iter().map(|f| {
            Polygon {
                points: f
                    .verts
                    .iter()
                    .map(|&v| to_screen(area, focal, to_view(camera, v)))
                    .collect(),
                rgb: shade(f.base, lambert(f.normal)),
                sticker: f.sticker,
                depth,
            }
        }));
    }
    polygons
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;
    use std::time::Duration;

    use super::{
        build_scene, ease_out_cubic, lambert, project_point, project_scene, turn_duration, Camera,
        Piece, MAX_PITCH,
    };
    use crate::application::speed::AnimationSpeed;
    use crate::domain::color::CubeColor;
    use crate::domain::cube_state::CubeState;
    use crate::domain::moves::{parse_moves, Move};
    use crate::ui::geometry::Rect;

    const AREA: Rect = Rect {
        x: 20.0,
        y: 10.0,
        w: 400.0,
        h: 300.0,
    };

    fn mv(notation: &str) -> Move {
        parse_moves(notation).unwrap()[0]
    }

    fn scrambled() -> CubeState {
        let mut state = CubeState::solved();
        for m in parse_moves("R U F' L2 D B'").unwrap() {
            state.apply(m);
        }
        state
    }

    fn signature(pieces: &[Piece]) -> Vec<([u8; 3], [i32; 3])> {
        let mut out: Vec<_> = pieces
            .iter()
            .flat_map(|p| &p.faces)
            .map(|f| {
                let n = f.verts.len() as f32;
                let c = [0, 1, 2].map(|i| {
                    (f.verts.iter().map(|v| v[i]).sum::<f32>() / n * 1000.0).round() as i32
                });
                (f.base, c)
            })
            .collect();
        out.sort();
        out
    }

    #[test]
    fn scene_has_26_cubies_with_six_body_faces_and_54_stickers() {
        let pieces = build_scene(&CubeState::solved(), None);
        assert_eq!(pieces.len(), 26);
        let faces: Vec<_> = pieces.iter().flat_map(|p| &p.faces).collect();
        assert_eq!(faces.iter().filter(|f| f.sticker.is_some()).count(), 54);
        assert_eq!(faces.iter().filter(|f| f.sticker.is_none()).count(), 26 * 6);
    }

    #[test]
    fn default_camera_shows_only_the_u_f_and_r_stickers() {
        let polys = project_scene(
            &build_scene(&CubeState::solved(), None),
            Camera::default(),
            AREA,
        );
        let count = |color| polys.iter().filter(|p| p.sticker == Some(color)).count();
        assert_eq!(count(CubeColor::Yellow), 9);
        assert_eq!(count(CubeColor::Orange), 9);
        assert_eq!(count(CubeColor::Blue), 9);
        assert_eq!(polys.iter().filter(|p| p.sticker.is_some()).count(), 27);
    }

    #[test]
    fn default_camera_looks_from_the_reference_position() {
        let c = Camera::default();
        assert!((c.yaw - 5.1_f32.atan2(6.2)).abs() < 1e-6);
        assert!((c.pitch - 4.6_f32.atan2(5.1_f32.hypot(6.2))).abs() < 1e-6);
    }

    #[test]
    fn dragging_right_turns_the_cube_right_and_down_tips_it_toward_the_viewer() {
        let mut c = Camera {
            yaw: 0.0,
            pitch: 0.0,
        };
        c.drag(100.0, 50.0);
        assert!((c.yaw + 1.0).abs() < 1e-6);
        assert!((c.pitch - 0.5).abs() < 1e-6);
    }

    #[test]
    fn dragging_clamps_the_pitch() {
        let mut c = Camera::default();
        c.drag(0.0, 10_000.0);
        assert_eq!(c.pitch, MAX_PITCH);
        c.drag(0.0, -100_000.0);
        assert_eq!(c.pitch, -MAX_PITCH);
    }

    #[test]
    fn cube_center_projects_to_the_viewport_center() {
        for camera in [
            Camera::default(),
            Camera {
                yaw: 2.0,
                pitch: -0.7,
            },
        ] {
            let [x, y] = project_point(camera, AREA, [0.0, 0.0, 0.0]);
            assert!((x - (AREA.x + AREA.w / 2.0)).abs() < 1e-3);
            assert!((y - (AREA.y + AREA.h / 2.0)).abs() < 1e-3);
        }
    }

    #[test]
    fn cube_fits_inside_the_viewport_from_any_angle() {
        for camera in [
            Camera::default(),
            Camera {
                yaw: PI / 4.0,
                pitch: 0.6,
            },
        ] {
            let polys = project_scene(&build_scene(&CubeState::solved(), None), camera, AREA);
            for [x, y] in polys.iter().flat_map(|p| &p.points) {
                assert!(*x > AREA.x && *x < AREA.x + AREA.w);
                assert!(*y > AREA.y && *y < AREA.y + AREA.h);
            }
        }
    }

    #[test]
    fn polygons_are_ordered_far_to_near() {
        let mut camera = Camera::default();
        camera.drag(-120.0, 30.0);
        let polys = project_scene(&build_scene(&scrambled(), None), camera, AREA);
        assert!(polys.len() > 27);
        assert!(polys.windows(2).all(|w| w[0].depth >= w[1].depth));
    }

    #[test]
    fn stickers_are_drawn_after_their_own_cubie_body() {
        let polys = project_scene(
            &build_scene(&CubeState::solved(), None),
            Camera::default(),
            AREA,
        );
        let first_sticker = polys.iter().position(|p| p.sticker.is_some()).unwrap();
        assert!(polys[..first_sticker].iter().all(|p| p.sticker.is_none()));
        assert!(polys[first_sticker..].iter().any(|p| p.sticker.is_none()));
        assert!(polys
            .windows(2)
            .all(|w| w[0].depth > w[1].depth || w[0].sticker.is_none() || w[1].sticker.is_some()));
    }

    #[test]
    fn animation_at_zero_matches_the_state_before_the_move() {
        let state = scrambled();
        let before = signature(&build_scene(&state, None));
        for notation in ["R", "U'", "F2", "L", "D2", "B'"] {
            let at_start = build_scene(&state, Some((mv(notation), 0.0)));
            assert_eq!(signature(&at_start), before, "{notation}");
        }
    }

    #[test]
    fn animation_at_one_matches_the_state_after_the_move() {
        let state = scrambled();
        for notation in [
            "R", "R'", "R2", "U", "U'", "U2", "F", "F'", "F2", "L", "L'", "L2", "D", "D'", "D2",
            "B", "B'", "B2",
        ] {
            let m = mv(notation);
            let mut after = state.clone();
            after.apply(m);
            let at_end = build_scene(&state, Some((m, 1.0)));
            assert_eq!(
                signature(&at_end),
                signature(&build_scene(&after, None)),
                "{notation}"
            );
        }
    }

    #[test]
    fn mid_animation_moves_only_the_turning_layer() {
        let state = CubeState::solved();
        let still = build_scene(&state, None);
        let mid = build_scene(&state, Some((mv("U"), 0.5)));
        for (a, b) in still.iter().zip(&mid) {
            let moved = a.center != b.center;
            assert_eq!(
                moved,
                a.center[1] > 0.5 && !(a.center[0] == 0.0 && a.center[2] == 0.0)
            );
        }
    }

    #[test]
    fn easing_is_ease_out_cubic() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!((ease_out_cubic(0.5) - 0.875).abs() < 1e-6);
        let samples: Vec<f32> = (0..=20).map(|i| ease_out_cubic(i as f32 / 20.0)).collect();
        assert!(samples.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn turn_duration_scales_with_jump_and_chosen_speed() {
        let normal = AnimationSpeed::default();
        assert_eq!(turn_duration(false, normal), Duration::from_millis(520));
        assert_eq!(turn_duration(true, normal), Duration::from_millis(260));
        let double = AnimationSpeed::new(2.0);
        assert_eq!(turn_duration(false, double), Duration::from_millis(260));
        assert_eq!(turn_duration(true, double), Duration::from_millis(130));
        let slow = AnimationSpeed::new(0.5);
        assert_eq!(turn_duration(false, slow), Duration::from_millis(1040));
    }

    #[test]
    fn lambert_is_brightest_toward_the_light() {
        assert!(lambert([0.0, 1.0, 0.0]) > lambert([0.0, -1.0, 0.0]));
        assert!((lambert([0.0, -1.0, 0.0]) - 0.55).abs() < 1e-6);
        assert!(lambert([4.0, 7.0, 5.0]) <= 1.0 + 1e-6);
    }
}
