use super::freeze::{is_live, number, pointer};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const WAITING: [(i32, i32); 6] = [(4, 0), (6, 13), (9, 23), (11, 9), (31, 27), (47, 35)];
const ITEM_SIZE: usize = 0x10;
const LIMIT: usize = 1024;

pub(super) fn objects(
    process: &Process,
    board: usize,
    field: usize,
) -> impl Iterator<Item = usize> + '_ {
    pointer(process, board + field)
        .and_then(|data| pointer(process, data + at::DATA_LIST))
        .into_iter()
        .flat_map(move |array| items(process, array, ITEM_SIZE))
}

fn items(process: &Process, array: usize, stride: usize) -> impl Iterator<Item = usize> + '_ {
    let length = number(process, array + at::ARRAY_LENGTH)
        .and_then(|found| usize::try_from(found).ok())
        .filter(|&found| found <= LIMIT)
        .unwrap_or_default();
    (0..length)
        .filter_map(move |index| pointer(process, array + at::ARRAY_FIRST + index * stride))
        .filter(|&item| item != 0)
}

pub(super) fn flag(process: &Process, address: usize) -> bool {
    process.read(address).is_ok_and(|[byte]| byte == 1)
}

fn ready_packets(process: &Process, board: usize) {
    let Some(array) = pointer(process, board + at::BOARD_SEED_BANK)
        .and_then(|bank| pointer(process, bank + at::BANK_PACKETS))
    else {
        return;
    };
    for packet in items(process, array, size_of::<usize>()) {
        if flag(process, packet + at::PACKET_REFRESHING) {
            let _ = process.write(packet + at::PACKET_COUNTER, &0i32.to_le_bytes());
            let _ = process.write(packet + at::PACKET_ACTIVE, &[1, 0]);
        }
    }
}

fn wake(process: &Process, plant: usize) {
    let pending = number(process, plant + at::PLANT_WAKE).is_some_and(|left| left != 1);
    if pending && flag(process, plant + at::PLANT_ASLEEP) {
        let _ = process.write(plant + at::PLANT_WAKE, &1i32.to_le_bytes());
    }
}

fn hurry(process: &Process, plant: usize) {
    let field = |offset| number(process, plant + offset);
    let waiting = field(at::PLANT_TYPE)
        .zip(field(at::PLANT_STATE))
        .is_some_and(|pair| WAITING.contains(&pair));
    let pending = field(at::PLANT_COUNTDOWN).is_some_and(|left| (2..=10_000).contains(&left));
    if waiting && pending {
        let _ = process.write(plant + at::PLANT_COUNTDOWN, &1i32.to_le_bytes());
    }
}

fn tend_plants(process: &Process, board: usize) {
    for plant in objects(process, board, at::BOARD_PLANTS) {
        if !flag(process, plant + at::PLANT_DEAD) {
            wake(process, plant);
            hurry(process, plant);
        }
    }
}

pub fn nudge(process: &Process, slot: usize) {
    if is_live(process, slot) != Some(true) {
        return;
    }
    let Some(board) = pointer(process, slot) else {
        return;
    };
    for plant in objects(process, board, at::BOARD_PLANTS) {
        let column = number(process, plant + 0x74);
        let x = process.read(plant + 0x20).map(f32::from_le_bytes);
        if !flag(process, plant + at::PLANT_DEAD)
            && let (Some(column), Ok(x)) = (column, x)
            && column < 8
        {
            let _ = process.write(plant + 0x74, &(column + 1).to_le_bytes());
            let _ = process.write(plant + 0x20, &(x + 80.0).to_le_bytes());
        }
    }
}

pub fn clear(process: &Process, slot: usize) {
    if is_live(process, slot) != Some(true) {
        return;
    }
    if let Some(board) = pointer(process, slot) {
        ready_packets(process, board);
        tend_plants(process, board);
    }
}