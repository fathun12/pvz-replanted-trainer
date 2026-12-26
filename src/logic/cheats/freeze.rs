use crate::logic::game::offsets as at;
use crate::logic::process::Process;

#[derive(Clone, Copy)]
pub enum Resource {
    Sun,
    Coin,
}

pub(super) fn number(process: &Process, address: usize) -> Option<i32> {
    process.read(address).ok().map(i32::from_le_bytes)
}

pub(super) fn pointer(process: &Process, address: usize) -> Option<usize> {
    process.follow(address, &[0]).ok()
}

pub(super) fn is_live(process: &Process, slot: usize) -> Option<bool> {
    let back = process.follow(slot, &[at::BOARD_APP, at::APP_BOARD]).ok()?;
    Some(pointer(process, slot)? == pointer(process, back)?)
}

fn profile(process: &Process, slot: usize) -> Option<usize> {
    let path = [at::BOARD_APP, at::APP_USER_SERVICE, at::SERVICE_PROFILES, 0];
    let container = process.follow(slot, &path).ok()?;
    let active = usize::try_from(number(process, container + at::PROFILES_ACTIVE)?).ok()?;
    let entry = at::ARRAY_FIRST + active * size_of::<usize>();
    process
        .follow(container + at::PROFILES_LIST, &[at::LIST_ITEMS, entry, 0])
        .ok()
}

fn level(process: &Process, slot: usize) -> Option<i32> {
    number(process, profile(process, slot)? + at::PROFILE_LEVEL)
}

fn address(process: &Process, slot: usize, resource: Resource) -> Option<usize> {
    if !is_live(process, slot)? {
        return None;
    }
    match resource {
        Resource::Sun => {
            let path = [at::BOARD_SUN, at::MULTI_VALUES, at::ARRAY_FIRST, at::SUN_AMOUNT];
            process.follow(slot, &path).ok()
        }
        Resource::Coin => (1..=50)
            .contains(&level(process, slot)?)
            .then_some(profile(process, slot)? + at::PROFILE_COINS),
    }
}

pub fn hold(process: &Process, slot: usize, resource: Resource) {
    let target: i32 = match resource {
        Resource::Sun => 9999,
        Resource::Coin => 999_999,
    };
    if let Some(address) = address(process, slot, resource) {
        let _ = process.write(address, &target.to_le_bytes());
    }
}

pub fn in_level(process: &Process, slot: usize) -> bool {
    is_live(process, slot) == Some(true)
}

pub fn is_running(process: &Process, slot: usize) -> bool {
    is_live(process, slot) == Some(true)
        && pointer(process, slot).is_some_and(|board| {
            process
                .read(board + at::BOARD_PAUSED)
                .is_ok_and(|[paused]| paused == 0)
        })
}

pub fn blow_fog(process: &Process, slot: usize) {
    if is_live(process, slot) != Some(true) {
        return;
    }
    if let Some(board) = pointer(process, slot) {
        let _ = process.write(board + at::BOARD_FOG_BLOWN, &3000i32.to_le_bytes());
    }
}

pub fn readout(process: &Process, slot: usize) -> String {
    let show = |value: Option<i32>| value.map_or("-".into(), |found| found.to_string());
    let current = |resource| number(process, address(process, slot, resource)?);
    format!(
        "Sun {}   Lv {}   Coin {}",
        show(current(Resource::Sun)),
        show(level(process, slot)),
        show(current(Resource::Coin)),
    )
}