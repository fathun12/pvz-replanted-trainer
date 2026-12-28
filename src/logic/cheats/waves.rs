use super::freeze::{in_level, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const HELD: i32 = 3000;
const CALLED: i32 = 6;

fn countdown(process: &Process, slot: usize) -> Option<usize> {
    if !in_level(process, slot) {
        return None;
    }
    let board = pointer(process, slot)?;
    let field = |offset: usize| number(process, board + offset);
    let waiting = field(at::BOARD_HUGE_COUNTDOWN)? == 0
        && field(at::BOARD_WAVE)? < field(at::BOARD_WAVES)?
        && field(at::BOARD_COUNTDOWN)? > CALLED;
    waiting.then_some(board + at::BOARD_COUNTDOWN)
}

fn set(process: &Process, slot: usize, value: i32) {
    if let Some(address) = countdown(process, slot) {
        let _ = process.write(address, &value.to_le_bytes());
    }
}

pub fn hold(process: &Process, slot: usize) {
    set(process, slot, HELD);
}

pub fn advance(process: &Process, slot: usize) {
    set(process, slot, CALLED);
}