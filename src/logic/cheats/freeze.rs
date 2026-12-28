use super::Hook;
use crate::logic::game::offsets as at;
use crate::logic::process::Process;

#[derive(Clone, Copy, PartialEq)]
pub enum Resource {
    Sun,
    Coin,
}

pub const RESOURCES: [Resource; 2] = [Resource::Sun, Resource::Coin];

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Mode {
    #[default]
    Unlimited,
    Custom,
    Multiplier,
}

pub const MODES: [Mode; 3] = [Mode::Unlimited, Mode::Custom, Mode::Multiplier];
pub const MULTIPLIERS: [i32; 5] = [2, 3, 4, 5, 6];

impl Resource {
    pub const fn limit(self) -> i32 {
        match self {
            Self::Sun => 9990,
            Self::Coin => 999_999,
        }
    }

    pub const fn modes(self) -> usize {
        match self {
            Self::Sun => 3,
            Self::Coin => 2,
        }
    }

    pub const fn scale(self) -> i32 {
        match self {
            Self::Sun => 1,
            Self::Coin => 10,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Amount {
    pub mode: Mode,
    pub value: Option<i32>,
    pub pending: bool,
    pub times: usize,
}

impl Amount {
    pub fn target(self, resource: Resource) -> Option<i32> {
        match self.mode {
            Mode::Unlimited => Some(resource.limit()),
            Mode::Custom => self.value,
            Mode::Multiplier => None,
        }
    }

    pub fn multiplier(self) -> Option<i32> {
        (self.mode == Mode::Multiplier).then_some(MULTIPLIERS[self.times])
    }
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

pub(super) fn board_service(process: &Process, slot: usize) -> Option<usize> {
    if !is_live(process, slot)? {
        return None;
    }
    process.follow(slot, &[at::BOARD_APP, at::APP_USER_SERVICE, 0]).ok()
}

fn store_service(process: &Process, hook: &Hook) -> Option<usize> {
    process.follow(hook.slot(), &[at::STORE_SERVICE, 0]).ok()
}

pub(super) fn profile(process: &Process, service: usize) -> Option<usize> {
    let container = pointer(process, service + at::SERVICE_PROFILES)?;
    let active = usize::try_from(number(process, container + at::PROFILES_ACTIVE)?).ok()?;
    let entry = at::ARRAY_FIRST + active * size_of::<usize>();
    process
        .follow(container + at::PROFILES_LIST, &[at::LIST_ITEMS, entry, 0])
        .ok()
}

pub(super) fn level(process: &Process, service: usize) -> Option<i32> {
    number(process, profile(process, service)? + at::PROFILE_LEVEL)
}

fn coin_address(process: &Process, service: usize) -> Option<usize> {
    if !(1..=50).contains(&level(process, service)?) {
        return None;
    }
    Some(profile(process, service)? + at::PROFILE_COINS)
}

fn sun(process: &Process, slot: usize) -> Option<usize> {
    if !is_live(process, slot)? {
        return None;
    }
    let path = [at::BOARD_SUN, at::MULTI_VALUES, at::ARRAY_FIRST, at::SUN_AMOUNT];
    process.follow(slot, &path).ok()
}

pub fn write_sun(process: &Process, slot: usize, value: i32) -> bool {
    sun(process, slot)
        .is_some_and(|address| process.write(address, &value.to_le_bytes()).is_ok())
}

pub fn write_coins(process: &Process, slot: usize, shop: Option<&Hook>, value: i32) -> bool {
    match shop {
        Some(hook) => store_service(process, hook)
            .and_then(|service| coin_address(process, service))
            .and_then(|address| number(process, address))
            .is_some_and(|current| {
                current == value || hook.request_coins(process, value).is_ok()
            }),
        None => board_service(process, slot)
            .and_then(|service| coin_address(process, service))
            .is_some_and(|address| process.write(address, &value.to_le_bytes()).is_ok()),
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


pub fn readout(process: &Process, slot: usize, store: Option<&Hook>) -> String {
    let show = |value: Option<i32>| value.map_or("-".into(), |found| found.to_string());
    let held = sun(process, slot).and_then(|address| number(process, address));
    let service = board_service(process, slot)
        .or_else(|| store.and_then(|hook| store_service(process, hook)));
    let coin = service
        .and_then(|found| coin_address(process, found))
        .and_then(|address| number(process, address))
        .map(|found| found.saturating_mul(Resource::Coin.scale()));
    format!(
        "Sun {}   Lv {}   Coin {}",
        show(held),
        show(service.and_then(|found| level(process, found))),
        show(coin),
    )
}