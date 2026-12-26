use super::canvas::{Area, Canvas, Font};
use super::controls::{Target, WIDTH};
use super::theme::Theme;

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

pub fn draw(canvas: &Canvas, theme: &Theme, hover: Option<Target>) {
    for (target, area, glyph) in BUTTONS {
        let mut color = theme.text;
        if hover == Some(target) {
            if target == Target::Close {
                canvas.fill(area, 0xC42B1C);
                color = 0xFFFFFF;
            } else {
                canvas.fill(area, theme.hover);
            }
        }
        canvas.text(area, glyph, Font::Icon, color, true);
    }
}