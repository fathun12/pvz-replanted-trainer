use super::Process;
use crate::logic::error::{Error, Result};
use windows_sys::Win32::System::Diagnostics::Debug::*;
use windows_sys::Win32::System::Memory::*;

const CHUNK: usize = 0x10000;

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

    pub fn allocate_near(&self, size: usize) -> Result<usize> {
        const STEP: usize = 0x10000;
        const RANGE: usize = 0x7000_0000;
        (1..RANGE / STEP)
            .filter_map(|index| self.module.base.checked_sub(index * STEP))
            .map(|address| unsafe {
                VirtualAllocEx(
                    self.handle.raw(),
                    address as _,
                    size,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_EXECUTE_READWRITE,
                )
            })
            .find(|pointer| !pointer.is_null())
            .map(|pointer| pointer as usize)
            .ok_or_else(Error::last_os)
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