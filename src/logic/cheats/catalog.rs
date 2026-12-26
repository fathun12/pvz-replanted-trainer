use super::freeze::Resource;
use super::patches::Patch;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Lang {
    #[default]
    Id,
    En,
}

impl Lang {
    pub const fn next(self) -> Self {
        match self {
            Self::Id => Self::En,
            Self::En => Self::Id,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Text(pub &'static str, pub &'static str);

impl Text {
    pub const fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::Id => self.0,
            Lang::En => self.1,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Effect {
    Freeze(Resource),
    NoCooldown,
    Patch(Patch),
    FreezeZombies,
    GameSpeed,
    DragPlant,
    SpawnZombie,
    Damage,
    FastFire,
    KillZombies,
    SlowZombies,
    Hypnotize,
    RefillMowers,
}

impl Effect {
    pub const fn is_action(self) -> bool {
        matches!(self, Self::KillZombies | Self::Hypnotize | Self::RefillMowers)
    }
}

pub struct Feature {
    pub key: &'static str,
    pub name: Text,
    pub effect: Option<Effect>,
}

const fn feature(
    key: &'static str,
    id: &'static str,
    en: &'static str,
    effect: Effect,
) -> Feature {
    Feature { key, name: Text(id, en), effect: Some(effect) }
}

pub const CATALOG: [Feature; 18] = [
    feature("F1", "Sun", "Sun", Effect::Freeze(Resource::Sun)),
    feature("F2", "Coin", "Coins", Effect::Freeze(Resource::Coin)),
    feature("F3", "Tanpa cooldown", "No cooldown", Effect::NoCooldown),
    feature("F4", "Damage", "Damage", Effect::Damage),
    feature("F5", "Freeze zombie", "Freeze zombies", Effect::FreezeZombies),
    feature("F6", "Tanaman kebal", "Invincible plants", Effect::Patch(Patch::Invincible)),
    feature("F7", "Ambil sun dan coin", "Auto collect", Effect::Patch(Patch::AutoCollect)),
    feature("F8", "Hilangkan kabut", "Remove fog", Effect::Patch(Patch::NoFog)),
    feature("F9", "Tanam gratis", "Free planting", Effect::Patch(Patch::FreePlant)),
    feature("F10", "Tanam di mana saja", "Plant anywhere", Effect::Patch(Patch::PlantAnywhere)),
    feature("F11", "Kecepatan", "Game speed", Effect::GameSpeed),
    feature("Drag", "Geser tanaman", "Move plants", Effect::DragPlant),
    feature("MMB", "Spawn zombie", "Spawn zombie", Effect::SpawnZombie),
    feature("", "Tembakan cepat", "Rapid fire", Effect::FastFire),
    feature("Ctrl+1", "Bunuh semua", "Kill all", Effect::KillZombies),
    feature("Ctrl+2", "Zombie lambat", "Slow zombies", Effect::SlowZombies),
    feature("Ctrl+3", "Hipnotis semua", "Hypnotize all", Effect::Hypnotize),
    feature("Ctrl+4", "Isi ulang mower", "Refill mowers", Effect::RefillMowers),
];