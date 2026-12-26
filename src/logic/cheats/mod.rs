mod catalog;
mod cave;
mod cooldown;
mod freeze;
mod mowers;
mod patches;
mod relocate;
mod spawner;
mod speed;
mod win;
mod zombies;

use crate::logic::process::Process;
pub use catalog::{CATALOG, Effect, Lang, Text};
pub use cave::Hook;
pub use freeze::{Amount, MODES, MULTIPLIERS, Mode, RESOURCES, Resource};
pub use freeze::{in_level, is_running, readout};
pub use freeze::{write_coins, write_sun};
pub use patches::{DAMAGES, FIRE_RATES, INSTANT, PATCHES, Patch};
pub use relocate::{held_label, relocate};
pub use spawner::{ZOMBIES, add_zombie, spawner_address};
pub use speed::{FACTORS, NORMAL, setter};
pub use win::fade_out;
pub use mowers::refill;
pub use zombies::{BOSS, Order, UNCHARMABLE, gone, targets, zombie_function};

pub fn apply(process: &Process, slot: usize, effect: Effect) {
    match effect {
        Effect::NoCooldown => cooldown::clear(process, slot),
        Effect::Patch(_) | Effect::GameSpeed | Effect::DragPlant => {}
        Effect::SpawnZombie | Effect::Damage | Effect::Freeze(_) | Effect::FastFire => {}
        Effect::FreezeZombies => zombies::stall(process, slot),
        Effect::SlowZombies => zombies::slow(process, slot),
        Effect::KillZombies | Effect::Hypnotize | Effect::RefillMowers => {}
    }
}