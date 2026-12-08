//! Shared modular resident rendering for rooms, profiles, and applicant cards.

use super::common::archetype_color;
use crate::assets::AssetManager;
use crate::building::{Apartment, DesignType};
use crate::tenant::{Tenant, TenantArchetype};
use macroquad::prelude::*;

mod atlas;
use atlas::{ResidentStyle, RESIDENT_STYLES};

fn style_for(tenant: &Tenant) -> &'static ResidentStyle {
    if matches!(tenant.archetype, TenantArchetype::Elderly) {
        return &RESIDENT_STYLES[2];
    }
    let variants = [0, 1, 3];
    &RESIDENT_STYLES[variants[tenant.id as usize % variants.len()]]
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

fn expression_index(happiness: i32) -> usize {
    match happiness {
        85.. => 0,
        70..=84 => 1,
        40..=69 => 2,
        20..=39 => 3,
        _ => 4,
    }
}

fn draw_portrait_sprite(style: &ResidentStyle, faces: &Texture2D, happiness: i32, rect: Rect) {
    let source = style.expressions[expression_index(happiness)].source;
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
    style: &ResidentStyle,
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

    let body = style.poses[pose as usize];
    let face = style.expressions[expression_index(happiness)];
    let sprite_h = (room.h * 0.64).min(room.w * 0.90);
    let body_scale = sprite_h / style.body_units;
    let head_scale = body_scale * style.head_scale;
    let footline = (room.y + room.h * 0.92).round();
    let center_x = room.x + room.w * pose.room_anchor_x();
    // Each source rectangle ends two pixels below its lowest sole.
    let neck = vec2(
        center_x,
        footline - (body.source.bottom() - 2.0 - body.neck.y) * body_scale,
    );
    draw_ellipse(
        center_x - body.source.w * body_scale * 0.06,
        footline,
        body.source.w * body_scale * 0.38,
        sprite_h * 0.040,
        0.0,
        Color::new(0.20, 0.12, 0.16, 0.26),
    );
    // A few pixels of neck extend behind the shirt so filtering cannot
    // expose the wall at the join. The front lapels occlude the neck.
    let head = Rect {
        h: face.neck.y - face.source.y + 5.0,
        ..face.source
    };
    draw_layer(
        faces,
        head,
        neck - (face.neck - head.point()) * head_scale,
        head_scale,
    );
    draw_layer(
        bodies,
        body.source,
        neck - (body.neck - body.source.point()) * body_scale,
        body_scale,
    );
}

fn draw_layer(texture: &Texture2D, source: Rect, at: Vec2, scale: f32) {
    draw_texture_ex(
        texture,
        at.x,
        at.y,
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

    for (row, style) in RESIDENT_STYLES.iter().enumerate() {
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
