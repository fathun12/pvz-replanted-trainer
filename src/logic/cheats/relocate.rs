use super::Hook;
use super::catalog::Lang;
use super::cooldown::{flag, objects};
use super::freeze::{is_running, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const LEFT: i32 = 40;
const TOP: i32 = 80;
const WIDTH: i32 = 80;
const HEIGHT: i32 = 100;
const COLUMNS: i32 = 9;
const ROWS: i32 = 5;

const LILYPAD: i32 = 16;
const PUMPKIN: i32 = 30;
const FLOWERPOT: i32 = 33;
const COB_CANNON: i32 = 47;
const ROW_ORDER: i32 = 10_000;
const ORDER_STEP: i32 = 5;
const TANGLE_KELP: i32 = 19;
const SEA_SHROOM: i32 = 24;
const CATTAIL: i32 = 43;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    Main,
    Shell,
    Base,
}

#[derive(Clone, Copy)]
struct Plant {
    address: usize,
    kind: i32,
    column: i32,
    row: i32,
}

impl Plant {
    fn read(process: &Process, address: usize) -> Option<Self> {
        let field = |offset| number(process, address + offset);
        Some(Self {
            address,
            kind: field(at::PLANT_TYPE)?,
            column: field(at::PLANT_COL)?,
            row: field(at::PLANT_ROW)?,
        })
    }

    const fn layer(self) -> Layer {
        match self.kind {
            LILYPAD | FLOWERPOT => Layer::Base,
            PUMPKIN => Layer::Shell,
            _ => Layer::Main,
        }
    }

    const fn width(self) -> i32 {
        if self.kind == COB_CANNON { 2 } else { 1 }
    }

    fn covers(self, (column, row): (i32, i32)) -> bool {
        self.row == row && (self.column..self.column + self.width()).contains(&column)
    }
}

#[derive(Clone, Copy)]
enum Lawn {
    Flat,
    Pool,
    Roof,
}

impl Lawn {
    fn read(process: &Process, board: usize) -> Self {
        match number(process, board + at::BOARD_BACKGROUND) {
            Some(2 | 3) => Self::Pool,
            Some(4 | 5) => Self::Roof,
            _ => Self::Flat,
        }
    }

    fn top(self, column: i32, row: i32) -> i32 {
        match self {
            Self::Flat => TOP + row * HEIGHT,
            Self::Pool => TOP + row * 85,
            Self::Roof => 70 + row * 85 + (5 - column).max(0) * 20,
        }
    }

    fn cell(self, x: i32, y: i32) -> Option<(i32, i32)> {
        let column = (x - LEFT).div_euclid(WIDTH);
        let rows = if matches!(self, Self::Pool) { 6 } else { ROWS };
        (0..rows)
            .find(|&row| (self.top(column, row)..self.top(column, row + 1)).contains(&y))
            .filter(|_| (0..COLUMNS).contains(&column))
            .map(|row| (column, row))
    }
}

pub(super) fn cell(process: &Process, slot: usize, x: i32, y: i32) -> Option<(i32, i32)> {
    Lawn::read(process, pointer(process, slot)?).cell(x, y)
}

fn shift(process: &Process, address: usize, distance: i32) {
    if let Ok(bytes) = process.read(address) {
        let moved = f32::from_le_bytes(bytes) + distance as f32;
        let _ = process.write(address, &moved.to_le_bytes());
    }
}

fn place(process: &Process, lawn: Lawn, plant: Plant, (column, row): (i32, i32), lift: i32) {
    let address = plant.address;
    let _ = process.write(address + at::PLANT_COL, &column.to_le_bytes());
    let _ = process.write(address + at::PLANT_ROW, &row.to_le_bytes());
    shift(process, address + at::PLANT_X, (column - plant.column) * WIDTH);
    let height = lawn.top(column, row) - lawn.top(plant.column, plant.row);
    shift(process, address + at::PLANT_Y, height);
    if let Some(order) = number(process, address + at::PLANT_ORDER) {
        let moved = order + (row - plant.row) * ROW_ORDER - (column - plant.column) * WIDTH;
        let sorted = moved - moved.rem_euclid(ORDER_STEP) + lift;
        let _ = process.write(address + at::PLANT_ORDER, &sorted.to_le_bytes());
    }
}

fn footing(
    plants: &[Plant],
    moving: &[Plant],
    lawn: Lawn,
    mover: Plant,
    cell: (i32, i32),
) -> bool {
    let aquatic = |kind| matches!(kind, LILYPAD | TANGLE_KELP | SEA_SHROOM | CATTAIL);
    let stands_on = |wanted: &[i32]| {
        plants.iter().any(|other| wanted.contains(&other.kind) && other.covers(cell))
    };
    match lawn {
        Lawn::Pool if (2..=3).contains(&cell.1) => {
            moving.iter().any(|own| aquatic(own.kind)) || stands_on(&[LILYPAD, CATTAIL])
        }
        Lawn::Roof => {
            !aquatic(mover.kind) && (mover.kind == FLOWERPOT || stands_on(&[FLOWERPOT]))
        }
        _ => !aquatic(mover.kind),
    }
}

fn fits(plants: &[Plant], moving: &[Plant], lawn: Lawn, (column, row): (i32, i32)) -> bool {
    moving.iter().all(|mover| {
        let end = column + mover.width();
        end <= COLUMNS
            && (column..end).all(|found| footing(plants, moving, lawn, *mover, (found, row)))
            && plants
                .iter()
                .filter(|other| moving.iter().all(|own| own.address != other.address))
                .filter(|other| (column..end).any(|found| other.covers((found, row))))
                .all(|other| match (mover.layer(), other.layer()) {
                    (Layer::Base, _) => false,
                    (_, Layer::Base) => true,
                    (own, found) => own != found && mover.width() == 1 && other.width() == 1,
                })
    })
}

pub fn held_label(process: &Process, plant: usize, lang: Lang) -> Option<String> {
    Plant::read(process, plant).map(|Plant { column, row, .. }| match lang {
        Lang::Id => format!("Diangkat: kolom {}, baris {}", column + 1, row + 1),
        Lang::En => format!("Held: column {}, row {}", column + 1, row + 1),
    })
}

pub fn relocate(
    process: &Process,
    slot: usize,
    mouse: &Hook,
    held: Option<usize>,
) -> Option<usize> {
    if !is_running(process, slot) {
        return held;
    }
    let (Some(board), Ok((x, y))) = (pointer(process, slot), mouse.point(process)) else {
        return held;
    };
    let lawn = Lawn::read(process, board);
    let Some(target) = lawn.cell(x, y) else {
        return held;
    };
    let plants: Vec<Plant> = objects(process, board, at::BOARD_PLANTS)
        .filter(|&address| !flag(process, address + at::PLANT_DEAD))
        .filter_map(|address| Plant::read(process, address))
        .collect();
    let Some(chosen) =
        held.and_then(|address| plants.iter().copied().find(|plant| plant.address == address))
    else {
        return plants
            .iter()
            .filter(|plant| plant.covers(target))
            .min_by_key(|plant| plant.layer())
            .map(|plant| plant.address);
    };
    if chosen.covers(target) {
        return None;
    }
    let shell = plants.iter().copied().find(|plant| {
        chosen.layer() == Layer::Main
            && plant.layer() == Layer::Shell
            && (plant.column, plant.row) == (chosen.column, chosen.row)
    });
    let covered = |layer| plants.iter().any(|plant| plant.layer() == layer && plant.covers(target));
    let moving: Vec<Plant> = match shell {
        Some(shell) if covered(Layer::Main) && !covered(Layer::Shell) => vec![shell],
        _ => std::iter::once(chosen).chain(shell).collect(),
    };
    if !fits(&plants, &moving, lawn, target) {
        return Some(chosen.address);
    }
    let lift = i32::from(chosen.layer() != Layer::Base && covered(Layer::Base));
    for plant in moving {
        place(process, lawn, plant, target, lift);
    }
    None
}