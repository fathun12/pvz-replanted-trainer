use super::cooldown::{flag, objects};
use super::freeze::{is_live, number, pointer};
use crate::logic::error::{Error, Result};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;
use crate::logic::scan::{self, Pattern};

const HOLD: i32 = 100;
pub const BOSS: [i32; 1] = [25];
pub const UNCHARMABLE: [i32; 7] = [12, 13, 20, 22, 23, 25, 32];

fn living(process: &Process, slot: usize) -> impl Iterator<Item = usize> + '_ {
    pointer(process, slot)
        .filter(|_| is_live(process, slot) == Some(true))
        .into_iter()
        .flat_map(move |board| objects(process, board, at::BOARD_ZOMBIES))
        .filter(move |&zombie| {
            !flag(process, zombie + at::ZOMBIE_DEAD)
                && !flag(process, zombie + at::ZOMBIE_CHARMED)
        })
}

fn hold(process: &Process, slot: usize, field: usize) {
    for zombie in living(process, slot) {
        if number(process, zombie + field).is_some_and(|left| left < HOLD) {
            let _ = process.write(zombie + field, &HOLD.to_le_bytes());
        }
    }
}

pub fn stall(process: &Process, slot: usize) {
    hold(process, slot, at::ZOMBIE_BUTTERED);
}

pub fn slow(process: &Process, slot: usize) {
    const PULSE: i32 = 7;
    for zombie in living(process, slot) {
        let field = zombie + at::ZOMBIE_BUTTERED;
        if number(process, field).is_some_and(|left| left < PULSE) {
            let _ = process.write(field, &PULSE.to_le_bytes());
        }
    }
}

pub fn zombie_function(process: &Process, signature: &str) -> Result<usize> {
    let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
    Ok(process.module.base + scan::unique(&pattern, &process.image())?)
}

pub type Order = (usize, usize, Option<usize>);

pub fn gone(process: &Process, address: usize) -> bool {
    flag(process, address)
}

pub fn targets(process: &Process, slot: usize, function: usize, skipped: &[i32]) -> Vec<Order> {
    living(process, slot)
        .filter(|&zombie| {
            number(process, zombie + at::ZOMBIE_TYPE)
                .is_some_and(|kind| !skipped.contains(&kind))
        })
        .map(|zombie| (function, zombie, Some(at::ZOMBIE_DEAD)))
        .collect()
}