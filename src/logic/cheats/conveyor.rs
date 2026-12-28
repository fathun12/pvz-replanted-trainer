use super::freeze::{in_level, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const NEXT: i32 = 1;
const SLIDE: i32 = 40;
const PACKETS: i32 = 16;

fn lower(process: &Process, address: usize, wanted: impl Fn(i32) -> i32) {
    if let Some(current) = number(process, address) {
        let value = wanted(current);
        if value < current {
            let _ = process.write(address, &value.to_le_bytes());
        }
    }
}

fn slide(process: &Process, board: usize) -> Option<()> {
    let bank = pointer(process, board + at::BOARD_SEED_BANK)?;
    let packets = pointer(process, bank + at::BANK_PACKETS)?;
    let length = number(process, packets + at::ARRAY_LENGTH)?.clamp(0, PACKETS);
    for index in 0..length as usize {
        let entry = packets + at::ARRAY_FIRST + index * size_of::<usize>();
        if let Some(packet) = pointer(process, entry) {
            lower(process, packet + at::PACKET_OFFSET, |left| (left - SLIDE).max(0));
        }
    }
    Some(())
}

pub fn hurry(process: &Process, slot: usize) {
    if !in_level(process, slot) {
        return;
    }
    let Some(board) = pointer(process, slot) else {
        return;
    };
    if let Some(challenge) = pointer(process, board + at::BOARD_CHALLENGE) {
        lower(process, challenge + at::CHALLENGE_BELT, |left| left.min(NEXT));
    }
    slide(process, board);
}