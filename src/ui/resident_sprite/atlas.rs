//! Resident atlas bounds and neck attachment points, in source-image pixels.

use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct SpriteFrame {
    pub source: Rect,
    pub neck: Vec2,
}

const fn frame([left, top, right, bottom]: [u16; 4], neck_x: f32, neck_y: f32) -> SpriteFrame {
    SpriteFrame {
        source: Rect::new(
            left as f32,
            top as f32,
            (right - left) as f32,
            (bottom - top) as f32,
        ),
        neck: Vec2::new(neck_x, neck_y),
    }
}

pub(super) struct ResidentStyle {
    pub name: &'static str,
    pub body_id: &'static str,
    pub face_id: &'static str,
    /// Body atlas pixels per room sprite height, shared by all three poses.
    pub body_units: f32,
    /// Body pixels per face pixel, preserving the proportions of both sheets.
    pub head_scale: f32,
    pub poses: [SpriteFrame; 3],
    pub expressions: [SpriteFrame; 5],
}

pub(super) const RESIDENT_STYLES: [ResidentStyle; 4] = [
    ResidentStyle {
        name: "Rust jacket",
        body_id: "tenant_body_poses",
        face_id: "tenant_face_emotions",
        body_units: 742.0,
        head_scale: 0.56,
        poses: [
            frame([127, 160, 467, 813], 300.0, 205.0),
            frame([578, 228, 982, 808], 826.0, 272.0),
            frame([1090, 177, 1483, 816], 1330.0, 219.0),
        ],
        expressions: [
            frame([38, 294, 301, 659], 173.0, 623.0),
            frame([347, 293, 613, 659], 483.0, 623.0),
            frame([661, 293, 928, 659], 797.0, 623.0),
            frame([973, 293, 1241, 659], 1108.5, 623.0),
            frame([1287, 294, 1555, 659], 1419.5, 623.0),
        ],
    },
    ResidentStyle {
        name: "Teal shirt",
        body_id: "tenant_body_poses_alt",
        face_id: "tenant_face_emotions_alt",
        body_units: 1024.0,
        head_scale: 0.62,
        poses: [
            frame([82, 17, 472, 972], 296.0, 60.0),
            frame([600, 133, 963, 983], 772.0, 177.0),
            frame([1004, 20, 1460, 969], 1270.0, 64.0),
        ],
        expressions: [
            frame([26, 252, 331, 679], 195.5, 644.0),
            frame([343, 253, 647, 678], 512.5, 644.0),
            frame([654, 253, 957, 678], 822.5, 644.0),
            frame([962, 253, 1267, 678], 1131.5, 644.0),
            frame([1274, 254, 1583, 678], 1445.5, 644.0),
        ],
    },
    ResidentStyle {
        name: "Moss cardigan",
        body_id: "tenant_body_poses_senior",
        face_id: "tenant_face_emotions_senior",
        body_units: 774.0,
        head_scale: 0.53,
        poses: [
            frame([130, 162, 452, 815], 293.0, 198.0),
            frame([557, 223, 955, 810], 808.5, 260.0),
            frame([1095, 177, 1475, 817], 1331.0, 221.0),
        ],
        expressions: [
            frame([30, 281, 311, 682], 170.5, 646.0),
            frame([347, 283, 627, 682], 486.0, 646.0),
            frame([666, 283, 946, 682], 805.0, 646.0),
            frame([983, 283, 1264, 682], 1124.5, 646.0),
            frame([1303, 283, 1583, 682], 1443.0, 646.0),
        ],
    },
    ResidentStyle {
        name: "Indigo overshirt",
        body_id: "tenant_body_poses_indigo",
        face_id: "tenant_face_emotions_indigo",
        body_units: 1024.0,
        head_scale: 0.64,
        poses: [
            frame([82, 18, 470, 977], 297.0, 62.0),
            frame([600, 135, 959, 989], 772.0, 179.0),
            frame([1001, 21, 1458, 974], 1269.0, 65.0),
        ],
        expressions: [
            frame([27, 280, 330, 662], 177.0, 626.0),
            frame([342, 283, 639, 662], 490.5, 626.0),
            frame([653, 285, 950, 662], 800.5, 626.0),
            frame([978, 288, 1269, 662], 1117.0, 626.0),
            frame([1310, 295, 1603, 663], 1447.5, 626.0),
        ],
    },
];
