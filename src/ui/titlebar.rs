use super::canvas::{Area, Canvas, Font};
use super::controls::{Target, WIDTH};

pub const HEIGHT: i32 = 44;

const BUTTONS: [(Target, Area, &str); 2] = [
    (Target::Minimize, Area::new(WIDTH - 92, 0, 46, HEIGHT), "\u{E921}"),
    (Target::Close, Area::new(WIDTH - 46, 0, 46, HEIGHT), "\u{E8BB}"),
];

pub fn hit(x: i32, y: i32) -> Option<Target> {
    BUTTONS
        .iter()
        .find(|(_, area, _)| area.contains(x, y))
        .map(|(target, ..)| *target)
}

pub fn draw(canvas: &Canvas, hover: Option<Target>) {
    for (target, area, glyph) in BUTTONS {
        if hover == Some(target) {
            if target == Target::Close {
                canvas.fill(area, 0xC42B1C);
            } else {
                canvas.shade(area, 0x80);
            }
        }
        canvas.text(area, glyph, Font::Icon, 0xFFFFFF, true);
    }
}