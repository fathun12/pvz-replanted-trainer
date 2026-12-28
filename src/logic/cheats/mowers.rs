use super::cooldown::{flag, objects};
use super::freeze::{is_live, pointer};
use super::zombies::Order;
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

fn board_of(process: &Process, slot: usize) -> Option<usize> {
    pointer(process, slot).filter(|_| is_live(process, slot) == Some(true))
}

fn mowers(process: &Process, board: usize) -> impl Iterator<Item = usize> + '_ {
    objects(process, board, at::BOARD_MOWERS)
        .filter(|&mower| !flag(process, mower + at::MOWER_DEAD))
}

pub fn refill(process: &Process, slot: usize, die: usize, init: usize) -> Vec<Order> {
    let Some(board) = board_of(process, slot)
        .filter(|&board| !flag(process, board + at::BOARD_MOWER_SKIP))
    else {
        return Vec::new();
    };
    let old = mowers(process, board).map(|mower| (die, mower, Some(at::MOWER_DEAD)));
    std::iter::once((init, board, None)).chain(old).collect()
}

pub fn roll_in(process: &Process, slot: usize) {
    let Some(board) = board_of(process, slot) else {
        return;
    };
    for mower in mowers(process, board) {
        let _ = process.write(mower + at::MOWER_ROLL_COUNTER, &0i32.to_le_bytes());
        let _ = process.write(mower + at::MOWER_STATE, &0i32.to_le_bytes());
    }
}