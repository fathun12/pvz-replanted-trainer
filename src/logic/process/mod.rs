mod handle;
mod memory;
mod module;

use super::error::Result;
use handle::Handle;
pub use module::Module;
use std::cell::{Cell, OnceCell, RefCell};
use windows_sys::Win32::Foundation::STILL_ACTIVE;
use windows_sys::Win32::System::Threading::*;

pub struct Process {
    handle: Handle,
    pub module: Module,
    arena: Cell<(usize, usize)>,
    spots: OnceCell<Vec<usize>>,
    image: OnceCell<Vec<u8>>,
    gates: RefCell<Vec<usize>>,
}

impl Process {
    pub fn attach(executable: &str, library: &str) -> Result<Self> {
        let id = module::process_id(executable)?;
        let module = module::find(id, library)?;
        let access = PROCESS_VM_READ
            | PROCESS_VM_WRITE
            | PROCESS_VM_OPERATION
            | PROCESS_QUERY_INFORMATION
            | PROCESS_QUERY_LIMITED_INFORMATION;
        let handle = Handle::new(unsafe { OpenProcess(access, 0, id) })?;
        Ok(Self {
            handle,
            module,
            arena: Cell::default(),
            spots: OnceCell::new(),
            image: OnceCell::new(),
            gates: RefCell::default(),
        })
    }

    pub fn forget_image(&mut self) {
        self.image.take();
    }

    pub fn is_alive(&self) -> bool {
        let mut code = 0;
        let done = unsafe { GetExitCodeProcess(self.handle.raw(), &mut code) };
        done != 0 && code == STILL_ACTIVE as u32
    }
}