use super::freeze::{board_service, number, pointer, profile};
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const KINDS: i32 = 40;
const EXCLUDED: [i32; 2] = [33, 38];
const CAPACITY: i32 = 200;

pub fn all() -> Vec<i32> {
    (0..KINDS).filter(|kind| !EXCLUDED.contains(kind)).collect()
}

pub fn unowned(process: &Process, slot: usize) -> Option<Vec<i32>> {
    let user = profile(process, board_service(process, slot)?)?;
    let count = number(process, user + at::PROFILE_POTTED_COUNT)?.clamp(0, CAPACITY);
    let plants = pointer(process, user + at::PROFILE_POTTED)?;
    let owned: Vec<i32> = (0..count as usize)
        .filter_map(|index| {
            let plant = pointer(process, plants + at::ARRAY_FIRST + index * size_of::<usize>())?;
            number(process, plant + at::POTTED_SEED)
        })
        .collect();
    let mut missing = all();
    missing.retain(|kind| !owned.contains(kind));
    Some(if missing.is_empty() { all() } else { missing })
}