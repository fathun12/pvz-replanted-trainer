use super::canvas::{Area, Canvas, Font, Picture};
use super::theme::Theme;
use crate::logic::app::{App, WinState};
use crate::logic::cheats::{
    CATALOG, DAMAGES, Effect, FACTORS, INSTANT, Lang, RESOURCES, Resource, Text, ZOMBIES,
};

pub const WIDTH: i32 = 420;
pub const HEIGHT: i32 = TOP + CATALOG.len() as i32 * STEP + 52;

const TOP: i32 = 132;
const STEP: i32 = 44;
const ITEM: i32 = 28;

thread_local! {
    static HEADER: Picture = Picture::load(include_bytes!("../../assets/header.jpg"));
    static FOOTER: Picture = Picture::load(include_bytes!("../../assets/footer.jpg"));
}

#[derive(Clone, Copy, PartialEq)]
pub enum Menu {
    Speed,
    Zombie,
    Damage,
    Amount(Resource),
}

const PICKERS: [Menu; 5] = [
    Menu::Speed,
    Menu::Zombie,
    Menu::Damage,
    Menu::Amount(Resource::Sun),
    Menu::Amount(Resource::Coin),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Minimize,
    Close,
    Row(usize),
    Picker(Menu),
    Choice(usize),
    Win,
    Language,
    Input(Resource),
}

impl Menu {
    fn layout(self) -> (usize, i32, i32, i32) {
        match self {
            Self::Speed => (FACTORS.len(), 1, 60, 60),
            Self::Damage => (DAMAGES.len(), 1, 100, 100),
            Self::Amount(_) => (2, 1, 100, 100),
            Self::Zombie => (ZOMBIES.len(), 2, 110, 100),
        }
    }

    fn label(self, index: usize, lang: Lang) -> String {
        match self {
            Self::Speed => format!("×{}", FACTORS[index]),
            Self::Damage if DAMAGES[index] == INSTANT => "Instant kill".into(),
            Self::Damage => format!("×{}", DAMAGES[index]),
            Self::Amount(_) => {
                [Text("Tak terbatas", "Unlimited"), Text("Isi sendiri", "Custom")][index]
                    .get(lang)
                    .into()
            }
            Self::Zombie => ZOMBIES[index].0.get(lang).into(),
        }
    }

    fn selected(self, app: &App) -> usize {
        match self {
            Self::Speed => FACTORS
                .iter()
                .position(|&factor| factor == app.factor())
                .unwrap_or_default(),
            Self::Zombie => app.zombie(),
            Self::Damage => app.damage(),
            Self::Amount(resource) => usize::from(app.amount(resource).custom),
        }
    }

    fn anchor(self) -> Area {
        let index = CATALOG
            .iter()
            .position(|feature| match (self, feature.effect) {
                (Self::Speed, Some(Effect::GameSpeed))
                | (Self::Zombie, Some(Effect::SpawnZombie))
                | (Self::Damage, Some(Effect::Damage)) => true,
                (Self::Amount(wanted), Some(Effect::Freeze(found))) => wanted == found,
                _ => false,
            })
            .unwrap_or_default();
        let width = self.layout().2;
        Area::new(WIDTH - 78 - width, row(index).y + 8, width, 26)
    }

    fn area(self) -> Area {
        let (count, columns, _, item_width) = self.layout();
        let anchor = self.anchor();
        let width = columns * item_width + 8;
        let height = (count as i32 + columns - 1) / columns * ITEM + 8;
        Area::new(anchor.x + anchor.w - width, anchor.y - height - 4, width, height)
    }

    fn item(self, index: usize) -> Area {
        let (_, columns, _, item_width) = self.layout();
        let area = self.area();
        let (column, line) = (index as i32 % columns, index as i32 / columns);
        Area::new(area.x + 4 + column * item_width, area.y + 4 + line * ITEM, item_width, ITEM)
    }
}

fn win_button() -> Area {
    Area::new(WIDTH - 150, 52, 122, 30)
}

fn input_box(resource: Resource) -> Area {
    let anchor = Menu::Amount(resource).anchor();
    Area::new(anchor.x - 106, anchor.y, 100, anchor.h)
}

fn row(index: usize) -> Area {
    Area::new(16, TOP + index as i32 * STEP, WIDTH - 32, STEP - 2)
}

pub fn hit(x: i32, y: i32, menu: Option<Menu>, custom: [bool; 2]) -> Option<Target> {
    menu.and_then(|open| {
        (0..open.layout().0)
            .find(|&index| open.item(index).contains(x, y))
            .map(Target::Choice)
    })
    .or_else(|| {
        PICKERS
            .into_iter()
            .find(|picker| picker.anchor().contains(x, y))
            .map(Target::Picker)
    })
    .or_else(|| win_button().contains(x, y).then_some(Target::Win))
    .or_else(|| {
        RESOURCES
            .into_iter()
            .find(|&resource| custom[resource as usize] && input_box(resource).contains(x, y))
            .map(Target::Input)
    })
    .or_else(|| {
        (0..CATALOG.len())
            .find(|&index| row(index).contains(x, y))
            .map(Target::Row)
    })
}

pub fn draw(
    canvas: &Canvas,
    theme: &Theme,
    app: &App,
    hover: Option<Target>,
    menu: Option<Menu>,
    input: Option<&(Resource, String)>,
) {
    let header = Area::new(0, 0, WIDTH, TOP);
    HEADER.with(|picture| canvas.image(header, picture));
    canvas.shade(header, 0x50);
    canvas.text(Area::new(29, 49, 240, 36), "PvZ Replanted", Font::Title, 0x000000, false);
    canvas.text(Area::new(28, 48, 240, 36), "PvZ Replanted", Font::Title, 0xFFFFFF, false);

    let lang = app.lang();
    let status = if app.is_connected() {
        Text("Terhubung", "Connected")
    } else {
        Text("Game belum terhubung", "Game not connected")
    }
    .get(lang);
    canvas.round(Area::new(28, 92, 160, 26), 8, theme.surface);
    canvas.text(Area::new(28, 92, 160, 26), status, Font::Small, theme.muted, true);

    if let Some(detail) = app.detail() {
        canvas.round(Area::new(196, 92, 208, 26), 8, theme.surface);
        canvas.text(Area::new(196, 92, 208, 26), detail, Font::Small, theme.muted, true);
    }

    for (index, feature) in CATALOG.iter().enumerate() {
        let area = row(index);
        if hover == Some(Target::Row(index)) {
            canvas.round(area, 10, theme.hover);
        }
        canvas.text(Area::new(28, area.y, 36, area.h), feature.key, Font::Small, theme.muted, false);
        let name = feature.name.get(lang);
        canvas.text(Area::new(68, area.y, 160, area.h), name, Font::Body, theme.text, false);

        let on = app.is_enabled(index);
        let track = Area::new(WIDTH - 68, area.y + 11, 36, 20);
        canvas.round(track, 10, if on { theme.accent } else { theme.track });
        let knob = track.x + if on { 19 } else { 3 };
        canvas.round(Area::new(knob, track.y + 3, 14, 14), 7, 0xFFFFFF);
    }

    for resource in RESOURCES {
        let amount = app.amount(resource);
        if !amount.custom {
            continue;
        }
        let area = input_box(resource);
        let typing = input.filter(|(found, _)| *found == resource);
        let border = Area::new(area.x - 1, area.y - 1, area.w + 2, area.h + 2);
        canvas.round(border, 9, if typing.is_some() { theme.accent } else { theme.track });
        canvas.round(area, 8, theme.surface);
        let (label, color) = match (typing, amount.value) {
            (Some((_, text)), _) => (format!("{text}|"), theme.text),
            (None, Some(value)) => {
                let color = if amount.pending { theme.accent } else { theme.text };
                ((value * resource.scale()).to_string(), color)
            }
            (None, None) => (Text("Angka", "Amount").get(lang).into(), theme.muted),
        };
        canvas.text(area, &label, Font::Small, color, true);
    }

    let state = app.win_state();
    let hovered = hover == Some(Target::Win) && state != WinState::Unavailable;
    let fill = match state {
        WinState::Waiting => theme.accent,
        _ if hovered => theme.hover,
        _ => theme.surface,
    };
    let win = Text("Menang instan", "Instant win");
    let (label, color) = match state {
        WinState::Unavailable => (win, theme.muted),
        WinState::Ready => (win, theme.text),
        WinState::Waiting => (Text("Menunggu game...", "Waiting for game..."), 0xFFFFFF),
    };
    canvas.round(win_button(), 8, fill);
    canvas.text(win_button(), label.get(lang), Font::Small, color, true);

    for picker in PICKERS {
        draw_picker(canvas, theme, app, hover, picker);
    }
    if let Some(open) = menu {
        draw_menu(canvas, theme, app, hover, open);
    }

    let footer = Area::new(0, HEIGHT - 52, WIDTH, 52);
    FOOTER.with(|picture| canvas.image(footer, picture));
    canvas.shade(footer, 0x80);
    canvas.text(
        Area::new(0, HEIGHT - 38, WIDTH, 24),
        Text(
            "Klik kanan geser tanaman, klik tengah spawn",
            "Right-drag to move plants, middle-click to spawn",
        )
        .get(lang),
        Font::Small,
        0xFFFFFF,
        true,
    );
}

fn draw_picker(canvas: &Canvas, theme: &Theme, app: &App, hover: Option<Target>, picker: Menu) {
    let anchor = picker.anchor();
    let fill = if hover == Some(Target::Picker(picker)) { theme.hover } else { theme.surface };
    canvas.round(anchor, 8, fill);
    let label = picker.label(picker.selected(app), app.lang());
    let text = Area::new(anchor.x, anchor.y, anchor.w - 20, anchor.h);
    canvas.text(text, &label, Font::Small, theme.text, true);
    let chevron = Area::new(anchor.x + anchor.w - 22, anchor.y, 16, anchor.h);
    canvas.text(chevron, "\u{E70E}", Font::Icon, theme.muted, true);
}

fn draw_menu(canvas: &Canvas, theme: &Theme, app: &App, hover: Option<Target>, open: Menu) {
    let area = open.area();
    let border = Area::new(area.x - 1, area.y - 1, area.w + 2, area.h + 2);
    canvas.round(border, 11, theme.track);
    canvas.round(area, 10, theme.surface);
    for index in 0..open.layout().0 {
        let entry = open.item(index);
        if hover == Some(Target::Choice(index)) {
            canvas.round(entry, 6, theme.hover);
        }
        let color = if index == open.selected(app) { theme.accent } else { theme.text };
        canvas.text(entry, &open.label(index, app.lang()), Font::Small, color, true);
    }
}