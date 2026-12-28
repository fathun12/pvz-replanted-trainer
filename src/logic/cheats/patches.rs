use super::{Hook, Text, collection};
use crate::logic::error::Result;
use crate::logic::game::signatures as find;
use crate::logic::process::Process;

const RETURN_ZERO: [u8; 3] = [0x31, 0xC0, 0xC3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Patch {
    Damage,
    BowlingKill,
    Invincible,
    AutoCollect,
    FreePlant,
    PlantAnywhere,
    NoFog,
    SunMultiplier,
    RapidFire,
    ConveyorPick,
    StinkyAwake,
    LootRate,
    NewPlants,
    ImmortalMower,
    SwapShot,
}

pub const SHOTS: [(Text, i32); 11] = [
    (Text("Kacang polong", "Pea"), 0),
    (Text("Polong es", "Snow pea"), 1),
    (Text("Polong api", "Fireball"), 6),
    (Text("Kubis", "Cabbage"), 2),
    (Text("Jagung", "Kernel"), 10),
    (Text("Mentega", "Butter"), 12),
    (Text("Melon", "Melon"), 3),
    (Text("Melon es", "Winter melon"), 5),
    (Text("Spora", "Puff"), 4),
    (Text("Bintang", "Star"), 7),
    (Text("Duri", "Spike"), 8),
];

pub const SEEDS: [(Text, i32); 15] = [
    (Text("Kacang", "Wall-nut"), 3),
    (Text("Kacang peledak", "Explode-o-nut"), 49),
    (Text("Kacang raksasa", "Giant nut"), 50),
    (Text("Cherry Bomb", "Cherry Bomb"), 2),
    (Text("Jalapeno", "Jalapeno"), 20),
    (Text("Squash", "Squash"), 17),
    (Text("Potato Mine", "Potato Mine"), 4),
    (Text("Doom-shroom", "Doom-shroom"), 15),
    (Text("Snow Pea", "Snow Pea"), 5),
    (Text("Repeater", "Repeater"), 7),
    (Text("Threepeater", "Threepeater"), 18),
    (Text("Melon-pult", "Melon-pult"), 39),
    (Text("Winter Melon", "Winter Melon"), 44),
    (Text("Lily Pad", "Lily Pad"), 16),
    (Text("Pot", "Flower Pot"), 33),
];

pub const FIRE_RATES: [i32; 5] = [3, 5, 7, 9, 15];
pub const LOOT_RATES: [i32; 3] = [5, 10, 50];

pub const INSTANT: f32 = 1_000_000.0;
pub const DAMAGES: [f32; 6] = [INSTANT, 1.5, 2.0, 3.0, 4.0, 5.0];

pub const PATCHES: [Patch; 15] = [
    Patch::SwapShot,
    Patch::ImmortalMower,
    Patch::NewPlants,
    Patch::LootRate,
    Patch::StinkyAwake,
    Patch::ConveyorPick,
    Patch::RapidFire,
    Patch::SunMultiplier,
    Patch::Damage,
    Patch::BowlingKill,
    Patch::Invincible,
    Patch::AutoCollect,
    Patch::FreePlant,
    Patch::PlantAnywhere,
    Patch::NoFog,
];

impl Patch {
    pub fn install(self, process: &Process) -> Result<Vec<Hook>> {
        match self {
            Self::Damage => {
                Hook::scale_damage(process, find::ZOMBIE_TAKE_DAMAGE, INSTANT)
                    .map(|hook| vec![hook])
            }
            Self::BowlingKill => Hook::redirect_calls(
                process,
                find::BOWLING_HIT,
                &find::BOWLING_CALLS,
                find::BOWLING_KILL,
            ),
            Self::Invincible => {
                let mut hooks = [
                    (find::EAT_PLANT, 0, &[0x90; 7][..]),
                    (find::EAT_NUT, 6, &[0x90; 7][..]),
                    (find::PLANT_SQUISH, 0, &[0xC3][..]),
                    (find::LOB_HIT, 20, &[0x90; 6][..]),
                    (find::SHOT_HIT, 20, &[0x90; 6][..]),
                ]
                .into_iter()
                .map(|(signature, at, patch)| Hook::overwrite(process, signature, at, patch))
                .collect::<Result<Vec<_>>>()?;
                hooks.push(Hook::crush_vehicle(
                    process,
                    find::VEHICLE_SQUISH,
                    27,
                    find::BOWLING_HIT,
                    find::BOWLING_KILL,
                )?);
                Ok(hooks)
            }
            Self::SwapShot => {
                Hook::swap_shot(process, find::SHOT_INIT).map(|hook| vec![hook])
            }
            Self::ConveyorPick => {
                Hook::pick_seed(process, find::ADD_SEED).map(|hook| vec![hook])
            }
            Self::ImmortalMower => {
                Hook::keep_mower(process, find::MOWER_EXIT, find::MOWER_SETUP)
                    .map(|hook| vec![hook])
            }
            Self::NewPlants => {
                Hook::pick_plant(process, find::PICK_PLANT, &collection::all())
                    .map(|hook| vec![hook])
            }
            Self::LootRate => {
                Hook::multiply_loot(process, find::LOOT_ROLL).map(|hook| vec![hook])
            }
            Self::SunMultiplier => {
                Hook::multiply_sun(process, find::ADD_SUN).map(|hook| vec![hook])
            }
            Self::RapidFire => {
                Hook::rapid_fire(process, find::SHOOTER_CALL, find::SHOOTING_CALL)
                    .map(|hook| vec![hook])
            }
            Self::AutoCollect => {
                Hook::auto_collect(process, find::COIN_UPDATE, find::COIN_COLLECT)
                    .map(|hook| vec![hook])
            }
            Self::FreePlant => [find::GET_COST, find::CURRENT_COST]
                .into_iter()
                .map(|signature| Hook::overwrite(process, signature, 0, &RETURN_ZERO))
                .collect(),
            Self::NoFog => find::FOG_LIMITS
                .into_iter()
                .map(|at| Hook::overwrite(process, find::FOG_LIMIT, at, &[0]))
                .collect(),
            Self::PlantAnywhere => {
                Hook::plant_anywhere(process, find::CAN_PLANT).map(|hook| vec![hook])
            }
            Self::StinkyAwake => {
                Hook::overwrite(process, find::STINKY_AWAKE, 0, &[0xB0, 0x01, 0xC3])
                    .map(|hook| vec![hook])
            }
        }
    }
}