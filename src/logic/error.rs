use std::io;

#[derive(Debug)]
pub enum Error {
    ProcessNotFound,
    ModuleNotFound,
    Signature(usize),
    Range,
    Patch,
    Cave,
    Os(io::Error),
}

impl Error {
    pub fn last_os() -> Self {
        Self::Os(io::Error::last_os_error())
    }
}

pub type Result<T> = std::result::Result<T, Error>;