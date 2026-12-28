use super::freeze::{board_service, in_level, level, number, pointer, profile};
use super::zombies::Order;
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

const OWNED: i32 = 1000;
const ITEMS: [(usize, i32); 4] = [(14, 20), (15, 20), (26, 10), (28, 10)];

fn purchases(process: &Process, slot: usize) -> Option<usize> {
    let service = board_service(process, slot)?;
    if !(1..=50).contains(&level(process, service)?) {
        return None;
    }
    pointer(process, profile(process, service)? + at::PROFILE_PURCHASES)
}

pub fn grow(process: &Process, slot: usize) {
    const FULL: i32 = 3;
    let Some(owner) = board_service(process, slot).and_then(|service| profile(process, service))
    else {
        return;
    };
    let Some(plants) = pointer(process, owner + at::PROFILE_POTTED) else {
        return;
    };
    let held = |address| number(process, address).unwrap_or_default();
    let count = held(owner + at::PROFILE_POTTED_COUNT).min(held(plants + at::ARRAY_LENGTH));
    for index in 0..count.max(0) as usize {
        let entry = plants + at::ARRAY_FIRST + index * size_of::<usize>();
        if let Some(plant) = pointer(process, entry)
            && number(process, plant + at::POTTED_AGE).is_some_and(|age| age < FULL)
        {
            let _ = process.write(plant + at::POTTED_AGE, &FULL.to_le_bytes());
        }
    }
}

pub fn grow_tree(process: &Process, slot: usize, function: usize) -> Vec<Order> {
    const TIMES: usize = 10;
    pointer(process, slot)
        .filter(|_| in_level(process, slot))
        .and_then(|board| pointer(process, board + at::BOARD_CHALLENGE))
        .map(|challenge| vec![(function, challenge, None); TIMES])
        .unwrap_or_default()
}

pub fn unlock(process: &Process, slot: usize) {
    const ITEMS: [usize; 19] =
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 13, 16, 17, 18, 19, 22, 23, 25, 27, 29];
    const EXTRA_SLOTS: (usize, i32) = (21, 4);
    let Some(array) = purchases(process, slot) else {
        return;
    };
    let length = number(process, array + at::ARRAY_LENGTH).unwrap_or_default();
    for (index, wanted) in ITEMS.map(|item| (item, 1)).into_iter().chain([EXTRA_SLOTS]) {
        if index as i32 >= length {
            continue;
        }
        let address = array + at::ARRAY_FIRST + index * size_of::<i32>();
        if number(process, address).is_some_and(|held| (0..wanted).contains(&held)) {
            let _ = process.write(address, &wanted.to_le_bytes());
        }
    }
}

pub fn open_modes(process: &Process, slot: usize) {
    const LAST: usize = 70;
    const ENDLESS: [usize; 7] = [11, 12, 13, 14, 15, 60, 70];
    let Some(service) = board_service(process, slot) else {
        return;
    };
    if !level(process, service).is_some_and(|held| (1..=50).contains(&held)) {
        return;
    }
    let Some(owner) = profile(process, service) else {
        return;
    };
    let Some(records) = pointer(process, owner + at::PROFILE_RECORDS) else {
        return;
    };
    let length = number(process, records + at::ARRAY_LENGTH).unwrap_or_default().max(0) as usize;
    let raise = |address: usize, wanted: i32| {
        if number(process, address).is_some_and(|held| (0..wanted).contains(&held)) {
            let _ = process.write(address, &wanted.to_le_bytes());
        }
    };
    for mode in (1..=LAST.min(length)).filter(|mode| !ENDLESS.contains(mode)) {
        let wanted = match mode {
            1..=5 => 5,
            6..=10 => 10,
            _ => 1,
        };
        raise(records + at::ARRAY_FIRST + (mode - 1) * size_of::<i32>(), wanted);
    }
    raise(owner + at::PROFILE_ADVENTURE, 1);
}

pub fn refill(process: &Process, slot: usize) {
    let Some(array) = purchases(process, slot) else {
        return;
    };
    let length = number(process, array + at::ARRAY_LENGTH).unwrap_or_default();
    for (index, count) in ITEMS {
        if index as i32 >= length {
            continue;
        }
        let address = array + at::ARRAY_FIRST + index * size_of::<i32>();
        let full = OWNED + count;
        if number(process, address).is_some_and(|held| (OWNED..full).contains(&held)) {
            let _ = process.write(address, &full.to_le_bytes());
        }
    }
}