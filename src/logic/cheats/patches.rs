use super::Hook;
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
}

pub const FIRE_RATES: [i32; 5] = [3, 5, 7, 9, 15];

pub const INSTANT: f32 = 1_000_000.0;
pub const DAMAGES: [f32; 6] = [INSTANT, 1.5, 2.0, 3.0, 4.0, 5.0];

pub const PATCHES: [Patch; 9] = [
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
        }
    }
}