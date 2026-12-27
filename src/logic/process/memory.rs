use super::Process;
use crate::logic::error::{Error, Result};
use windows_sys::Win32::System::Diagnostics::Debug::*;
use windows_sys::Win32::System::Memory::*;

const CHUNK: usize = 0x10000;
const ARENA: usize = 0x10000;
const PADDING: u8 = 0xCC;

impl Process {
    pub fn read_into(&self, address: usize, buffer: &mut [u8]) -> Result<()> {
        let done = unsafe {
            ReadProcessMemory(
                self.handle.raw(),
                address as _,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                std::ptr::null_mut(),
            )
        };
        if done == 0 { Err(Error::last_os()) } else { Ok(()) }
    }

    pub fn read<const N: usize>(&self, address: usize) -> Result<[u8; N]> {
        let mut buffer = [0; N];
        self.read_into(address, &mut buffer)?;
        Ok(buffer)
    }

    pub fn follow(&self, base: usize, offsets: &[usize]) -> Result<usize> {
        offsets.iter().try_fold(base, |address, &offset| {
            Ok(u64::from_le_bytes(self.read(address)?) as usize + offset)
        })
    }

    pub fn image(&self) -> Vec<u8> {
        let mut image = vec![0; self.module.size];
        for (index, chunk) in image.chunks_mut(CHUNK).enumerate() {
            if self.read_into(self.module.base + index * CHUNK, chunk).is_err() {
                chunk.fill(0);
            }
        }
        image
    }

    pub fn allocate(&self, size: usize) -> Result<usize> {
        let size = size.next_multiple_of(16);
        let (mut next, mut end) = self.arena.get();
        if end - next < size {
            let pointer = unsafe {
                VirtualAllocEx(
                    self.handle.raw(),
                    std::ptr::null(),
                    ARENA,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_EXECUTE_READWRITE,
                )
            };
            if pointer.is_null() {
                return Err(Error::last_os());
            }
            next = pointer as usize;
            end = next + ARENA;
        }
        self.arena.set((next + size, end));
        Ok(next)
    }

    pub fn gate(&self, code: &[u8]) -> Result<usize> {
        let mut run = 0;
        for (index, byte) in self.image().into_iter().enumerate() {
            run = if byte == PADDING { run + 1 } else { 0 };
            if run <= code.len() {
                continue;
            }
            let address = self.module.base + index + 1 - code.len();
            if self.executable(address) {
                self.write(address, code)?;
                return Ok(address);
            }
        }
        Err(Error::Cave)
    }

    fn executable(&self, address: usize) -> bool {
        const EXECUTE: u32 = PAGE_EXECUTE
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_EXECUTE_WRITECOPY;
        let mut region: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let length = size_of::<MEMORY_BASIC_INFORMATION>();
        let done =
            unsafe { VirtualQueryEx(self.handle.raw(), address as _, &mut region, length) };
        done != 0 && region.Protect & EXECUTE != 0
    }

    pub fn write(&self, address: usize, bytes: &[u8]) -> Result<()> {
        let process = self.handle.raw();
        let mut previous = 0;
        unsafe {
            if VirtualProtectEx(
                process,
                address as _,
                bytes.len(),
                PAGE_EXECUTE_READWRITE,
                &mut previous,
            ) == 0
            {
                return Err(Error::last_os());
            }
            let done = WriteProcessMemory(
                process,
                address as _,
                bytes.as_ptr().cast(),
                bytes.len(),
                std::ptr::null_mut(),
            );
            let outcome = if done == 0 { Err(Error::last_os()) } else { Ok(()) };
            VirtualProtectEx(process, address as _, bytes.len(), previous, &mut previous);
            FlushInstructionCache(process, address as _, bytes.len());
            outcome
        }
    }
}