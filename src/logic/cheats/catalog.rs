use super::freeze::Resource;
use super::patches::Patch;

#[derive(Clone, Copy)]
pub enum Effect {
    Freeze(Resource),
    NoCooldown,
    Patch(Patch),
    FreezeZombies,
    NoFog,
    GameSpeed,
    DragPlant,
    SpawnZombie,
}

pub struct Feature {
    pub key: &'static str,
    pub name: &'static str,
    pub effect: Option<Effect>,
}

const fn feature(key: &'static str, name: &'static str, effect: Option<Effect>) -> Feature {
    Feature { key, name, effect }
}

pub const CATALOG: [Feature; 13] = [
    feature("F1", "Sun tak terbatas", Some(Effect::Freeze(Resource::Sun))),
    feature("F2", "Coin tak terbatas", Some(Effect::Freeze(Resource::Coin))),
    feature("F3", "Tanpa cooldown", Some(Effect::NoCooldown)),
    feature("F4", "Instant kill", Some(Effect::Patch(Patch::InstantKill))),
    feature("F5", "Freeze zombie", Some(Effect::FreezeZombies)),
    feature("F6", "Tanaman kebal", Some(Effect::Patch(Patch::Invincible))),
    feature("F7", "Ambil sun dan coin", Some(Effect::Patch(Patch::AutoCollect))),
    feature("F8", "Hilangkan kabut", Some(Effect::NoFog)),
    feature("F9", "Tanam gratis", Some(Effect::Patch(Patch::FreePlant))),
    feature("F10", "Tanam di mana saja", Some(Effect::Patch(Patch::PlantAnywhere))),
    feature("F11", "Kecepatan", Some(Effect::GameSpeed)),
    feature("Drag", "Geser tanaman", Some(Effect::DragPlant)),
    feature("MMB", "Spawn zombie", Some(Effect::SpawnZombie)),
];