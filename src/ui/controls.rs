use super::canvas::{Area, Canvas, Font};
use super::theme::Theme;
use crate::logic::app::{App, WinState};
use crate::logic::cheats::{CATALOG, Effect, FACTORS};

pub const WIDTH: i32 = 420;
pub const HEIGHT: i32 = TOP + CATALOG.len() as i32 * STEP + 52;

const TOP: i32 = 132;
const STEP: i32 = 44;
const ITEM: i32 = 28;

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Minimize,
    Close,
    Row(usize),
    Speed,
    Choice(usize),
    Win,
}

fn win_button() -> Area {
    Area::new(WIDTH - 150, 52, 122, 30)
}

fn row(index: usize) -> Area {
    Area::new(16, TOP + index as i32 * STEP, WIDTH - 32, STEP - 2)
}

fn picker() -> Area {
    let index = CATALOG
        .iter()
        .position(|feature| matches!(feature.effect, Some(Effect::GameSpeed)))
        .unwrap_or_default();
    Area::new(WIDTH - 138, row(index).y + 8, 60, 26)
}

fn menu_area() -> Area {
    let anchor = picker();
    let height = FACTORS.len() as i32 * ITEM + 8;
    Area::new(anchor.x, anchor.y - height - 4, anchor.w, height)
}

fn item(index: usize) -> Area {
    let menu = menu_area();
    Area::new(menu.x + 4, menu.y + 4 + index as i32 * ITEM, menu.w - 8, ITEM)
}

pub fn hit(x: i32, y: i32, menu: bool) -> Option<Target> {
    let choice = || {
        (0..FACTORS.len())
            .find(|&index| item(index).contains(x, y))
            .map(Target::Choice)
    };
    menu.then(choice)
        .flatten()
        .or_else(|| picker().contains(x, y).then_some(Target::Speed))
        .or_else(|| win_button().contains(x, y).then_some(Target::Win))
        .or_else(|| {
            (0..CATALOG.len())
                .find(|&index| row(index).contains(x, y))
                .map(Target::Row)
        })
}

pub fn draw(canvas: &Canvas, theme: &Theme, app: &App, hover: Option<Target>, menu: bool) {
    canvas.text(Area::new(28, 48, 360, 36), "PvZ Replanted", Font::Title, theme.text, false);

    let status = if app.is_connected() { "Terhubung" } else { "Game belum terhubung" };
    canvas.round(Area::new(28, 92, 160, 26), 8, theme.surface);
    canvas.text(Area::new(28, 92, 160, 26), status, Font::Small, theme.muted, true);

    if let Some(detail) = app.detail() {
        canvas.text(Area::new(200, 92, 204, 26), detail, Font::Small, theme.muted, false);
    }

    for (index, feature) in CATALOG.iter().enumerate() {
        let area = row(index);
        if hover == Some(Target::Row(index)) {
            canvas.round(area, 10, theme.hover);
        }
        canvas.text(Area::new(28, area.y, 36, area.h), feature.key, Font::Small, theme.muted, false);
        canvas.text(Area::new(68, area.y, 200, area.h), feature.name, Font::Body, theme.text, false);

        let on = app.is_enabled(index);
        let track = Area::new(WIDTH - 68, area.y + 11, 36, 20);
        canvas.round(track, 10, if on { theme.accent } else { theme.track });
        let knob = track.x + if on { 19 } else { 3 };
        canvas.round(Area::new(knob, track.y + 3, 14, 14), 7, 0xFFFFFF);
    }

    let state = app.win_state();
    let hovered = hover == Some(Target::Win) && state != WinState::Unavailable;
    let fill = match state {
        WinState::Waiting => theme.accent,
        _ if hovered => theme.hover,
        _ => theme.surface,
    };
    let (label, color) = match state {
        WinState::Unavailable => ("Menang instan", theme.muted),
        WinState::Ready => ("Menang instan", theme.text),
        WinState::Waiting => ("Menunggu game...", 0xFFFFFF),
    };
    canvas.round(win_button(), 8, fill);
    canvas.text(win_button(), label, Font::Small, color, true);

    draw_picker(canvas, theme, app, hover, menu);

    canvas.text(
        Area::new(0, HEIGHT - 44, WIDTH, 24),
        "F1 sampai F11, geser tanaman pakai klik kanan",
        Font::Small,
        theme.muted,
        true,
    );
}

fn draw_picker(canvas: &Canvas, theme: &Theme, app: &App, hover: Option<Target>, menu: bool) {
    let anchor = picker();
    let fill = if hover == Some(Target::Speed) { theme.hover } else { theme.surface };
    canvas.round(anchor, 8, fill);
    let label = format!("×{}", app.factor());
    canvas.text(Area::new(anchor.x, anchor.y, 40, anchor.h), &label, Font::Small, theme.text, true);
    let chevron = Area::new(anchor.x + 38, anchor.y, 16, anchor.h);
    canvas.text(chevron, "\u{E70E}", Font::Icon, theme.muted, true);

    if !menu {
        return;
    }
    let area = menu_area();
    let border = Area::new(area.x - 1, area.y - 1, area.w + 2, area.h + 2);
    canvas.round(border, 11, theme.track);
    canvas.round(area, 10, theme.surface);
    for (index, factor) in FACTORS.iter().enumerate() {
        let entry = item(index);
        if hover == Some(Target::Choice(index)) {
            canvas.round(entry, 6, theme.hover);
        }
        let color = if *factor == app.factor() { theme.accent } else { theme.text };
        canvas.text(entry, &format!("×{factor}"), Font::Small, color, true);
    }
}