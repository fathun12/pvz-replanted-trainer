use super::cooldown::{flag, objects};
use super::freeze::{in_level, number, pointer};
use super::zombies::Order;
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const OBSTACLES: [i32; 2] = [1, 2];
const ROWS: i32 = 6;

fn melt(process: &Process, board: usize) -> Option<()> {
    let timers = pointer(process, board + at::BOARD_ICE_TIMER)?;
    let length = number(process, timers + at::ARRAY_LENGTH)?.clamp(0, ROWS);
    for row in 0..length as usize {
        let address = timers + at::ARRAY_FIRST + row * size_of::<i32>();
        if number(process, address).is_some_and(|left| left > 1) {
            let _ = process.write(address, &1i32.to_le_bytes());
        }
    }
    Some(())
}

pub fn clear_lawn(process: &Process, slot: usize, function: usize) -> Vec<Order> {
    let Some(board) = pointer(process, slot).filter(|_| in_level(process, slot)) else {
        return Vec::new();
    };
    melt(process, board);
    objects(process, board, at::BOARD_GRID_ITEMS)
        .into_iter()
        .filter(|&item| {
            number(process, item + at::ITEM_TYPE).is_some_and(|kind| OBSTACLES.contains(&kind))
                && !flag(process, item + at::ITEM_DEAD)
        })
        .map(|item| (function, item, Some(at::ITEM_DEAD)))
        .collect()
}