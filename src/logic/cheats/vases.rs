use super::cooldown::{flag, objects};
use super::freeze::{in_level, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const SCARY_POT: i32 = 7;
const CLEAR: i32 = 50;

pub fn reveal(process: &Process, slot: usize) {
    if !in_level(process, slot) {
        return;
    }
    let Some(board) = pointer(process, slot) else {
        return;
    };
    for item in objects(process, board, at::BOARD_GRID_ITEMS) {
        if number(process, item + at::ITEM_TYPE) == Some(SCARY_POT)
            && !flag(process, item + at::ITEM_DEAD)
        {
            let _ = process.write(item + at::ITEM_TRANSPARENT, &CLEAR.to_le_bytes());
        }
    }
}