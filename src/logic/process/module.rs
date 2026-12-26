use super::handle::Handle;
use crate::logic::error::{Error, Result};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::core::BOOL;

#[derive(Clone, Copy)]
pub struct Module {
    pub base: usize,
    pub size: usize,
}

type Step<E> = unsafe extern "system" fn(HANDLE, *mut E) -> BOOL;

fn matches(wide: &[u16], name: &str) -> bool {
    let end = wide.iter().position(|&unit| unit == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end]).eq_ignore_ascii_case(name)
}

fn walk<E, T>(
    snapshot: &Handle,
    mut entry: E,
    first: Step<E>,
    next: Step<E>,
    pick: impl Fn(&E) -> Option<T>,
) -> Option<T> {
    let mut more = unsafe { first(snapshot.raw(), &mut entry) };
    while more != 0 {
        if let Some(found) = pick(&entry) {
            return Some(found);
        }
        more = unsafe { next(snapshot.raw(), &mut entry) };
    }
    None
}

pub fn process_id(name: &str) -> Result<u32> {
    let snapshot = Handle::new(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) })?;
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    walk(&snapshot, entry, Process32FirstW, Process32NextW, |item| {
        matches(&item.szExeFile, name).then_some(item.th32ProcessID)
    })
    .ok_or(Error::ProcessNotFound)
}

pub fn find(id: u32, name: &str) -> Result<Module> {
    let flags = TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32;
    let snapshot = Handle::new(unsafe { CreateToolhelp32Snapshot(flags, id) })?;
    let mut entry: MODULEENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<MODULEENTRY32W>() as u32;
    walk(&snapshot, entry, Module32FirstW, Module32NextW, |item| {
        matches(&item.szModule, name).then(|| Module {
            base: item.modBaseAddr as usize,
            size: item.modBaseSize as usize,
        })
    })
    .ok_or(Error::ModuleNotFound)
}