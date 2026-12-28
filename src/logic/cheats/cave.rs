use crate::logic::error::{Error, Result};
use crate::logic::process::Process;
use crate::logic::scan::{self, Pattern};

const JUMP: usize = 5;
const SLOT: usize = 256;
const REQUEST: usize = SLOT + 8;
const WIN: usize = SLOT + 12;
const SPAWN: usize = SLOT + 16;
const COIN: usize = SLOT + 8;
const BEAT: usize = SLOT + 16;
const STORE_RCX: [u8; 7] = [0x48, 0x89, 0x0D, (SLOT - 7) as u8, 0, 0, 0];
const MAX_DAMAGE: [u8; 5] = [0xBA, 0x40, 0x42, 0x0F, 0x00];
const CALL: usize = SLOT * 2;
const CALL_DATA: usize = SLOT + 128;
const CALL_STUB: [u8; 61] = [
    0x48, 0x8B, 0x05, 0x79, 0, 0, 0, 0x48, 0x85, 0xC0, 0x74, 0x30,
    0x80, 0xB9, 0x18, 0x01, 0, 0, 0, 0x75, 0x27,
    0x48, 0xC7, 0x05, 0x60, 0, 0, 0, 0, 0, 0, 0,
    0x51, 0x52, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8B, 0xC8,
    0x48, 0x8B, 0x15, 0x60, 0, 0, 0,
    0xFF, 0x15, 0x52, 0, 0, 0, 0x48, 0x83, 0xC4, 0x20, 0x5A, 0x59, 0xC3,
];

pub struct Hook {
    target: usize,
    original: Vec<u8>,
    patch: Vec<u8>,
    slot: usize,
}

fn branch(opcode: u8, from: usize, to: usize) -> Result<[u8; JUMP]> {
    let distance = i32::try_from(to as i64 - (from + JUMP) as i64).map_err(|_| Error::Range)?;
    let mut code = [opcode, 0, 0, 0, 0];
    code[1..].copy_from_slice(&distance.to_le_bytes());
    Ok(code)
}

fn jump(from: usize, to: usize) -> Result<[u8; JUMP]> {
    branch(0xE9, from, to)
}

fn absolute(to: usize) -> [u8; 14] {
    let mut code = [0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    code[6..].copy_from_slice(&(to as u64).to_le_bytes());
    code
}

fn speed_stub(address: usize) -> Vec<u8> {
    let read = (REQUEST - 13) as u32;
    let clear = (REQUEST - 27) as u32;
    [
        &[0x8B, 0x05][..],
        &read.to_le_bytes(),
        &[0x85, 0xC0, 0x74, 0x26, 0xC7, 0x05],
        &clear.to_le_bytes(),
        &[0, 0, 0, 0, 0x51, 0x52, 0x48, 0x83, 0xEC, 0x28, 0x66, 0x0F, 0x6E, 0xC0, 0x48, 0xB8],
        &(address as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28, 0x5A, 0x59],
    ]
    .concat()
}

fn win_stub(address: usize, start: usize) -> Vec<u8> {
    let test = (WIN - start - 7) as u32;
    let clear = (WIN - start - 28) as u32;
    [
        &[0x83, 0x3D][..],
        &test.to_le_bytes(),
        &[0x00, 0x74, 0x3F],
        &[0x80, 0xB9, 0x18, 0x01, 0, 0, 0, 0x75, 0x36],
        &[0xC7, 0x05],
        &clear.to_le_bytes(),
        &[0, 0, 0, 0],
        &[0x83, 0xB9, 0x44, 0x02, 0, 0, 0, 0x7F, 0x23],
        &[0x80, 0xB9, 0x48, 0x02, 0, 0, 0, 0x75, 0x1A],
        &[0x51, 0x52, 0x48, 0x83, 0xEC, 0x28, 0x31, 0xD2, 0x48, 0xB8],
        &(address as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28, 0x5A, 0x59],
    ]
    .concat()
}

fn spawn_stub(address: usize, start: usize) -> Vec<u8> {
    let relative = |field: usize, end: usize| ((field - start - end) as u32).to_le_bytes();
    [
        &[0x8B, 0x05][..],
        &relative(SPAWN, 6),
        &[0x85, 0xC0, 0x74, 0x46],
        &[0x80, 0xB9, 0x18, 0x01, 0, 0, 0, 0x75, 0x3D, 0xC7, 0x05],
        &relative(SPAWN, 29),
        &[0, 0, 0, 0, 0xFF, 0xC8, 0x51, 0x52, 0x48, 0x83, 0xEC, 0x28, 0x8B, 0xD0],
        &[0x44, 0x8B, 0x05],
        &relative(SPAWN + 4, 46),
        &[0x44, 0x8B, 0x0D],
        &relative(SPAWN + 8, 53),
        &[0x48, 0xC7, 0x44, 0x24, 0x20, 0, 0, 0, 0, 0x48, 0xB8],
        &(address as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28, 0x5A, 0x59],
    ]
    .concat()
}

fn coin_stub(address: usize) -> Vec<u8> {
    let relative = |field: usize, end: usize| ((field - end) as u32).to_le_bytes();
    [
        &STORE_RCX[..],
        &[0xFF, 0x05],
        &relative(BEAT, 13),
        &[0x83, 0x3D],
        &relative(COIN, 20),
        &[0x00, 0x74, 0x36, 0xC7, 0x05],
        &relative(COIN, 32),
        &[0, 0, 0, 0],
        &[0x48, 0x83, 0x79, 0x40, 0x00, 0x74, 0x25],
        &[0x51, 0x52, 0x48, 0x83, 0xEC, 0x28, 0x8B, 0x15],
        &relative(COIN + 4, 51),
        &[0x48, 0x8B, 0x49, 0x40, 0x45, 0x33, 0xC0, 0x48, 0xB8],
        &(address as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28, 0x5A, 0x59],
    ]
    .concat()
}

fn collect_stub(address: usize) -> Vec<u8> {
    [
        &[0x8B, 0x81, 0xB0, 0, 0, 0, 0xFF, 0xC8, 0x83, 0xF8, 0x05, 0x77, 0x3B][..],
        &[0x80, 0xB9, 0xA8, 0, 0, 0, 0, 0x75, 0x32],
        &[0x80, 0xB9, 0x8C, 0, 0, 0, 0, 0x75, 0x29],
        &[0x51, 0x52, 0x48, 0x83, 0xEC, 0x38, 0x31, 0xD2, 0x41, 0xB0, 0x01, 0x45, 0x31, 0xC9],
        &[0x48, 0xC7, 0x44, 0x24, 0x20, 0, 0, 0, 0, 0x48, 0xB8],
        &(address as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x38, 0x5A, 0x59],
    ]
    .concat()
}

fn mower_stub(height: usize, x: &[u8], offset: &[u8]) -> Vec<u8> {
    [
        &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x4B, 0x18, 0xB8][..],
        x,
        &[0x66, 0x0F, 0x6E, 0xC8, 0x44, 0x8B, 0x43, 0x34, 0x45, 0x33, 0xC9, 0x48, 0xB8],
        &(height as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0xB8],
        offset,
        &[0x66, 0x0F, 0x6E, 0xC8, 0xF3, 0x0F, 0x58, 0xC1, 0xF3, 0x0F, 0x11, 0x43, 0x24],
        &[0xC7, 0x83, 0x80, 0, 0, 0, 0, 0, 0, 0],
        &[0xC7, 0x83, 0x88, 0, 0, 0, 0, 0, 0, 0],
        &[0xC7, 0x83, 0x94, 0, 0, 0, 0, 0, 0, 0],
        &[0xC7, 0x83, 0x98, 0, 0, 0, 0, 0, 0, 0],
        &[0x48, 0x83, 0xC4, 0x28, 0xC3],
    ]
    .concat()
}

fn rapid_stub(shooter: usize, shooting: usize) -> Vec<u8> {
    [
        &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x8B, 0x35][..],
        &((SLOT - 11) as u32).to_le_bytes(),
        &[0x33, 0xD2, 0x48, 0x8B, 0xCB, 0x48, 0xB8],
        &(shooter as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0xFF, 0xCE, 0x7E, 0x13, 0x33, 0xD2, 0x48, 0x8B, 0xCB, 0x48, 0xB8],
        &(shooting as u64).to_le_bytes(),
        &[0xFF, 0xD0, 0xEB, 0xD8, 0x48, 0x83, 0xC4, 0x20, 0x5E, 0xC3],
    ]
    .concat()
}

impl Hook {
    pub fn plant_anywhere(process: &Process, signature: &str) -> Result<Self> {
        const ALLOW_INSIDE_GRID: [u8; 32] = [
            0x83, 0xFA, 0x08, 0x77, 0x1B,
            0x41, 0x83, 0xF8, 0x05, 0x77, 0x15,
            0x44, 0x89, 0xC0,
            0x4C, 0x8B, 0x91, 0x58, 0x01, 0, 0,
            0x41, 0x83, 0x7C, 0x82, 0x20, 0x00,
            0x74, 0x03,
            0x31, 0xC0, 0xC3,
        ];
        Self::prepare(process, signature, &ALLOW_INSIDE_GRID, 6)
    }

    pub fn auto_collect(process: &Process, update: &str, collect: &str) -> Result<Self> {
        let pattern = Pattern::parse(collect).ok_or(Error::Signature(0))?;
        let address = process.module.base + scan::unique(&pattern, &process.image())?;
        Self::prepare(process, update, &collect_stub(address), 6)
    }
    pub fn capture_mouse(process: &Process, signature: &str) -> Result<Self> {
        const STORE_POINT: [u8; 13] = [
            0x89, 0x15, (SLOT - 6) as u8, 0, 0, 0,
            0x44, 0x89, 0x05, (SLOT + 4 - 13) as u8, 0, 0, 0,
        ];
        let hook = Self::prepare(process, signature, &STORE_POINT, JUMP)?;
        hook.set(process, true)?;
        Ok(hook)
    }

    pub fn point(&self, process: &Process) -> Result<(i32, i32)> {
        let x = process.read(self.slot).map(i32::from_le_bytes)?;
        let y = process.read(self.slot + 4).map(i32::from_le_bytes)?;
        Ok((x, y))
    }

    pub fn capture_store(process: &Process, signature: &str, setter: &str) -> Result<Self> {
        let pattern = Pattern::parse(setter).ok_or(Error::Signature(0))?;
        let address = process.module.base + scan::unique(&pattern, &process.image())?;
        let hook = Self::prepare(process, signature, &coin_stub(address), 8)?;
        hook.set(process, true)?;
        Ok(hook)
    }

    pub fn beats(&self, process: &Process) -> Result<i32> {
        process.read(self.slot + BEAT - SLOT).map(i32::from_le_bytes)
    }

    pub fn request_coins(&self, process: &Process, value: i32) -> Result<()> {
        process.write(self.slot + COIN + 4 - SLOT, &value.to_le_bytes())?;
        process.write(self.slot + COIN - SLOT, &1i32.to_le_bytes())
    }

    pub fn set_win(&self, process: &Process, pending: bool) -> Result<()> {
        process.write(self.slot + WIN - SLOT, &i32::from(pending).to_le_bytes())
    }

    pub fn request_spawn(
        &self,
        process: &Process,
        kind: i32,
        column: i32,
        row: i32,
    ) -> Result<()> {
        let request = self.slot + SPAWN - SLOT;
        process.write(request + 4, &[column.to_le_bytes(), row.to_le_bytes()].concat())?;
        process.write(request, &(kind + 1).to_le_bytes())
    }

    pub fn win_pending(&self, process: &Process) -> bool {
        process
            .read(self.slot + WIN - SLOT)
            .is_ok_and(|bytes| i32::from_le_bytes(bytes) != 0)
    }

    pub fn capture_rcx(
        process: &Process,
        signature: &str,
        setter: Option<usize>,
        fade: Option<usize>,
        spawner: Option<usize>,
    ) -> Result<Self> {
        let mut prefix = STORE_RCX.to_vec();
        if let Some(address) = setter {
            prefix.extend(speed_stub(address));
        }
        if let Some(address) = fade {
            prefix.extend(win_stub(address, prefix.len()));
        }
        if let Some(address) = spawner {
            prefix.extend(spawn_stub(address, prefix.len()));
        }
        prefix.extend(branch(0xE8, prefix.len(), CALL)?);
        let hook = Self::prepare(process, signature, &prefix, 6)?;
        process.write(hook.slot + CALL - SLOT, &CALL_STUB)?;
        hook.set(process, true)?;
        Ok(hook)
    }

    pub fn call(&self, process: &Process, function: usize, target: usize) -> Result<bool> {
        self.call_with(process, function, target, 0)
    }

    pub fn call_with(
        &self,
        process: &Process,
        function: usize,
        target: usize,
        extra: usize,
    ) -> Result<bool> {
        let data = self.slot + CALL_DATA;
        let free = process.read::<8>(data)? == [0; 8];
        if free {
            process.write(data + 16, &(extra as u64).to_le_bytes())?;
            process.write(data + 8, &(function as u64).to_le_bytes())?;
            process.write(data, &(target as u64).to_le_bytes())?;
        }
        Ok(free)
    }

    pub fn idle(&self, process: &Process) -> bool {
        process
            .read::<8>(self.slot + CALL_DATA)
            .is_ok_and(|target| target == [0; 8])
    }

    pub fn request_speed(&self, process: &Process, value: f32) -> Result<()> {
        process.write(self.slot + REQUEST - SLOT, &value.to_le_bytes())
    }

    pub fn scale_damage(process: &Process, signature: &str, limit: f32) -> Result<Self> {
        const SCALE: [u8; 24] = [
            0xF3, 0x0F, 0x2A, 0xC2,
            0xF3, 0x0F, 0x59, 0x05, (SLOT + 4 - 12) as u8, 0, 0, 0,
            0xF3, 0x0F, 0x5D, 0x05, (SLOT + 8 - 20) as u8, 0, 0, 0,
            0xF3, 0x0F, 0x2C, 0xD0,
        ];
        let hook = Self::prepare(process, signature, &SCALE, JUMP)?;
        process.write(hook.slot + 8, &limit.to_le_bytes())?;
        Ok(hook)
    }

    pub fn overwrite(process: &Process, signature: &str, at: usize, patch: &[u8]) -> Result<Self> {
        let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
        let image = process.image();
        let start = scan::unique(&pattern, &image)? + at;
        Ok(Self {
            target: process.module.base + start,
            original: image[start..start + patch.len()].to_vec(),
            patch: patch.to_vec(),
            slot: 0,
        })
    }

    pub fn crush_vehicle(
        process: &Process,
        site: &str,
        at: usize,
        damage: &str,
        reference: usize,
    ) -> Result<Self> {
        let image = process.image();
        let find = |signature: &str| -> Result<usize> {
            let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
            Ok(scan::unique(&pattern, &image)?)
        };
        let base = process.module.base;
        let start = find(site)? + at;
        let destination = base
            + scan::rip_relative(&image, find(damage)? + reference, 1, JUMP)
                .ok_or(Error::Range)?;
        let cave = process.allocate(32)?;
        let mut code = MAX_DAMAGE.to_vec();
        code.extend([0x45, 0x33, 0xC0, 0x45, 0x33, 0xC9]);
        code.extend(absolute(destination));
        process.write(cave, &code)?;
        let gate = process.gate(&absolute(cave))?;
        Ok(Self {
            target: base + start,
            original: image[start..start + JUMP].to_vec(),
            patch: branch(0xE8, base + start, gate)?.to_vec(),
            slot: 0,
        })
    }

    pub fn redirect_calls(
        process: &Process,
        signature: &str,
        sources: &[usize],
        reference: usize,
    ) -> Result<Vec<Self>> {
        let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
        let image = process.image();
        let index = scan::unique(&pattern, &image)?;
        let base = process.module.base;
        let destination = base
            + scan::rip_relative(&image, index + reference, 1, JUMP).ok_or(Error::Range)?;
        sources
            .iter()
            .map(|&source| {
                let start = index + source;
                let target = base + start;
                Ok(Self {
                    target,
                    original: image[start..start + JUMP].to_vec(),
                    patch: branch(0xE8, target, destination)?.to_vec(),
                    slot: 0,
                })
            })
            .collect()
    }

    fn prepare(process: &Process, signature: &str, prefix: &[u8], stolen: usize) -> Result<Self> {
        let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
        let image = process.image();
        let index = scan::unique(&pattern, &image)?;
        let original = image[index..index + stolen].to_vec();
        Self::detour(process, process.module.base + index, original, prefix)
    }

    pub fn scale_time(process: &Process, setter: usize) -> Result<Self> {
        const SKIP: usize = 11;
        const EXPECTED: [u8; 5] = [0x0F, 0x29, 0x74, 0x24, 0x20];
        const SCALE: [u8; 16] = [
            0xF3, 0x0F, 0x11, 0x05, (SLOT - 8) as u8, 0, 0, 0,
            0xF3, 0x0F, 0x59, 0x05, (SLOT + 4 - 16) as u8, 0, 0, 0,
        ];
        let target = setter + SKIP;
        if process.read::<5>(target)? != EXPECTED {
            return Err(Error::Patch);
        }
        let hook = Self::detour(process, target, EXPECTED.to_vec(), &SCALE)?;
        hook.set_factor(process, 1.0)?;
        hook.set(process, true)?;
        Ok(hook)
    }

    pub fn swap_shot(process: &Process, signature: &str) -> Result<Self> {
        const SWAP: [u8; 31] = [
            0x83, 0x7C, 0x24, 0x30, 0x09, 0x74, 0x18,
            0x83, 0x7C, 0x24, 0x30, 0x0B, 0x74, 0x11,
            0x83, 0x7C, 0x24, 0x30, 0x0D, 0x74, 0x0A,
            0x8B, 0x05, (SLOT - 27) as u8, 0, 0, 0,
            0x89, 0x44, 0x24, 0x30,
        ];
        Self::prepare(process, signature, &SWAP, JUMP)
    }

    pub fn pick_seed(process: &Process, signature: &str) -> Result<Self> {
        const PICK: [u8; 6] = [0x8B, 0x15, (SLOT - 6) as u8, 0, 0, 0];
        Self::prepare(process, signature, &PICK, JUMP)
    }

    pub fn pick_plant(process: &Process, signature: &str, kinds: &[i32]) -> Result<Self> {
        const ROTATE: [u8; 31] = [
            0x8B, 0x05, (SLOT - 6) as u8, 0, 0, 0,
            0xFF, 0x05, (SLOT - 12) as u8, 0, 0, 0,
            0x33, 0xD2,
            0xF7, 0x35, (SLOT + 4 - 20) as u8, 0, 0, 0,
            0x48, 0x8D, 0x05, (SLOT + 8 - 27) as u8, 0, 0, 0,
            0x8B, 0x04, 0x90,
            0xC3,
        ];
        let hook = Self::prepare(process, signature, &ROTATE, JUMP)?;
        hook.set_choices(process, kinds)?;
        Ok(hook)
    }

    pub fn set_choices(&self, process: &Process, kinds: &[i32]) -> Result<()> {
        let bytes: Vec<u8> = kinds.iter().flat_map(|kind| kind.to_le_bytes()).collect();
        process.write(self.slot + 8, &bytes)?;
        process.write(self.slot + 4, &(kinds.len() as i32).to_le_bytes())
    }

    pub fn keep_mower(process: &Process, exit: &str, setup: &str) -> Result<Self> {
        const DIE_CALL: usize = 19;
        const HEIGHT_CALL: usize = 14;
        const OFFSET_LOAD: usize = 28;
        let image = process.image();
        let find = |signature: &str| -> Result<usize> {
            let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
            Ok(scan::unique(&pattern, &image)?)
        };
        let site = find(exit)? + DIE_CALL;
        let start = find(setup)?;
        let relative = |at: usize, skip: usize, length: usize| {
            scan::rip_relative(&image, at, skip, length).ok_or(Error::Range)
        };
        let height = process.module.base + relative(start + HEIGHT_CALL, 1, JUMP)?;
        let x = relative(start, 4, 8)?;
        let offset = relative(start + OFFSET_LOAD, 4, 8)?;
        let cave = process.allocate(SLOT)?;
        process.write(cave, &mower_stub(height, &image[x..x + 4], &image[offset..offset + 4]))?;
        let gate = process.gate(&absolute(cave))?;
        let target = process.module.base + site;
        Ok(Self {
            target,
            original: image[site..site + JUMP].to_vec(),
            patch: branch(0xE8, target, gate)?.to_vec(),
            slot: 0,
        })
    }

    pub fn multiply_loot(process: &Process, signature: &str) -> Result<Self> {
        const MULTIPLY: [u8; 11] = [
            0x29, 0xF5,
            0x0F, 0xAF, 0x35, (SLOT - 9) as u8, 0, 0, 0,
            0x01, 0xF5,
        ];
        let hook = Self::prepare(process, signature, &MULTIPLY, 6)?;
        hook.set_multiplier(process, 1)?;
        Ok(hook)
    }

    pub fn multiply_sun(process: &Process, signature: &str) -> Result<Self> {
        const MULTIPLY: [u8; 7] = [0x0F, 0xAF, 0x15, (SLOT - 7) as u8, 0, 0, 0];
        let hook = Self::prepare(process, signature, &MULTIPLY, JUMP)?;
        hook.set_multiplier(process, 1)?;
        Ok(hook)
    }

    pub fn rapid_fire(process: &Process, shooter: &str, shooting: &str) -> Result<Self> {
        const SHOOTER: usize = 14;
        const SHOOTING: usize = 5;
        let image = process.image();
        let find = |signature: &str, at: usize| -> Result<(usize, usize)> {
            let pattern = Pattern::parse(signature).ok_or(Error::Signature(0))?;
            let site = scan::unique(&pattern, &image)? + at;
            let destination = scan::rip_relative(&image, site, 1, JUMP).ok_or(Error::Range)?;
            Ok((site, process.module.base + destination))
        };
        let (site, update_shooter) = find(shooter, SHOOTER)?;
        let (_, update_shooting) = find(shooting, SHOOTING)?;
        let cave = process.allocate(SLOT * 2)?;
        process.write(cave, &rapid_stub(update_shooter, update_shooting))?;
        let gate = process.gate(&absolute(cave))?;
        let target = process.module.base + site;
        Ok(Self {
            target,
            original: image[site..site + JUMP].to_vec(),
            patch: branch(0xE8, target, gate)?.to_vec(),
            slot: cave + SLOT,
        })
    }

    pub fn set_multiplier(&self, process: &Process, value: i32) -> Result<()> {
        process.write(self.slot, &value.to_le_bytes())
    }

    pub fn set_factor(&self, process: &Process, value: f32) -> Result<()> {
        process.write(self.slot + 4, &value.to_le_bytes())
    }

    pub fn base(&self, process: &Process) -> Result<f32> {
        process.read(self.slot).map(f32::from_le_bytes)
    }

    fn detour(process: &Process, target: usize, original: Vec<u8>, prefix: &[u8]) -> Result<Self> {
        let stolen = original.len();
        let cave = process.allocate(SLOT * 4)?;
        let back = absolute(target + stolen);
        process.write(cave, &[prefix, original.as_slice(), back.as_slice()].concat())?;

        let mut patch = vec![0x90; stolen];
        patch[..JUMP].copy_from_slice(&jump(target, process.gate(&absolute(cave))?)?);

        Ok(Self { target, original, patch, slot: cave + SLOT })
    }

    pub fn slot(&self) -> usize {
        self.slot
    }

    pub fn set(&self, process: &Process, on: bool) -> Result<()> {
        let (wanted, expected) = if on {
            (&self.patch, &self.original)
        } else {
            (&self.original, &self.patch)
        };
        let mut current = vec![0; wanted.len()];
        process.read_into(self.target, &mut current)?;
        if current == *wanted {
            Ok(())
        } else if current == *expected {
            process.write(self.target, wanted)
        } else {
            Err(Error::Patch)
        }
    }
}