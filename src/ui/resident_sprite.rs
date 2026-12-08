//! Shared modular resident rendering for rooms, profiles, and applicant cards.

use super::common::archetype_color;
use crate::assets::AssetManager;
use crate::building::{Apartment, DesignType};
use crate::tenant::{Tenant, TenantArchetype};
use macroquad::prelude::*;

const BODY_COLUMNS: f32 = 3.0;
const FACE_COLUMNS: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct ResidentStyle {
    name: &'static str,
    body_id: &'static str,
    face_id: &'static str,
    body_source_top: f32,
    body_source_height: f32,
    body_width_ratio: f32,
    head_height_ratio: f32,
    collar: Collar,
    body_anchor_x: [f32; 3],
    body_anchor_y: [f32; 3],
    soles_y: [f32; 3],
    seated_crop: f32,
    face_bounds: [[f32; 4]; 5],
    face_anchor_x: [f32; 5],
    face_anchor_y: [f32; 5],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Collar {
    Closed,
    Transparent,
    PaintedMatte,
}

// Indigo has an opaque checkerboard in the collar, unlike the teal sheet.
// Trace it in source-cell pixels so the overlay leaves the jacket outline intact.
const INDIGO_NECKLINES: [&[(f32, f32)]; 3] = [
    &[
        (267., 45.),
        (262., 59.),
        (262., 77.),
        (270., 106.),
        (280., 116.),
        (298., 124.),
        (312., 125.),
        (329., 118.),
        (340., 101.),
        (341., 83.),
        (334., 59.),
        (326., 47.),
    ],
    &[
        (229., 165.),
        (219., 187.),
        (217., 220.),
        (226., 241.),
        (242., 253.),
        (266., 254.),
        (283., 242.),
        (292., 226.),
        (296., 210.),
        (296., 174.),
        (291., 165.),
    ],
    &[
        (217., 49.),
        (208., 62.),
        (203., 103.),
        (208., 118.),
        (219., 130.),
        (234., 138.),
        (249., 139.),
        (267., 131.),
        (279., 119.),
        (284., 108.),
        (283., 63.),
        (276., 52.),
    ],
];

fn cover_indigo_matte(body: Rect, pose_index: usize) {
    let contour = INDIGO_NECKLINES[pose_index];
    let to_room = |(x, y)| body.point() + vec2(x / 512.0 * body.w, y / 1024.0 * body.h);
    let center = contour.iter().copied().map(to_room).sum::<Vec2>() / contour.len() as f32;
    let skin = Color::from_rgba(146, 68, 31, 255);
    for (&left, &right) in contour.iter().zip(contour.iter().cycle().skip(1)) {
        draw_triangle(center, to_room(left), to_room(right), skin);
    }
}

const RESIDENT_STYLES: [ResidentStyle; 4] = [
    ResidentStyle {
        name: "Rust jacket",
        body_id: "tenant_body_poses",
        face_id: "tenant_face_emotions",
        body_source_top: 0.12,
        body_source_height: 0.76,
        body_width_ratio: 0.72,
        head_height_ratio: 0.37,
        collar: Collar::Closed,
        body_anchor_x: [0.554, 0.520, 0.496],
        body_anchor_y: [0.074, 0.167, 0.095],
        soles_y: [0.936, 0.929, 0.940],
        seated_crop: 1.0,
        face_bounds: [
            [40., 296., 259., 361.],
            [27., 295., 262., 362.],
            [19., 295., 263., 362.],
            [8., 295., 264., 362.],
            [0., 296., 264., 361.],
        ],
        face_anchor_x: [0.576, 0.539, 0.516, 0.484, 0.452],
        face_anchor_y: [0.902, 0.902, 0.902, 0.902, 0.902],
    },
    ResidentStyle {
        name: "Teal shirt",
        body_id: "tenant_body_poses_alt",
        face_id: "tenant_face_emotions_alt",
        body_source_top: 0.0,
        body_source_height: 1.0,
        body_width_ratio: 0.54,
        head_height_ratio: 0.332,
        collar: Collar::Transparent,
        body_anchor_x: [0.588, 0.506, 0.480],
        body_anchor_y: [0.047, 0.165, 0.052],
        soles_y: [0.947, 0.958, 0.944],
        seated_crop: 0.89,
        face_bounds: [
            [28., 254., 298., 423.],
            [19., 255., 300., 421.],
            [4., 255., 299., 421.],
            [0., 255., 287., 421.],
            [0., 256., 277., 420.],
        ],
        face_anchor_x: [0.644, 0.617, 0.566, 0.514, 0.480],
        face_anchor_y: [0.956, 0.956, 0.956, 0.956, 0.956],
    },
    ResidentStyle {
        name: "Moss cardigan",
        body_id: "tenant_body_poses_senior",
        face_id: "tenant_face_emotions_senior",
        body_source_top: 0.10,
        body_source_height: 0.80,
        body_width_ratio: 0.70,
        head_height_ratio: 0.37,
        collar: Collar::Closed,
        body_anchor_x: [0.540, 0.500, 0.500],
        body_anchor_y: [0.076, 0.176, 0.109],
        soles_y: [0.926, 0.919, 0.928],
        seated_crop: 1.0,
        face_bounds: [
            [32., 283., 277., 397.],
            [25., 285., 276., 395.],
            [20., 285., 276., 395.],
            [14., 285., 277., 395.],
            [10., 285., 276., 395.],
        ],
        face_anchor_x: [0.574, 0.552, 0.537, 0.520, 0.505],
        face_anchor_y: [0.959, 0.959, 0.959, 0.959, 0.959],
    },
    ResidentStyle {
        name: "Indigo overshirt",
        body_id: "tenant_body_poses_indigo",
        face_id: "tenant_face_emotions_indigo",
        body_source_top: 0.0,
        body_source_height: 1.0,
        body_width_ratio: 0.52,
        head_height_ratio: 0.339,
        collar: Collar::PaintedMatte,
        body_anchor_x: [0.588, 0.505, 0.481],
        body_anchor_y: [0.049, 0.165, 0.053],
        soles_y: [0.952, 0.964, 0.949],
        seated_crop: 0.88,
        face_bounds: [
            [29., 282., 296., 378.],
            [19., 285., 293., 375.],
            [4., 287., 293., 373.],
            [4., 290., 287., 370.],
            [10., 297., 289., 364.],
        ],
        face_anchor_x: [0.586, 0.548, 0.502, 0.471, 0.491],
        face_anchor_y: [0.924, 0.924, 0.924, 0.926, 0.926],
    },
];

fn style_for(tenant: &Tenant) -> ResidentStyle {
    let variants = if matches!(tenant.archetype, TenantArchetype::Elderly) {
        return RESIDENT_STYLES[2];
    } else {
        [0, 1, 3]
    };
    RESIDENT_STYLES[variants[tenant.id as usize % variants.len()]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResidentPose {
    Standing,
    Sitting,
    Cooking,
}

impl ResidentPose {
    fn room_anchor_x(self) -> f32 {
        match self {
            Self::Standing => 0.55,
            Self::Sitting => 0.325,
            Self::Cooking => 0.69,
        }
    }

    fn column(self) -> f32 {
        match self {
            Self::Standing => 0.0,
            Self::Sitting => 1.0,
            Self::Cooking => 2.0,
        }
    }
}

fn room_pose(apartment: &Apartment, tenant_id: u32, elapsed: f64) -> ResidentPose {
    let phase = (elapsed * 0.23 + (f64::from(apartment.id) + f64::from(tenant_id)) * 0.37)
        .rem_euclid(3.0) as u32;
    if phase == 0 {
        return ResidentPose::Standing;
    }
    let can_cook = apartment.kitchen_level > 0
        || apartment.flags.contains("has_renovated_kitchen")
        || apartment.design == DesignType::Practical;
    let has_seat = matches!(
        apartment.design,
        DesignType::Cozy | DesignType::Luxury | DesignType::Opulent
    );
    if has_seat && (phase == 1 || !can_cook) {
        ResidentPose::Sitting
    } else if can_cook {
        ResidentPose::Cooking
    } else {
        ResidentPose::Standing
    }
}

fn emotion_column(happiness: i32) -> f32 {
    match happiness {
        85.. => 0.0,
        70..=84 => 1.0,
        40..=69 => 2.0,
        20..=39 => 3.0,
        _ => 4.0,
    }
}

fn anchor_index(pose: ResidentPose) -> usize {
    pose.column() as usize
}

fn resident_anchor(
    style: ResidentStyle,
    pose: ResidentPose,
    happiness: i32,
    body: Rect,
    head: Vec2,
) -> (f32, f32) {
    let (body_x, body_y, body_w, sprite_h) = (body.x, body.y, body.w, body.h);
    let (head_w, head_h) = (head.x, head.y);
    let pose_index = anchor_index(pose);
    let face_index = emotion_column(happiness) as usize;
    let neck_x = body_x + style.body_anchor_x[pose_index] * body_w;
    let neck_y = body_y + style.body_anchor_y[pose_index] * sprite_h;
    (
        neck_x - style.face_anchor_x[face_index] * head_w,
        neck_y - style.face_anchor_y[face_index] * head_h,
    )
}

fn face_bounds(style: ResidentStyle, faces: &Texture2D, happiness: i32) -> Rect {
    let column = emotion_column(happiness);
    let [x, y, w, h] = style.face_bounds[column as usize];
    let start = (faces.width() * column / FACE_COLUMNS).round();
    Rect::new(start + x, y, w, h)
}

fn draw_portrait_sprite(style: ResidentStyle, faces: &Texture2D, happiness: i32, rect: Rect) {
    let source = face_bounds(style, faces, happiness);
    let fit = (rect.w * 0.78 / source.w).min(rect.h * 0.82 / source.h);
    let size = source.size() * fit;
    let top_left = rect.center() - size * 0.5;
    draw_texture_ex(
        faces,
        top_left.x,
        top_left.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            source: Some(source),
            ..Default::default()
        },
    );
}

pub(super) fn draw_face_portrait(tenant: &Tenant, rect: Rect, assets: &AssetManager) -> bool {
    let style = style_for(tenant);
    let Some(faces) = assets.get_texture(style.face_id) else {
        return false;
    };
    let accent = archetype_color(&tenant.archetype);
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(accent.r * 0.28, accent.g * 0.25, accent.b * 0.22, 1.0),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        Color::new(accent.r, accent.g, accent.b, 0.70),
    );
    draw_portrait_sprite(style, faces, tenant.happiness, rect);
    true
}

pub(super) fn draw_resident(
    apartment: &Apartment,
    tenant: &Tenant,
    room: Rect,
    assets: &AssetManager,
) {
    let style = style_for(tenant);
    let elapsed = if macroquad_toolkit::settings::reduced_motion_enabled() {
        0.0
    } else {
        get_time()
    };
    let pose = room_pose(apartment, tenant.id, elapsed);
    draw_resident_layers(style, pose, tenant.happiness, room, assets);
}

fn draw_resident_layers(
    style: ResidentStyle,
    pose: ResidentPose,
    happiness: i32,
    room: Rect,
    assets: &AssetManager,
) {
    // Do not substitute one sheet of a pair: the anchors only fit their own art.
    let (Some(bodies), Some(faces)) = (
        assets.get_texture(style.body_id),
        assets.get_texture(style.face_id),
    ) else {
        return;
    };

    let body_column_w = bodies.width() / BODY_COLUMNS;
    let face_column_w = faces.width() / FACE_COLUMNS;
    let sprite_h = (room.h * 0.64).min(room.w * 0.90);
    let body_w = sprite_h * style.body_width_ratio;
    let position = pose.room_anchor_x();
    let pose_index = anchor_index(pose);
    let body_anchor = room.x + room.w * position;
    let footline = (room.y + room.h * 0.92).round();
    let body_x = body_anchor - style.body_anchor_x[pose_index] * body_w;
    let body_y = footline - sprite_h * style.soles_y[pose_index];
    draw_ellipse(
        body_anchor - body_w * 0.06,
        footline,
        body_w * 0.31,
        sprite_h * 0.040,
        0.0,
        Color::new(0.20, 0.12, 0.16, 0.26),
    );

    // The open shirts contain a transparent neckline below the collar rim.
    // Fill behind the torso, so the head can sit on the rim instead of
    // being sunk into the opening to cover it.
    if style.collar == Collar::Transparent {
        let skin = Color::from_rgba(166, 77, 35, 255);
        let y = body_y + sprite_h * (style.body_anchor_y[pose_index] - 0.005);
        let w = body_w * 0.205;
        let x = body_anchor - w * 0.5;
        draw_rectangle(x, y, w, sprite_h * 0.112, skin);
        draw_rectangle(
            x,
            y,
            w,
            sprite_h * 0.026,
            Color::new(0.23, 0.10, 0.05, 0.25),
        );
    }

    // Two seated cells contain a fragment of the adjacent pose near their right edge.
    let body_crop = if pose == ResidentPose::Sitting {
        style.seated_crop
    } else {
        1.0
    };
    draw_texture_ex(
        bodies,
        body_x,
        body_y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(body_w * body_crop, sprite_h)),
            source: Some(Rect::new(
                pose.column() * body_column_w,
                bodies.height() * style.body_source_top,
                body_column_w * body_crop,
                bodies.height() * style.body_source_height,
            )),
            ..Default::default()
        },
    );

    let body = Rect::new(body_x, body_y, body_w, sprite_h);
    if style.collar == Collar::PaintedMatte {
        cover_indigo_matte(body, pose_index);
    }

    let head_h = sprite_h * style.head_height_ratio;
    let head_w = head_h * 0.72;
    let (head_x, head_y) = resident_anchor(style, pose, happiness, body, vec2(head_w, head_h));
    // Preserve the head/neck transform while cropping away pixels from the next
    // expression in the atlas. Use measured bounds, not equal-width faces.
    let cell = Rect::new(
        emotion_column(happiness) * face_column_w,
        faces.height() * 0.24,
        face_column_w,
        faces.height() * 0.48,
    );
    let source = face_bounds(style, faces, happiness);
    let scale = vec2(head_w / cell.w, head_h / cell.h);
    let top_left = vec2(head_x, head_y) + (source.point() - cell.point()) * scale;
    draw_texture_ex(
        faces,
        top_left.x,
        top_left.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(source.size() * scale),
            source: Some(source),
            ..Default::default()
        },
    );
}

/// Visual fit test: all supported heads, attached by the gameplay renderer.
pub(crate) fn draw_resident_sprite_gallery(assets: &AssetManager) {
    use macroquad_toolkit::ui::draw_ui_text;

    const MOODS: [(&str, i32); 5] = [
        ("Joy", 95),
        ("Happy", 75),
        ("Neutral", 55),
        ("Low", 30),
        ("Upset", 5),
    ];
    const POSES: [(ResidentPose, &str); 3] = [
        (ResidentPose::Standing, "STANDING"),
        (ResidentPose::Sitting, "SITTING"),
        (ResidentPose::Cooking, "COOKING"),
    ];
    const BACKGROUND: Color = Color::from_rgba(24, 28, 31, 255);
    const WALL: Color = Color::from_rgba(202, 182, 155, 255);
    const FLOOR: Color = Color::from_rgba(141, 110, 91, 255);
    const MUTED: Color = Color::from_rgba(183, 190, 187, 255);

    clear_background(BACKGROUND);
    let scale = (screen_width() / 1920.0).min(screen_height() / 1080.0);
    let origin = (vec2(screen_width(), screen_height()) - vec2(1920.0, 1080.0) * scale) * 0.5;
    let point = |x, y| origin + vec2(x, y) * scale;
    let label = |text: &str, x, y, size, color| {
        let at = point(x, y);
        draw_ui_text(text, at.x, at.y, size * scale, color);
    };

    label("SECOND STORY / RESIDENT FIT TEST", 26.0, 45.0, 32.0, WHITE);
    label(
        "60 assembled sprites  /  4 characters × 3 poses × 5 expressions",
        28.0,
        76.0,
        20.0,
        MUTED,
    );
    label("STYLE", 28.0, 137.0, 17.0, MUTED);

    for (group, (_, name)) in POSES.iter().enumerate() {
        let left = 160.0 + group as f32 * 584.0;
        label(name, left + 9.0, 111.0, 21.0, WHITE);
        for (column, (mood, _)) in MOODS.iter().enumerate() {
            label(
                mood,
                left + column as f32 * 114.0 + 11.0,
                137.0,
                18.0,
                MUTED,
            );
        }
    }

    for (row, style) in RESIDENT_STYLES.iter().copied().enumerate() {
        let y = 150.0 + row as f32 * 229.0;
        label(style.name, 28.0, y + 89.0, 18.0, WHITE);
        for (group, (pose, _)) in POSES.iter().copied().enumerate() {
            for (column, (_, happiness)) in MOODS.iter().copied().enumerate() {
                let x = 160.0 + group as f32 * 584.0 + column as f32 * 114.0;
                let at = point(x, y);
                let tile = Rect::new(at.x, at.y, 110.0 * scale, 216.0 * scale);
                draw_rectangle(tile.x, tile.y, tile.w, tile.h, WALL);
                let wall_end = tile.y + tile.h * 0.70;
                draw_rectangle(tile.x, wall_end, tile.w, tile.bottom() - wall_end, FLOOR);

                // Give the unchanged renderer a wider virtual room, with the
                // pose anchor centered in its tile. Natural proportions are
                // easier to judge at a scale close to the full-size cutaway.
                let room_w = 175.0 * scale;
                let room = Rect::new(
                    tile.center().x - room_w * pose.room_anchor_x(),
                    tile.y,
                    room_w,
                    tile.h,
                );
                draw_resident_layers(style, pose, happiness, room, assets);
            }
        }
    }
}
