use super::canvas::{Area, Canvas, Font};
use super::controls::{Target, WIDTH};
use crate::logic::cheats::Lang;

pub const HEIGHT: i32 = 44;

const LANGUAGE: Area = Area::new(16, 10, 64, 24);

const BUTTONS: [(Target, Area, &str); 2] = [
    (Target::Minimize, Area::new(WIDTH - 92, 0, 46, HEIGHT), "\u{E921}"),
    (Target::Close, Area::new(WIDTH - 46, 0, 46, HEIGHT), "\u{E8BB}"),
];

pub fn hit(x: i32, y: i32) -> Option<Target> {
    if LANGUAGE.contains(x, y) {
        return Some(Target::Language);
    }
    BUTTONS
        .iter()
        .find(|(_, area, _)| area.contains(x, y))
        .map(|(target, ..)| *target)
}

pub fn draw(canvas: &Canvas, accent: u32, lang: Lang, hover: Option<Target>) {
    canvas.shade(LANGUAGE, if hover == Some(Target::Language) { 0xC0 } else { 0x80 });
    for (index, (value, label)) in [(Lang::Id, "ID"), (Lang::En, "EN")].into_iter().enumerate() {
        let half = Area::new(LANGUAGE.x + index as i32 * 32, LANGUAGE.y, 32, LANGUAGE.h);
        if value == lang {
            canvas.round(half, 6, accent);
        }
        canvas.text(half, label, Font::Small, 0xFFFFFF, true);
    }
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