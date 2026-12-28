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
    HoldWaves,
    NextWave,
    FastBelt,
    PickSeed,
    RevealVases,
    NearWin,
    ZenStock,
    GrowPlants,
    ClearLawn,
    GrowTree,
    UnlockShop,
    ImmuneZombies,
    AutoBattle,
    LootRate,
    CareAll,
    FastCoins,
    SunRain,
    SwapShot,
    UnlockModes,
}

impl Effect {
    pub const fn is_action(self) -> bool {
        matches!(
            self,
            Self::KillZombies | Self::Hypnotize | Self::RefillMowers | Self::NextWave | Self::NearWin | Self::GrowPlants | Self::ClearLawn | Self::GrowTree | Self::UnlockShop | Self::CareAll | Self::UnlockModes
        )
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

pub const CATALOG: [Feature; 40] = [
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
    feature("Ctrl+Shift+1", "Tembakan cepat", "Rapid fire", Effect::FastFire),
    feature("Ctrl+1", "Bunuh semua", "Kill all", Effect::KillZombies),
    feature("Ctrl+2", "Zombie lambat", "Slow zombies", Effect::SlowZombies),
    feature("Ctrl+3", "Hipnotis semua", "Hypnotize all", Effect::Hypnotize),
    feature("Ctrl+4", "Isi ulang mower", "Refill mowers", Effect::RefillMowers),
    feature("Ctrl+5", "Tahan gelombang", "Hold waves", Effect::HoldWaves),
    feature("Ctrl+6", "Panggil gelombang", "Next wave", Effect::NextWave),
    feature("Ctrl+7", "Conveyor cepat", "Fast conveyor", Effect::FastBelt),
    feature("Ctrl+8", "Pilih kartu", "Pick card", Effect::PickSeed),
    feature("Ctrl+9", "Lihat isi vas", "Reveal vases", Effect::RevealVases),
    feature("Ctrl+0", "Skor Beghouled 75", "Beghouled score 75", Effect::NearWin),
    feature("Alt+1", "Stok Zen Garden", "Zen Garden stock", Effect::ZenStock),
    feature("Alt+2", "Tanaman dewasa", "Grow plants", Effect::GrowPlants),
    feature("Alt+3", "Bersihkan halaman", "Clear lawn", Effect::ClearLawn),
    feature("Alt+4", "Tumbuhkan pohon", "Grow tree", Effect::GrowTree),
    feature("Alt+5", "Buka isi toko", "Unlock shop", Effect::UnlockShop),
    feature("Alt+6", "Zombie kebal", "Invincible zombies", Effect::ImmuneZombies),
    feature("Alt+7", "Menang otomatis", "Auto battle", Effect::AutoBattle),
    feature("Alt+8", "Stinky tidak tidur", "Stinky stays awake", Effect::Patch(Patch::StinkyAwake)),
    feature("Alt+9", "Kado lebih sering", "More presents", Effect::LootRate),
    feature("Alt+0", "Rawat semua", "Care for all", Effect::CareAll),
    feature("Ctrl+Shift+2", "Panen koin cepat", "Fast coins", Effect::FastCoins),
    feature("Ctrl+Shift+3", "Kado tanaman baru", "New plant gifts", Effect::Patch(Patch::NewPlants)),
    feature("Ctrl+Shift+4", "Mower abadi", "Immortal mowers", Effect::Patch(Patch::ImmortalMower)),
    feature("Ctrl+Shift+5", "Sun jatuh lebih sering", "More sun drops", Effect::SunRain),
    feature("Ctrl+Shift+6", "Ganti peluru", "Swap bullets", Effect::SwapShot),
    feature("Ctrl+Shift+7", "Buka semua mode", "Unlock all modes", Effect::UnlockModes),
];