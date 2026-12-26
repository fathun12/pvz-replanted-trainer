mod catalog;
mod cave;
mod cooldown;
mod freeze;
mod patches;
mod relocate;
mod spawner;
mod speed;
mod win;
mod zombies;

use crate::logic::process::Process;
pub use catalog::{CATALOG, Effect, Lang, Text};
pub use cave::Hook;
pub use freeze::{Amount, RESOURCES, Resource, in_level, is_running, readout};
pub use freeze::{write_coins, write_sun};
pub use patches::{DAMAGES, INSTANT, PATCHES, Patch};
pub use relocate::{held_label, relocate};
pub use spawner::{ZOMBIES, add_zombie, spawner_address};
pub use speed::{FACTORS, NORMAL, setter};
pub use win::fade_out;

pub fn apply(process: &Process, slot: usize, effect: Effect) {
    match effect {
        Effect::NoCooldown => cooldown::clear(process, slot),
        Effect::Patch(_) | Effect::GameSpeed | Effect::DragPlant => {}
        Effect::SpawnZombie | Effect::Damage | Effect::Freeze(_) => {}
        Effect::FreezeZombies => zombies::stall(process, slot),
        Effect::NoFog => freeze::blow_fog(process, slot),
    }
}