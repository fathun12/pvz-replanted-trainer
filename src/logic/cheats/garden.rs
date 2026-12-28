use super::cooldown::{flag, objects};
use super::freeze::{in_level, number, pointer};
use super::zombies::zombie_function;
use crate::logic::error::Result;
use crate::logic::game::offsets as at;
use crate::logic::game::signatures as find;
use crate::logic::process::Process;

const APP_ZEN_GARDEN: usize = 0x108;
const BOARD_PLANTS: usize = 0x78;
const PLANT_POTTED_INDEX: usize = 0x130;
const PLANT_DEAD: usize = 0x135;
const PLANT_COUNTER: usize = 0xA4;
const HARVEST_WAIT: i32 = 200;

fn call(address: usize) -> Vec<u8> {
    [&[0x48, 0xB8][..], &(address as u64).to_le_bytes()].concat()
}

fn stub(index: usize, need: usize, water: usize, feed: usize, fulfill: usize) -> Vec<u8> {
    [
        &[0x53, 0x56, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0xD9, 0x48, 0x8B, 0xF2][..],
        &[0x8B, 0x96, 0x30, 0x01, 0, 0, 0x45, 0x33, 0xC0],
        &call(index),
        &[0xFF, 0xD0, 0x48, 0x85, 0xC0, 0x74, 0x4E],
        &[0x48, 0x8B, 0xC8, 0x33, 0xD2],
        &call(need),
        &[0xFF, 0xD0, 0x8B, 0xC8],
        &call(water),
        &[0x83, 0xF9, 0x01, 0x74, 0x21],
        &call(feed),
        &[0x83, 0xF9, 0x02, 0x74, 0x12],
        &call(fulfill),
        &[0x83, 0xE9, 0x03, 0x83, 0xF9, 0x01, 0x77, 0x0B],
        &[0x48, 0x8B, 0xCB, 0x48, 0x8B, 0xD6, 0x45, 0x33, 0xC0, 0xFF, 0xD0],
        &[0x48, 0x83, 0xC4, 0x28, 0x5E, 0x5B, 0xC3],
    ]
    .concat()
}

pub fn tend_function(process: &Process) -> Result<usize> {
    let resolve = |signature: &str| zombie_function(process, signature);
    let code = stub(
        resolve(find::POTTED_BY_INDEX)?,
        resolve(find::PLANT_NEED)?,
        resolve(find::PLANT_WATERED)?,
        resolve(find::PLANT_FERTILIZED)?,
        resolve(find::PLANT_FULFILL)?,
    );
    let cave = process.allocate(code.len())?;
    process.write(cave, &code)?;
    Ok(cave)
}

fn potted(process: &Process, slot: usize) -> Vec<usize> {
    let Some(board) = pointer(process, slot).filter(|_| in_level(process, slot)) else {
        return Vec::new();
    };
    objects(process, board, BOARD_PLANTS)
        .into_iter()
        .filter(|&plant| {
            !flag(process, plant + PLANT_DEAD)
                && number(process, plant + PLANT_POTTED_INDEX)
                    .is_some_and(|index| (0..200).contains(&index))
        })
        .collect()
}

pub fn tend(process: &Process, slot: usize, function: usize) -> Vec<(usize, usize, usize)> {
    let Some(garden) = process
        .follow(slot, &[at::BOARD_APP, APP_ZEN_GARDEN])
        .ok()
        .and_then(|field| pointer(process, field))
    else {
        return Vec::new();
    };
    potted(process, slot).into_iter().map(|plant| (function, garden, plant)).collect()
}

pub fn harvest(process: &Process, slot: usize) {
    for plant in potted(process, slot) {
        let field = plant + PLANT_COUNTER;
        if number(process, field).is_some_and(|left| left > HARVEST_WAIT) {
            let _ = process.write(field, &HARVEST_WAIT.to_le_bytes());
        }
    }
}