use super::freeze::{in_level, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

pub const SUN_RATES: [i32; 4] = [2, 3, 5, 10];
const BASE: i32 = 425;
const GROWTH: i32 = 10;
const CEILING: i32 = 950;
const JITTER: i32 = 137;

pub fn rain(process: &Process, slot: usize, rate: i32) {
    if !in_level(process, slot) {
        return;
    }
    let Some(board) = pointer(process, slot) else { return };
    let Some(fallen) = number(process, board + at::BOARD_SUNS_FALLEN) else { return };
    let interval = (BASE + fallen.clamp(0, CEILING) * GROWTH).min(CEILING);
    let limit = (interval + JITTER) / rate;
    let address = board + at::BOARD_SUN_COUNTDOWN;
    if number(process, address).is_some_and(|left| left > limit) {
        let _ = process.write(address, &limit.to_le_bytes());
    }
}