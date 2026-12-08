//! Shared miniature-set geometry for the tower's apartments and lobby.
use crate::building::{Apartment, DesignType, NoiseLevel};
use macroquad::prelude::*;

const INK: Color = Color::from_rgba(58, 44, 48, 255);
const WOOD: Color = Color::from_rgba(125, 84, 68, 255);
const TRIM: Color = Color::from_rgba(197, 144, 105, 255);

struct RoomSet(Rect);

impl RoomSet {
    fn point(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.0.x + self.0.w * x, self.0.y + self.0.h * y)
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let p = self.point(x, y);
        Rect::new(p.x, p.y, self.0.w * w, self.0.h * h)
    }

    fn fill(&self, x: f32, y: f32, w: f32, h: f32, tone: Color) {
        let r = self.rect(x, y, w, h);
        draw_rectangle(r.x, r.y, r.w, r.h, tone);
    }

    fn line(&self, from: (f32, f32), to: (f32, f32), width: f32, tone: Color) {
        let a = self.point(from.0, from.1);
        let b = self.point(to.0, to.1);
        draw_line(a.x, a.y, b.x, b.y, width, tone);
    }

    fn box_trim(&self, x: f32, y: f32, w: f32, h: f32, tone: Color) {
        self.fill(x, y, w, h, INK);
        self.fill(x + 0.006, y + 0.016, w - 0.012, h - 0.024, tone);
    }

    fn shell(&self, wall: Color, floor: Color) {
        self.fill(0.0, 0.0, 1.0, 0.69, wall);
        self.fill(0.0, 0.69, 1.0, 0.31, floor);
        self.fill(0.0, 0.0, 1.0, 0.073, Color::new(0.18, 0.10, 0.14, 0.23));
        self.fill(0.0, 0.173, 1.0, 0.017, Color::new(1.0, 0.89, 0.76, 0.13));
        self.fill(0.0, 0.65, 1.0, 0.039, WOOD);
        self.fill(0.0, 0.65, 1.0, 0.012, TRIM);
        let shade = Color::new(0.25, 0.14, 0.20, 0.20);
        for &x in &[0.09, 0.23, 0.38, 0.53, 0.69, 0.84, 0.96] {
            self.line((x, 0.69), (0.5 + (x - 0.5) * 1.16, 1.0), 1.0, shade);
        }
        self.line((0.0, 0.84), (1.0, 0.84), 1.0, shade);
        for (x, y, length) in [
            (0.06, 0.76, 0.08),
            (0.28, 0.89, 0.09),
            (0.46, 0.78, 0.13),
            (0.62, 0.93, 0.10),
            (0.77, 0.74, 0.12),
            (0.87, 0.88, 0.07),
        ] {
            self.line(
                (x, y),
                (x + length, y),
                1.0,
                Color::new(1.0, 0.80, 0.61, 0.11),
            );
        }
        self.fill(0.0, 0.978, 1.0, 0.022, INK);
        self.fill(0.0, 0.0, 0.035, 0.978, shade);
        self.fill(0.965, 0.0, 0.035, 0.978, shade);
    }

    fn window(&self, street: bool) {
        let sky = Color::from_rgba(125, 156, 165, 255);
        let pane = Color::from_rgba(180, 202, 191, 255);
        self.box_trim(0.38, 0.16, 0.24, 0.36, sky);
        self.fill(0.394, 0.183, 0.212, 0.13, pane);
        let horizon = if street {
            Color::from_rgba(119, 109, 130, 255)
        } else {
            Color::from_rgba(107, 140, 115, 255)
        };
        for (x, h) in [(0.397, 0.075), (0.449, 0.10), (0.501, 0.065), (0.553, 0.12)] {
            self.fill(x, 0.501 - h, 0.048, h, horizon);
        }
        self.line(
            (0.415, 0.320),
            (0.480, 0.229),
            1.0,
            Color::new(0.96, 0.99, 0.93, 0.42),
        );
        self.line(
            (0.523, 0.312),
            (0.588, 0.223),
            1.0,
            Color::new(0.96, 0.99, 0.93, 0.31),
        );
        self.fill(0.493, 0.17, 0.014, 0.34, WOOD);
        self.fill(0.386, 0.328, 0.228, 0.015, WOOD);
        self.fill(0.371, 0.51, 0.258, 0.026, TRIM);
    }

    fn couch(&self, upholstery: Color) {
        self.fill(0.14, 0.79, 0.35, 0.045, Color::new(0.24, 0.13, 0.16, 0.34));
        self.box_trim(0.149, 0.48, 0.308, 0.30, upholstery);
        self.box_trim(0.126, 0.63, 0.362, 0.15, upholstery);
        self.fill(0.159, 0.652, 0.29, 0.022, Color::new(1.0, 0.84, 0.66, 0.25));
        self.fill(0.158, 0.776, 0.027, 0.048, INK);
        self.fill(0.426, 0.776, 0.027, 0.048, INK);
        self.box_trim(
            0.182,
            0.52,
            0.076,
            0.115,
            Color::from_rgba(222, 174, 103, 255),
        );
    }

    fn sideboard(&self, tone: Color) {
        self.box_trim(0.72, 0.56, 0.205, 0.26, tone);
        self.fill(0.701, 0.546, 0.237, 0.038, TRIM);
        self.fill(0.818, 0.602, 0.010, 0.18, INK);
        for x in [0.793, 0.847] {
            self.fill(x, 0.642, 0.013, 0.023, TRIM);
        }
    }

    fn reading_lamp(&self) {
        self.fill(0.663, 0.37, 0.012, 0.40, INK);
        self.fill(0.639, 0.764, 0.062, 0.018, INK);
        let a = self.point(0.634, 0.42);
        let b = self.point(0.702, 0.42);
        let c = self.point(0.667, 0.294);
        draw_triangle(a, b, c, Color::from_rgba(238, 186, 113, 255));
        self.fill(0.629, 0.414, 0.078, 0.018, WOOD);
    }
}

pub(super) fn draw_room(apartment: &Apartment, room: Rect) {
    let set = RoomSet(room);
    let wall = match apartment.design {
        DesignType::Bare => Color::from_rgba(178, 157, 137, 255),
        DesignType::Practical => Color::from_rgba(204, 189, 161, 255),
        DesignType::Cozy => Color::from_rgba(213, 164, 141, 255),
        DesignType::Luxury => Color::from_rgba(178, 179, 157, 255),
        DesignType::Opulent => Color::from_rgba(180, 160, 187, 255),
    };
    let floor = if apartment.condition >= 75 {
        Color::from_rgba(158, 109, 83, 255)
    } else {
        Color::from_rgba(132, 103, 88, 255)
    };
    set.shell(wall, floor);
    set.window(matches!(apartment.effective_noise(), NoiseLevel::High));
}

pub(super) fn draw_furniture(apartment: &Apartment, room: Rect) {
    let set = RoomSet(room);
    match apartment.design {
        DesignType::Bare => {}
        DesignType::Practical => {
            if !super::room_story::has_kitchen_upgrade(apartment) {
                draw_kitchen(room, 0);
            }
            set.box_trim(0.12, 0.56, 0.25, 0.26, WOOD);
            set.fill(
                0.135,
                0.58,
                0.22,
                0.12,
                Color::from_rgba(222, 205, 165, 255),
            );
            set.fill(
                0.206,
                0.62,
                0.149,
                0.14,
                Color::from_rgba(142, 160, 156, 255),
            );
        }
        DesignType::Cozy | DesignType::Luxury | DesignType::Opulent => {
            let upholstery = match apartment.design {
                DesignType::Cozy => Color::from_rgba(158, 85, 78, 255),
                DesignType::Luxury => Color::from_rgba(75, 116, 104, 255),
                _ => Color::from_rgba(114, 86, 119, 255),
            };
            set.fill(
                0.202,
                0.807,
                0.61,
                0.131,
                Color::new(0.20, 0.13, 0.17, 0.32),
            );
            set.fill(0.224, 0.816, 0.567, 0.107, upholstery);
            set.fill(0.25, 0.84, 0.512, 0.012, TRIM);
            set.fill(0.25, 0.895, 0.512, 0.012, TRIM);
            set.couch(upholstery);
            set.reading_lamp();
            if !super::room_story::has_kitchen_upgrade(apartment) {
                set.sideboard(WOOD);
            }
        }
    }
}

/// An upgrade replaces the existing counter at its wall anchor.
pub(super) fn draw_kitchen(room: Rect, level: i32) {
    let set = RoomSet(room);
    let cabinets = match level {
        0 => Color::from_rgba(125, 139, 132, 255),
        1 => Color::from_rgba(157, 103, 77, 255),
        _ => Color::from_rgba(80, 133, 126, 255),
    };
    if level > 0 {
        set.fill(
            0.723,
            0.441,
            0.199,
            0.108,
            Color::from_rgba(189, 180, 151, 255),
        );
        for x in [0.747, 0.777, 0.807, 0.837, 0.867, 0.897] {
            set.line(
                (x, 0.446),
                (x, 0.546),
                1.0,
                Color::new(0.29, 0.24, 0.20, 0.33),
            );
        }
        set.line(
            (0.725, 0.493),
            (0.921, 0.493),
            1.0,
            Color::new(0.29, 0.24, 0.20, 0.33),
        );
    }
    set.sideboard(cabinets);
    set.fill(0.752, 0.534, 0.054, 0.015, INK);
    set.fill(0.771, 0.502, 0.008, 0.033, INK);
    set.fill(0.771, 0.502, 0.021, 0.012, INK);
    set.fill(0.852, 0.531, 0.054, 0.016, INK);
    set.fill(0.854, 0.529, 0.018, 0.010, TRIM);
    set.fill(0.88, 0.529, 0.018, 0.010, TRIM);
}

/// The flat wall shares the units' floor perspective and recessed trim.
pub(super) fn draw_lobby(room: Rect) {
    let set = RoomSet(room);
    set.shell(
        Color::from_rgba(155, 129, 111, 255),
        Color::from_rgba(116, 85, 76, 255),
    );
    for x in [0.10, 0.31, 0.56, 0.78] {
        set.box_trim(x, 0.22, 0.105, 0.58, WOOD);
        set.fill(
            x + 0.014,
            0.275,
            0.073,
            0.14,
            Color::from_rgba(91, 110, 111, 255),
        );
        set.fill(x + 0.074, 0.536, 0.014, 0.039, TRIM);
        set.fill(x - 0.004, 0.8, 0.113, 0.018, INK);
    }
    set.box_trim(
        0.445,
        0.335,
        0.089,
        0.25,
        Color::from_rgba(213, 176, 130, 255),
    );
    for y in [0.40, 0.458, 0.514] {
        set.fill(0.46, y, 0.056, 0.013, WOOD);
    }
}
