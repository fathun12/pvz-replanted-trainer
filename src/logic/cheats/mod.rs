mod catalog;
mod cave;
mod collection;
mod conveyor;
mod cooldown;
mod freeze;
mod garden;
mod lawn;
mod mowers;
mod patches;
mod relocate;
mod score;
mod spawner;
mod stock;
mod speed;
mod sunfall;
mod vases;
mod waves;
mod win;
mod zombies;

use crate::logic::process::Process;
pub use catalog::{CATALOG, Effect, Lang, Text};
pub use cave::Hook;
pub use collection::unowned;
pub use mowers::{mower_filler, settle};
pub use garden::{tend, tend_function};
pub use freeze::{Amount, MODES, MULTIPLIERS, Mode, RESOURCES, Resource};
pub use freeze::{in_level, is_running, readout};
pub use freeze::{write_coins, write_sun};
pub use patches::{DAMAGES, FIRE_RATES, INSTANT, LOOT_RATES, PATCHES, Patch, SEEDS, SHOTS};
pub use relocate::{held_label, relocate};
pub use score::near_win;
pub use stock::{grow, grow_tree, open_modes, unlock};
pub use lawn::clear_lawn;
pub use spawner::{ZOMBIES, add_zombie, spawner_address};
pub use speed::{FACTORS, NORMAL, setter};
pub use waves::advance;
pub use win::fade_out;
pub use sunfall::{SUN_RATES, rain};
pub use mowers::refill;
pub use zombies::{BOSS, Order, UNCHARMABLE, gone, targets, zombie_function};

pub fn apply(process: &Process, slot: usize, effect: Effect) {
    match effect {
        Effect::NoCooldown => cooldown::clear(process, slot),
        Effect::Patch(_) | Effect::GameSpeed | Effect::DragPlant => {}
        Effect::SpawnZombie | Effect::Damage | Effect::Freeze(_) | Effect::FastFire | Effect::PickSeed | Effect::ImmuneZombies | Effect::LootRate | Effect::SunRain | Effect::SwapShot => {}
        Effect::FreezeZombies => zombies::stall(process, slot),
        Effect::SlowZombies => zombies::slow(process, slot),
        Effect::HoldWaves => waves::hold(process, slot),
        Effect::AutoBattle => waves::advance(process, slot),
        Effect::FastBelt => conveyor::hurry(process, slot),
        Effect::RevealVases => vases::reveal(process, slot),
        Effect::ZenStock => stock::refill(process, slot),
        Effect::FastCoins => garden::harvest(process, slot),
        Effect::KillZombies | Effect::Hypnotize | Effect::RefillMowers | Effect::NextWave | Effect::NearWin | Effect::GrowPlants | Effect::ClearLawn | Effect::GrowTree | Effect::UnlockShop | Effect::CareAll | Effect::UnlockModes => {}
    }
}