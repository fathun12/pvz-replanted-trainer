use super::canvas::{Area, Canvas, Font, Picture};
use super::theme::Theme;
use super::titlebar;
use crate::logic::app::{App, WinState};
use crate::logic::cheats::{
    CATALOG, DAMAGES, Effect, FACTORS, FIRE_RATES, INSTANT, Lang, MODES, MULTIPLIERS, Mode,
    LOOT_RATES, RESOURCES, Resource, SEEDS, SHOTS, SUN_RATES, Text, ZOMBIES,
};

pub const WIDTH: i32 = 420;
pub const HEIGHT: i32 = TOP + ROWS * STEP + 52;

const BANNER: i32 = 132;
const TOP: i32 = BANNER + 46;
const ROWS: i32 = 10;
const STEP: i32 = 44;
const ITEM: i32 = 28;

const PAGES: [&[usize]; 5] = [
    &[0, 1, 2, 3, 5, 10, 11, 26, 36],
    &[8, 9, 13, 6, 7, 17, 20, 21, 37, 38],
    &[4, 15, 12, 14, 16, 18, 19, 30],
    &[22, 23, 29, 39],
    &[24, 25, 27, 28, 31, 32, 33, 34, 35],
];
const NAMES: [Text; 5] = [
    Text("Utama", "Main"),
    Text("Ekstra", "Extra"),
    Text("Zombie", "Zombies"),
    Text("Mini game", "Mini games"),
    Text("Zen", "Zen"),
];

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
    Multiplier,
    FireRate,
    Seed,
    Loot,
    Rain,
    Shot,
}

const PICKERS: [Menu; 11] = [
    Menu::Shot,
    Menu::Rain,
    Menu::Loot,
    Menu::Seed,
    Menu::FireRate,
    Menu::Multiplier,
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
    Tab(usize),
}

impl Menu {
    fn layout(self) -> (usize, i32, i32, i32) {
        match self {
            Self::Speed => (FACTORS.len(), 1, 60, 60),
            Self::Damage => (DAMAGES.len(), 1, 100, 100),
            Self::Amount(resource) => (resource.modes(), 1, 100, 100),
            Self::Multiplier => (MULTIPLIERS.len(), 1, 60, 60),
            Self::FireRate => (FIRE_RATES.len(), 1, 60, 60),
            Self::Seed => (SEEDS.len(), 3, 100, 100),
            Self::Loot => (LOOT_RATES.len(), 1, 60, 60),
            Self::Rain => (SUN_RATES.len(), 1, 60, 60),
            Self::Shot => (SHOTS.len(), 1, 100, 100),
            Self::Zombie => (ZOMBIES.len(), 3, 110, 100),
        }
    }

    fn label(self, index: usize, lang: Lang) -> String {
        match self {
            Self::Speed => format!("×{}", FACTORS[index]),
            Self::Damage if DAMAGES[index] == INSTANT => "Instant kill".into(),
            Self::Damage => format!("×{}", DAMAGES[index]),
            Self::Amount(_) => [
                Text("Tak terbatas", "Unlimited"),
                Text("Isi sendiri", "Custom"),
                Text("Pengali", "Multiplier"),
            ][index]
                .get(lang)
                .into(),
            Self::Multiplier => format!("×{}", MULTIPLIERS[index]),
            Self::FireRate => format!("×{}", FIRE_RATES[index]),
            Self::Seed => SEEDS[index].0.get(lang).into(),
            Self::Loot => format!("×{}", LOOT_RATES[index]),
            Self::Rain => format!("×{}", SUN_RATES[index]),
            Self::Shot => SHOTS[index].0.get(lang).into(),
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
            Self::Amount(resource) => MODES
                .iter()
                .position(|&mode| mode == app.amount(resource).mode)
                .unwrap_or_default(),
            Self::Multiplier => app.amount(Resource::Sun).times,
            Self::FireRate => app.fire(),
            Self::Seed => app.seed(),
            Self::Loot => app.loot(),
            Self::Rain => app.rain(),
            Self::Shot => app.shot(),
        }
    }

    fn index(self) -> usize {
        CATALOG
            .iter()
            .position(|feature| match (self, feature.effect) {
                (Self::Speed, Some(Effect::GameSpeed))
                | (Self::Zombie, Some(Effect::SpawnZombie))
                | (Self::Damage, Some(Effect::Damage))
                | (Self::FireRate, Some(Effect::FastFire))
                | (Self::Seed, Some(Effect::PickSeed))
                | (Self::Loot, Some(Effect::LootRate))
                | (Self::Rain, Some(Effect::SunRain))
                | (Self::Shot, Some(Effect::SwapShot))
                | (Self::Multiplier, Some(Effect::Freeze(Resource::Sun))) => true,
                (Self::Amount(wanted), Some(Effect::Freeze(found))) => wanted == found,
                _ => false,
            })
            .unwrap_or_default()
    }

    fn visible(self, modes: [Mode; 2], page: usize) -> bool {
        place(self.index()).0 == page
            && (self != Self::Multiplier || modes[Resource::Sun as usize] == Mode::Multiplier)
    }

    fn anchor(self) -> Area {
        if self == Self::Multiplier {
            let mode = Self::Amount(Resource::Sun).anchor();
            return Area::new(mode.x - 66, mode.y, 60, mode.h);
        }
        let width = self.layout().2;
        Area::new(WIDTH - 78 - width, row(self.index()).y + 8, width, 26)
    }

    fn area(self) -> Area {
        let (count, columns, _, item_width) = self.layout();
        let anchor = self.anchor();
        let width = columns * item_width + 8;
        let height = (count as i32 + columns - 1) / columns * ITEM + 8;
        let above = anchor.y - height - 4;
        let y = if above >= titlebar::HEIGHT {
            above
        } else {
            (anchor.y + anchor.h + 4).min(HEIGHT - height).max(titlebar::HEIGHT)
        };
        Area::new(anchor.x + anchor.w - width, y, width, height)
    }

    fn item(self, index: usize) -> Area {
        let (_, columns, _, item_width) = self.layout();
        let area = self.area();
        let (column, line) = (index as i32 % columns, index as i32 / columns);
        Area::new(area.x + 4 + column * item_width, area.y + 4 + line * ITEM, item_width, ITEM)
    }
}

fn place(index: usize) -> (usize, usize) {
    PAGES
        .iter()
        .enumerate()
        .find_map(|(page, list)| {
            list.iter().position(|&found| found == index).map(|line| (page, line))
        })
        .unwrap_or_default()
}

fn tab(index: usize) -> Area {
    let width = (WIDTH - 32) / NAMES.len() as i32;
    Area::new(16 + index as i32 * width, BANNER + 8, width, 30)
}

fn win_button() -> Area {
    Area::new(WIDTH - 150, 52, 122, 30)
}

fn input_box(resource: Resource) -> Area {
    let anchor = Menu::Amount(resource).anchor();
    Area::new(anchor.x - 106, anchor.y, 100, anchor.h)
}

fn row(index: usize) -> Area {
    Area::new(16, TOP + place(index).1 as i32 * STEP, WIDTH - 32, STEP - 2)
}

pub fn hit(
    x: i32,
    y: i32,
    menu: Option<Menu>,
    modes: [Mode; 2],
    page: usize,
) -> Option<Target> {
    menu.and_then(|open| {
        (0..open.layout().0)
            .find(|&index| open.item(index).contains(x, y))
            .map(Target::Choice)
    })
    .or_else(|| {
        PICKERS
            .into_iter()
            .find(|picker| picker.visible(modes, page) && picker.anchor().contains(x, y))
            .map(Target::Picker)
    })
    .or_else(|| win_button().contains(x, y).then_some(Target::Win))
    .or_else(|| (0..NAMES.len()).find(|&index| tab(index).contains(x, y)).map(Target::Tab))
    .or_else(|| {
        RESOURCES
            .into_iter()
            .find(|&resource| {
                page == 0
                    && modes[resource as usize] == Mode::Custom
                    && input_box(resource).contains(x, y)
            })
            .map(Target::Input)
    })
    .or_else(|| {
        PAGES[page]
            .iter()
            .copied()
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
    let header = Area::new(0, 0, WIDTH, BANNER);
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

    let bar = tab(0);
    let strip = Area::new(bar.x, bar.y, bar.w * NAMES.len() as i32, bar.h);
    canvas.round(strip, 8, theme.surface);
    for (index, name) in NAMES.into_iter().enumerate() {
        let selected = index == app.page();
        if selected {
            canvas.round(tab(index), 8, theme.accent);
        } else if hover == Some(Target::Tab(index)) {
            canvas.round(tab(index), 8, theme.hover);
        }
        let color = if selected { 0xFFFFFF } else { theme.muted };
        canvas.text(tab(index), name.get(lang), Font::Body, color, true);
    }

    for &index in PAGES[app.page()] {
        let feature = &CATALOG[index];
        let area = row(index);
        if hover == Some(Target::Row(index)) {
            canvas.round(area, 10, theme.hover);
        }
        canvas.text(Area::new(24, area.y, 72, area.h), feature.key, Font::Small, theme.muted, false);
        let name = feature.name.get(lang);
        if let Some(reason) = app.fault(index) {
            canvas.text(Area::new(100, area.y + 3, 160, 20), name, Font::Body, theme.muted, false);
            let note = Area::new(100, area.y + 23, 160, 16);
            canvas.text(note, reason, Font::Small, theme.accent, false);
            continue;
        }
        canvas.text(Area::new(100, area.y, 160, area.h), name, Font::Body, theme.text, false);

        if feature.effect.is_some_and(Effect::is_action) {
            let button = Area::new(WIDTH - 112, area.y + 8, 80, 26);
            canvas.round(button, 8, theme.accent);
            let label = Text("Jalankan", "Run").get(lang);
            canvas.text(button, label, Font::Small, 0xFFFFFF, true);
            continue;
        }
        let on = app.is_enabled(index);
        let track = Area::new(WIDTH - 68, area.y + 11, 36, 20);
        canvas.round(track, 10, if on { theme.accent } else { theme.track });
        let knob = track.x + if on { 19 } else { 3 };
        canvas.round(Area::new(knob, track.y + 3, 14, 14), 7, 0xFFFFFF);
    }

    for resource in RESOURCES {
        let amount = app.amount(resource);
        if app.page() != 0 || amount.mode != Mode::Custom {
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

    for picker in PICKERS.into_iter().filter(|picker| picker.visible(app.modes(), app.page())) {
        draw_picker(canvas, theme, app, hover, picker);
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

    if let Some(open) = menu {
        draw_menu(canvas, theme, app, hover, open);
    }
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