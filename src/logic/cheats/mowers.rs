use super::cooldown::{flag, objects};
use super::freeze::{is_live, number, pointer};
use super::zombies::{Order, zombie_function};
use crate::logic::error::Result;
use crate::logic::game::offsets as at;
use crate::logic::game::signatures as find;
use crate::logic::process::Process;

const ROWS: usize = 6;
const INIT: usize = 256;

fn board_of(process: &Process, slot: usize) -> Option<usize> {
    pointer(process, slot).filter(|_| is_live(process, slot) == Some(true))
}

fn mowers(process: &Process, board: usize) -> impl Iterator<Item = usize> + '_ {
    objects(process, board, at::BOARD_MOWERS)
        .filter(|&mower| !flag(process, mower + at::MOWER_DEAD))
}

fn row_of(process: &Process, mower: usize) -> Option<usize> {
    number(process, mower + at::MOWER_ROW).and_then(|row| usize::try_from(row).ok())
}

fn lawn(process: &Process, board: usize, row: usize) -> bool {
    pointer(process, board + at::BOARD_PLANT_ROW)
        .and_then(|kinds| number(process, kinds + at::ARRAY_FIRST + row * size_of::<i32>()))
        .is_some_and(|kind| kind != 0)
}

fn stub(init: u64, taken: &[usize]) -> Vec<u8> {
    let kind = |row: usize| (at::ARRAY_FIRST + row * 4) as u8;
    let saved = |row: usize| (0x20 + row * 4) as u8;
    let mut code = vec![0x53, 0x56, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B, 0xD9, 0x48, 0x8B, 0xB3];
    code.extend((at::BOARD_PLANT_ROW as u32).to_le_bytes());
    for &row in taken {
        code.extend([0x8B, 0x46, kind(row), 0x89, 0x44, 0x24, saved(row)]);
        code.extend([0xC7, 0x46, kind(row), 0, 0, 0, 0]);
    }
    code.extend([0x48, 0x8B, 0xCB, 0x48, 0xB8]);
    code.extend(init.to_le_bytes());
    code.extend([0xFF, 0xD0]);
    for &row in taken {
        code.extend([0x8B, 0x44, 0x24, saved(row), 0x89, 0x46, kind(row)]);
    }
    code.extend([0x48, 0x83, 0xC4, 0x38, 0x5E, 0x5B, 0xC3]);
    code
}

pub fn mower_filler(process: &Process) -> Result<usize> {
    let init = zombie_function(process, find::INIT_MOWERS)? as u64;
    let cave = process.allocate(INIT * 2)?;
    process.write(cave + INIT, &init.to_le_bytes())?;
    Ok(cave)
}

pub fn refill(process: &Process, slot: usize, fill: usize) -> Option<(Vec<usize>, Order)> {
    let board = board_of(process, slot)
        .filter(|&board| !flag(process, board + at::BOARD_MOWER_SKIP))?;
    let before: Vec<usize> = mowers(process, board).collect();
    let mut taken: Vec<usize> = before
        .iter()
        .filter_map(|&mower| row_of(process, mower))
        .filter(|&row| row < ROWS)
        .collect();
    taken.sort_unstable();
    taken.dedup();
    if !(0..ROWS).any(|row| lawn(process, board, row) && !taken.contains(&row)) {
        return None;
    }
    let init = process.read(fill + INIT).map(u64::from_le_bytes).ok()?;
    process.write(fill, &stub(init, &taken)).ok()?;
    Some((before, (fill, board, None)))
}

pub fn settle(process: &Process, slot: usize, before: &[usize], die: usize) -> Option<Vec<Order>> {
    let board = board_of(process, slot)?;
    let (old, new): (Vec<usize>, Vec<usize>) =
        mowers(process, board).partition(|mower| before.contains(mower));
    if new.is_empty() {
        return None;
    }
    let taken: Vec<Option<usize>> = old.into_iter().map(|mower| row_of(process, mower)).collect();
    for &mower in &new {
        let _ = process.write(mower + at::MOWER_ROLL_COUNTER, &0i32.to_le_bytes());
        let _ = process.write(mower + at::MOWER_STATE, &0i32.to_le_bytes());
    }
    let extra = new
        .into_iter()
        .filter(|&mower| taken.contains(&row_of(process, mower)))
        .map(|mower| (die, mower, Some(at::MOWER_DEAD)))
        .collect();
    Some(extra)
}