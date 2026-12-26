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

pub(super) fn cell(x: i32, y: i32) -> Option<(i32, i32)> {
    let column = (x - LEFT).div_euclid(WIDTH);
    let row = (y - TOP).div_euclid(HEIGHT);
    ((0..COLUMNS).contains(&column) && (0..ROWS).contains(&row)).then_some((column, row))
}

fn position(process: &Process, plant: usize) -> Option<(i32, i32)> {
    number(process, plant + at::PLANT_COL).zip(number(process, plant + at::PLANT_ROW))
}

fn shift(process: &Process, address: usize, distance: i32) {
    if let Ok(bytes) = process.read(address) {
        let moved = f32::from_le_bytes(bytes) + distance as f32;
        let _ = process.write(address, &moved.to_le_bytes());
    }
}

fn place(process: &Process, plant: usize, (column, row): (i32, i32)) {
    let Some((old_column, old_row)) = position(process, plant) else {
        return;
    };
    let _ = process.write(plant + at::PLANT_COL, &column.to_le_bytes());
    let _ = process.write(plant + at::PLANT_ROW, &row.to_le_bytes());
    shift(process, plant + at::PLANT_X, (column - old_column) * WIDTH);
    shift(process, plant + at::PLANT_Y, (row - old_row) * HEIGHT);
}

pub fn held_label(process: &Process, plant: usize, lang: Lang) -> Option<String> {
    position(process, plant).map(|(column, row)| match lang {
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
    let Some(target) = cell(x, y) else {
        return held;
    };
    let plants: Vec<usize> = objects(process, board, at::BOARD_PLANTS)
        .filter(|&plant| !flag(process, plant + at::PLANT_DEAD))
        .collect();
    let occupant = plants
        .iter()
        .copied()
        .find(|&plant| position(process, plant) == Some(target));
    let Some(plant) = held.filter(|plant| plants.contains(plant)) else {
        return occupant;
    };
    match occupant {
        Some(other) if other == plant => None,
        Some(_) => Some(plant),
        None => {
            place(process, plant, target);
            None
        }
    }
}