use super::freeze::{in_level, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const WINNING: i32 = 75;

pub fn near_win(process: &Process, slot: usize) {
    if !in_level(process, slot) {
        return;
    }
    let challenge = pointer(process, slot)
        .and_then(|board| pointer(process, board + at::BOARD_CHALLENGE));
    if let Some(address) = challenge.map(|found| found + at::CHALLENGE_SCORE)
        && number(process, address).is_some_and(|score| score < WINNING)
    {
        let _ = process.write(address, &WINNING.to_le_bytes());
    }
}