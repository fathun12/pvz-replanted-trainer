use super::cooldown::{flag, objects};
use super::freeze::{is_live, pointer};
use super::zombies::Order;
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

pub fn refill(process: &Process, slot: usize, die: usize, init: usize) -> Vec<Order> {
    let Some(board) = pointer(process, slot)
        .filter(|_| is_live(process, slot) == Some(true))
        .filter(|&board| !flag(process, board + at::BOARD_MOWER_SKIP))
    else {
        return Vec::new();
    };
    let old = objects(process, board, at::BOARD_MOWERS)
        .filter(|&mower| !flag(process, mower + at::MOWER_DEAD))
        .map(|mower| (die, mower, Some(at::MOWER_DEAD)));
    std::iter::once((init, board, None)).chain(old).collect()
}