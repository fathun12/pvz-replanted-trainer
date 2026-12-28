use super::cheats::{
    self, Amount, CATALOG, Effect, Hook, Lang, MODES, MULTIPLIERS, Mode, PATCHES, Patch,
    RESOURCES, Resource, Text,
};
use super::error::{Error, Result};
use super::game::{MODULE_NAME, PROCESS_NAME, signatures};
use super::process::Process;
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum WinState {
    #[default]
    Unavailable,
    Ready,
    Waiting,
}

fn explain(error: &Error) -> Text {
    match error {
        Error::Signature(0) => Text("Kode game berubah", "Game code changed"),
        Error::Signature(_) => Text("Signature ganda", "Ambiguous signature"),
        Error::Patch | Error::Cave => Text("Restart game", "Restart the game"),
        _ => Text("Gagal dipasang", "Failed to install"),
    }
}

struct Session {
    process: Process,
    board: Result<Hook>,
    patches: [Result<Vec<Hook>>; PATCHES.len()],
    scale: Result<Hook>,
    factor: f32,
    fade: Result<usize>,
    mouse: Result<Hook>,
    held: Option<usize>,
    pressed: bool,
    spawner: Result<usize>,
    kill: Result<usize>,
    charm: Result<usize>,
    die_mower: Result<usize>,
    init_mowers: Result<usize>,
    grid_die: Result<usize>,
    tree_grow: Result<usize>,
    tend: Result<usize>,
    care: Vec<(usize, usize, usize)>,
    orders: Vec<cheats::Order>,
    rolling: Option<Vec<usize>>,
    middle: bool,
    store: Result<Hook>,
    beat: i32,
    auto: bool,
}

impl Session {
    fn attach() -> Option<Self> {
        let mut process = Process::attach(PROCESS_NAME, MODULE_NAME).ok()?;
        let setter = cheats::setter(&process);
        let fade = cheats::fade_out(&process);
        let spawner = cheats::spawner_address(&process);
        let kill = cheats::zombie_function(&process, signatures::DIE_WITH_LOOT);
        let charm = cheats::zombie_function(&process, signatures::MIND_CONTROL);
        let die_mower = cheats::zombie_function(&process, signatures::MOWER_DIE);
        let init_mowers = cheats::mower_filler(&process);
        let grid_die = cheats::zombie_function(&process, signatures::GRID_DIE);
        let tree_grow = cheats::zombie_function(&process, signatures::TREE_GROW);
        let tend = cheats::tend_function(&process);
        let board = Hook::capture_rcx(
            &process,
            signatures::BOARD_UPDATE,
            setter.as_ref().ok().copied(),
            fade.as_ref().ok().copied(),
            spawner.as_ref().ok().copied(),
        );
        let scale = setter.and_then(|address| Hook::scale_time(&process, address));
        let factor = cheats::NORMAL;
        let mouse = Hook::capture_mouse(&process, signatures::MOUSE_MOVE);
        let store =
            Hook::capture_store(&process, signatures::STORE_TICK, signatures::SET_COINS);
        let patches = PATCHES.map(|patch| patch.install(&process));
        process.forget_image();
        let (held, pressed) = (None, false);
        let middle = false;
        Some(Self {
            process,
            board,
            patches,
            scale,
            factor,
            fade,
            mouse,
            held,
            pressed,
            spawner,
            kill,
            charm,
            die_mower,
            init_mowers,
            grid_die,
            tree_grow,
            tend,
            care: Vec::new(),
            orders: Vec::new(),
            rolling: None,
            middle,
            store,
            beat: 0,
            auto: false,
        })
    }

    fn fault(&self, effect: Effect) -> Option<&Error> {
        let patch = |wanted: Patch| {
            PATCHES
                .iter()
                .position(|&found| found == wanted)
                .and_then(|index| self.patches[index].as_ref().err())
        };
        let own = match effect {
            Effect::Patch(wanted) => patch(wanted),
            Effect::Damage | Effect::ImmuneZombies => patch(Patch::Damage),
            Effect::FastFire => patch(Patch::RapidFire),
            Effect::LootRate => patch(Patch::LootRate),
            Effect::PickSeed => patch(Patch::ConveyorPick),
            Effect::SwapShot => patch(Patch::SwapShot),
            Effect::GameSpeed => self.scale.as_ref().err(),
            Effect::DragPlant => self.mouse.as_ref().err(),
            Effect::SpawnZombie => self.mouse.as_ref().err().or(self.spawner.as_ref().err()),
            Effect::KillZombies | Effect::AutoBattle => self.kill.as_ref().err(),
            Effect::ClearLawn => self.grid_die.as_ref().err(),
            Effect::GrowTree => self.tree_grow.as_ref().err(),
            Effect::CareAll => self.tend.as_ref().err(),
            Effect::Hypnotize => self.charm.as_ref().err(),
            Effect::RefillMowers => {
                self.die_mower.as_ref().err().or(self.init_mowers.as_ref().err())
            }
            _ => None,
        };
        self.board.as_ref().err().or(own)
    }

    fn act(&mut self, effect: Effect) {
        let Ok(board) = &self.board else { return };
        let (process, slot) = (&self.process, board.slot());
        if let (Effect::CareAll, Ok(tend)) = (effect, &self.tend)
            && self.care.is_empty()
        {
            self.care = cheats::tend(process, slot, *tend);
        }
        let fresh = match (effect, &self.kill, &self.charm) {
            (Effect::KillZombies, Ok(kill), _) => {
                cheats::targets(process, slot, *kill, &cheats::BOSS)
            }
            (Effect::Hypnotize, _, Ok(charm)) => {
                cheats::targets(process, slot, *charm, &cheats::UNCHARMABLE)
            }
            (Effect::ClearLawn, ..) => match &self.grid_die {
                Ok(die) => cheats::clear_lawn(process, slot, *die),
                Err(_) => Vec::new(),
            },
            (Effect::GrowTree, ..) => match &self.tree_grow {
                Ok(grow) => cheats::grow_tree(process, slot, *grow),
                Err(_) => Vec::new(),
            },
            (Effect::UnlockShop, ..) => {
                cheats::unlock(process, slot);
                Vec::new()
            }
            (Effect::UnlockModes, ..) => {
                cheats::open_modes(process, slot);
                Vec::new()
            }
            (Effect::GrowPlants, ..) => {
                cheats::grow(process, slot);
                Vec::new()
            }
            (Effect::NearWin, ..) => {
                cheats::near_win(process, slot);
                Vec::new()
            }
            (Effect::NextWave, ..) => {
                cheats::advance(process, slot);
                Vec::new()
            }
            (Effect::RefillMowers, ..) => match &self.init_mowers {
                Ok(init) if self.rolling.is_none() => cheats::refill(process, slot, *init)
                    .map(|(before, order)| {
                        self.rolling = Some(before);
                        vec![order]
                    })
                    .unwrap_or_default(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let queued = fresh.iter().any(|new| self.orders.iter().any(|old| old.0 == new.0));
        if !queued {
            self.orders.extend(fresh);
        }
    }

    fn work(&mut self) {
        let Ok(board) = &self.board else { return };
        if !cheats::in_level(&self.process, board.slot()) {
            self.rolling = None;
        } else if let (Some(before), Ok(die), Ok(init)) =
            (&self.rolling, &self.die_mower, &self.init_mowers)
            && !self.orders.iter().any(|order| order.0 == *init)
            && board.idle(&self.process)
            && let Some(extra) = cheats::settle(&self.process, board.slot(), before, *die)
        {
            self.orders.extend(extra);
            self.rolling = None;
        }
        if let Ok(kill) = &self.kill
            && self.auto
            && self.orders.is_empty()
        {
            self.orders = cheats::targets(&self.process, board.slot(), *kill, &cheats::BOSS);
        }
        if !cheats::in_level(&self.process, board.slot()) {
            self.orders.clear();
        } else if cheats::is_running(&self.process, board.slot())
            && let Some(&(function, target, dead)) = self.orders.last()
            && (dead.is_some_and(|field| cheats::gone(&self.process, target + field))
                || board.call(&self.process, function, target).unwrap_or(true))
        {
            self.orders.pop();
        }
        if !cheats::in_level(&self.process, board.slot()) {
            self.care.clear();
        } else if cheats::is_running(&self.process, board.slot())
            && let Some(&(function, garden, plant)) = self.care.last()
            && board.call_with(&self.process, function, garden, plant).unwrap_or(true)
        {
            self.care.pop();
        }
    }

    fn drag(&mut self, down: bool) {
        if down == self.pressed {
            return;
        }
        self.pressed = down;
        if down {
            self.held = None;
            self.relocate();
        } else if self.held.is_some() {
            self.relocate();
            self.held = None;
        }
    }

    fn spawn(&mut self, down: bool, kind: i32) {
        let clicked = down && !self.middle;
        self.middle = down;
        if clicked
            && let (Ok(board), Ok(mouse), Ok(_)) = (&self.board, &self.mouse, &self.spawner)
        {
            cheats::add_zombie(&self.process, board, mouse, kind);
        }
    }

    fn relocate(&mut self) {
        if let (Ok(board), Ok(mouse)) = (&self.board, &self.mouse) {
            self.held = cheats::relocate(&self.process, board.slot(), mouse, self.held);
        }
    }

    fn win_state(&self) -> WinState {
        match (&self.board, &self.fade) {
            (Ok(board), Ok(_)) if board.win_pending(&self.process) => WinState::Waiting,
            (Ok(board), Ok(_)) if cheats::in_level(&self.process, board.slot()) => WinState::Ready,
            _ => WinState::Unavailable,
        }
    }

    fn toggle_win(&self) {
        let state = self.win_state();
        if let Ok(board) = &self.board
            && state != WinState::Unavailable
        {
            let _ = board.set_win(&self.process, state == WinState::Ready);
        }
    }

    fn apply(
        &mut self,
        enabled: &[bool],
        factor: f32,
        damage: f32,
        fire: i32,
        seed: i32,
        loot: i32,
        rain: i32,
        shot: i32,
        amounts: &mut [Amount; 2],
        lang: Lang,
    ) -> String {
        let slot = match &self.board {
            Ok(hook) => hook.slot(),
            Err(error) => return explain(error).get(lang).into(),
        };
        let active: Vec<Effect> = CATALOG
            .iter()
            .zip(enabled)
            .filter_map(|(feature, &on)| feature.effect.filter(|_| on))
            .collect();
        for &effect in &active {
            cheats::apply(&self.process, slot, effect);
        }
        if active.iter().any(|effect| matches!(effect, Effect::SunRain)) {
            cheats::rain(&self.process, slot, rain);
        }
        self.auto = active.iter().any(|effect| matches!(effect, Effect::AutoBattle));
        let beat = self
            .store
            .as_ref()
            .ok()
            .and_then(|hook| hook.beats(&self.process).ok())
            .unwrap_or(self.beat);
        let shop = self.store.as_ref().ok().filter(|_| beat != self.beat);
        self.beat = beat;
        for (amount, resource) in amounts.iter_mut().zip(RESOURCES) {
            let held = active
                .iter()
                .any(|effect| matches!(effect, Effect::Freeze(found) if *found == resource));
            if let Some(value) = amount.target(resource)
                && (held || amount.pending)
                && match resource {
                    Resource::Sun => cheats::write_sun(&self.process, slot, value),
                    Resource::Coin => cheats::write_coins(&self.process, slot, shop, value),
                }
            {
                amount.pending = false;
            }
        }
        let mut failure = None;
        let hit = active.iter().any(|effect| matches!(effect, Effect::Damage)).then_some(damage);
        let immune = active.iter().any(|effect| matches!(effect, Effect::ImmuneZombies));
        let hit = if immune { Some(0.0) } else { hit };
        let boost = active
            .iter()
            .any(|effect| matches!(effect, Effect::Freeze(Resource::Sun)))
            .then(|| amounts[Resource::Sun as usize].multiplier())
            .flatten();
        let rapid = active.iter().any(|effect| matches!(effect, Effect::FastFire));
        let rounds = rapid.then_some(fire);
        let picked = active.iter().any(|effect| matches!(effect, Effect::PickSeed));
        let card = picked.then_some(seed);
        let swapped = active.iter().any(|effect| matches!(effect, Effect::SwapShot));
        let bullet = swapped.then_some(shot);
        let lucky = active.iter().any(|effect| matches!(effect, Effect::LootRate));
        let odds = lucky.then_some(loot);
        let gifts = active
            .iter()
            .any(|effect| matches!(effect, Effect::Patch(Patch::NewPlants)))
            .then(|| cheats::unowned(&self.process, slot))
            .flatten();
        for (state, patch) in self.patches.iter().zip(PATCHES) {
            let on = match patch {
                Patch::SunMultiplier => boost.is_some(),
                Patch::RapidFire => rounds.is_some(),
                Patch::ConveyorPick => card.is_some(),
                Patch::LootRate => odds.is_some(),
                Patch::SwapShot => bullet.is_some(),
                Patch::Damage => hit.is_some(),
                Patch::BowlingKill => hit == Some(cheats::INSTANT),
                _ => active
                    .iter()
                    .any(|effect| matches!(effect, Effect::Patch(found) if *found == patch)),
            };
            let hooks = match state {
                Ok(hooks) => hooks,
                Err(error) => {
                    let reason = on.then(|| format!("{patch:?}: {}", explain(error).get(lang)));
                    failure = failure.or(reason);
                    continue;
                }
            };
            let written = match patch {
                Patch::Damage => hit.map(|value| {
                    hooks.iter().try_for_each(|hook| hook.set_factor(&self.process, value))
                }),
                Patch::RapidFire => rounds.map(|value| {
                    hooks.iter().try_for_each(|hook| hook.set_multiplier(&self.process, value))
                }),
                Patch::ConveyorPick => card.map(|value| {
                    hooks.iter().try_for_each(|hook| hook.set_multiplier(&self.process, value))
                }),
                Patch::NewPlants => gifts.as_ref().map(|kinds| {
                    hooks.iter().try_for_each(|hook| hook.set_choices(&self.process, kinds))
                }),
                Patch::LootRate => odds.map(|value| {
                    hooks.iter().try_for_each(|hook| hook.set_multiplier(&self.process, value))
                }),
                Patch::SwapShot => bullet.map(|value| {
                    hooks.iter().try_for_each(|hook| hook.set_multiplier(&self.process, value))
                }),
                Patch::SunMultiplier => boost.map(|value| {
                    hooks.iter().try_for_each(|hook| hook.set_multiplier(&self.process, value))
                }),
                _ => None,
            };
            let error = written.and_then(Result::err);
            failure = failure.or(error.map(|error| format!("{patch:?}: {error:?}")));
            let error = hooks.iter().try_for_each(|hook| hook.set(&self.process, on)).err();
            failure = failure.or(error.map(|error| format!("{patch:?}: {error:?}")));
        }
        let fast = active.iter().any(|effect| matches!(effect, Effect::GameSpeed));
        let factor = if self.auto { factor.min(2.0) } else { factor };
        failure = failure.or(self.set_speed(if fast { factor } else { cheats::NORMAL }, lang));
        let fade = self.fade.as_ref().err();
        failure = failure.or(fade.map(|error| format!("Win: {}", explain(error).get(lang))));
        if !cheats::in_level(&self.process, slot) {
            self.held = None;
        }
        let held = self.held.and_then(|plant| cheats::held_label(&self.process, plant, lang));
        let shop = self.store.as_ref().err();
        failure = failure.or(shop.map(|error| format!("Coin: {}", explain(error).get(lang))));
        let broken = CATALOG
            .iter()
            .filter(|feature| feature.effect.is_some_and(|effect| self.fault(effect).is_some()))
            .count();
        let broken = (broken > 0)
            .then(|| format!("{broken} {}", Text("fitur rusak", "features broken").get(lang)));
        let store = self.store.as_ref().ok();
        failure
            .or(held)
            .or(broken)
            .unwrap_or_else(|| cheats::readout(&self.process, slot, store))
    }

    fn set_speed(&mut self, wanted: f32, lang: Lang) -> Option<String> {
        let scale = match &self.scale {
            Ok(hook) => hook,
            Err(error) => {
                return (wanted != cheats::NORMAL).then(|| format!("Speed: {error:?}"));
            }
        };
        let board = self.board.as_ref().ok()?;
        if let Err(error) = scale.set_factor(&self.process, wanted) {
            return Some(format!("Speed: {error:?}"));
        }
        if wanted == self.factor || !cheats::is_running(&self.process, board.slot()) {
            return None;
        }
        let base = scale.base(&self.process).ok()?;
        if base > 0.0 {
            board.request_speed(&self.process, base).ok()?;
        } else if wanted != cheats::NORMAL {
            return Some(Text("Atur ulang speed game", "Reset in-game speed").get(lang).into());
        }
        self.factor = wanted;
        None
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if self.factor != cheats::NORMAL {
            self.set_speed(cheats::NORMAL, Lang::default());
            thread::sleep(Duration::from_millis(100));
        }
        let patches = self.patches.iter().flatten().flatten();
        let hooks = self.board.iter().chain(self.scale.iter()).chain(self.mouse.iter());
        let hooks = hooks.chain(self.store.iter());
        let mut restored = true;
        for hook in hooks.chain(patches) {
            restored &= hook.set(&self.process, false).is_ok();
        }
        if restored {
            thread::sleep(Duration::from_millis(100));
            self.process.release_gates();
        }
    }
}

pub struct App {
    enabled: [bool; CATALOG.len()],
    choice: usize,
    damage: usize,
    amounts: [Amount; 2],
    session: Option<Session>,
    detail: Option<String>,
    win: WinState,
    zombie: usize,
    lang: Lang,
    fire: usize,
    seed: usize,
    loot: usize,
    rain: usize,
    shot: usize,
    page: usize,
    faults: [Option<&'static str>; CATALOG.len()],
}

impl Default for App {
    fn default() -> Self {
        Self {
            enabled: [false; CATALOG.len()],
            choice: 0,
            damage: 0,
            amounts: Default::default(),
            session: None,
            detail: None,
            win: WinState::default(),
            zombie: 0,
            lang: Lang::default(),
            fire: 0,
            seed: 0,
            loot: 0,
            rain: 0,
            shot: 0,
            page: 0,
            faults: [None; CATALOG.len()],
        }
    }
}

impl App {
    pub fn refresh(&mut self) -> bool {
        let connected = self.session.is_some();
        match &self.session {
            Some(session) if !session.process.is_alive() => {
                *self = Self { lang: self.lang, page: self.page, ..Self::default() }
            }
            Some(_) => {}
            None => self.session = Session::attach(),
        }
        let (factor, damage, lang) = (self.factor(), cheats::DAMAGES[self.damage], self.lang);
        let fire = cheats::FIRE_RATES[self.fire];
        let seed = cheats::SEEDS[self.seed].1;
        let loot = cheats::LOOT_RATES[self.loot];
        let rain = cheats::SUN_RATES[self.rain];
        let shot = cheats::SHOTS[self.shot].1;
        let waiting = self.amounts.map(|amount| amount.pending);
        let detail = self.session.as_mut().map(|session| {
            session.apply(&self.enabled, factor, damage, fire, seed, loot, rain, shot, &mut self.amounts, lang)
        });
        let win = self.session.as_ref().map(Session::win_state).unwrap_or_default();
        let faults: [Option<&'static str>; CATALOG.len()] = std::array::from_fn(|index| {
            let error = self.session.as_ref()?.fault(CATALOG[index].effect?)?;
            Some(explain(error).get(lang))
        });
        for (on, fault) in self.enabled.iter_mut().zip(faults) {
            *on &= fault.is_none();
        }
        let changed = connected != self.session.is_some()
            || faults != self.faults
            || detail != self.detail
            || win != self.win
            || waiting != self.amounts.map(|amount| amount.pending);
        self.detail = detail;
        self.win = win;
        self.faults = faults;
        changed
    }

    pub fn shutdown(&mut self) {
        self.session = None;
    }

    pub fn win(&mut self) {
        if let Some(session) = &self.session {
            session.toggle_win();
            self.win = session.win_state();
        }
    }

    pub fn win_state(&self) -> WinState {
        self.win
    }

    pub fn mouse_buttons(&mut self, right: bool, middle: bool) {
        let (mut drag, mut spawn) = (false, false);
        for (feature, on) in CATALOG.iter().zip(self.enabled) {
            drag |= on && matches!(feature.effect, Some(Effect::DragPlant));
            spawn |= on && matches!(feature.effect, Some(Effect::SpawnZombie));
        }
        let kind = cheats::ZOMBIES[self.zombie].1;
        if let Some(session) = &mut self.session {
            session.drag(drag && right);
            session.spawn(spawn && middle, kind);
            session.work();
        }
    }

    pub fn choose_zombie(&mut self, index: usize) {
        if index < cheats::ZOMBIES.len() {
            self.zombie = index;
        }
    }

    pub fn zombie(&self) -> usize {
        self.zombie
    }

    pub fn fault(&self, index: usize) -> Option<&'static str> {
        self.faults.get(index).copied().flatten()
    }

    pub fn toggle(&mut self, index: usize) {
        if self.fault(index).is_some() {
            return;
        }
        match CATALOG.get(index).and_then(|feature| feature.effect) {
            Some(effect) if effect.is_action() => {
                if let Some(session) = &mut self.session {
                    session.act(effect);
                }
            }
            _ => {
                if let Some(state) = self.enabled.get_mut(index) {
                    *state = !*state;
                }
            }
        }
    }

    pub fn choose(&mut self, index: usize) {
        if index < cheats::FACTORS.len() {
            self.choice = index;
        }
    }

    pub fn amount(&self, resource: Resource) -> Amount {
        self.amounts[resource as usize]
    }

    pub fn modes(&self) -> [Mode; 2] {
        self.amounts.map(|amount| amount.mode)
    }

    pub fn choose_mode(&mut self, resource: Resource, index: usize) {
        if index < resource.modes() {
            let amount = &mut self.amounts[resource as usize];
            amount.mode = MODES[index];
            amount.pending = false;
        }
    }

    pub fn choose_multiplier(&mut self, index: usize) {
        if index < MULTIPLIERS.len() {
            self.amounts[Resource::Sun as usize].times = index;
        }
    }

    pub fn enter(&mut self, resource: Resource, typed: i32) {
        let amount = &mut self.amounts[resource as usize];
        amount.value = Some((typed / resource.scale()).min(resource.limit()));
        amount.pending = true;
    }

    pub fn choose_seed(&mut self, index: usize) {
        if index < cheats::SEEDS.len() {
            self.seed = index;
        }
    }

    pub fn seed(&self) -> usize {
        self.seed
    }

    pub fn choose_loot(&mut self, index: usize) {
        if index < cheats::LOOT_RATES.len() {
            self.loot = index;
        }
    }

    pub fn loot(&self) -> usize {
        self.loot
    }

    pub fn choose_rain(&mut self, index: usize) {
        if index < cheats::SUN_RATES.len() {
            self.rain = index;
        }
    }

    pub fn rain(&self) -> usize {
        self.rain
    }

    pub fn choose_shot(&mut self, index: usize) {
        if index < cheats::SHOTS.len() {
            self.shot = index;
        }
    }

    pub fn shot(&self) -> usize {
        self.shot
    }

    pub fn choose_fire(&mut self, index: usize) {
        if index < cheats::FIRE_RATES.len() {
            self.fire = index;
        }
    }

    pub fn fire(&self) -> usize {
        self.fire
    }

    pub fn set_page(&mut self, page: usize) {
        self.page = page;
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn choose_damage(&mut self, index: usize) {
        if index < cheats::DAMAGES.len() {
            self.damage = index;
        }
    }

    pub fn damage(&self) -> usize {
        self.damage
    }

    pub fn factor(&self) -> f32 {
        cheats::FACTORS[self.choice]
    }

    pub fn is_enabled(&self, index: usize) -> bool {
        self.enabled.get(index).copied().unwrap_or_default()
    }

    pub fn is_connected(&self) -> bool {
        self.session.is_some()
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
    }

    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}