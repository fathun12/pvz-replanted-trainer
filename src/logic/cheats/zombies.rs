use super::cooldown::{flag, objects};
use super::freeze::{is_live, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const HOLD: i32 = 100;

pub fn stall(process: &Process, slot: usize) {
    if is_live(process, slot) != Some(true) {
        return;
    }
    let Some(board) = pointer(process, slot) else {
        return;
    };
    for zombie in objects(process, board, at::BOARD_ZOMBIES) {
        let skipped = flag(process, zombie + at::ZOMBIE_DEAD)
            || flag(process, zombie + at::ZOMBIE_CHARMED);
        let low = number(process, zombie + at::ZOMBIE_BUTTERED).is_some_and(|left| left < HOLD);
        if !skipped && low {
            let _ = process.write(zombie + at::ZOMBIE_BUTTERED, &HOLD.to_le_bytes());
        }
    }
}