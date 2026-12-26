use crate::logic::cheats::Lang;
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::*;
use windows_sys::core::PCWSTR;
use windows_sys::w;

const KEY: PCWSTR = w!("Software\\PvzReplantedTrainer");
const VALUE: PCWSTR = w!("Language");

pub fn load() -> Lang {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            VALUE,
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &mut size,
        );
    }
    if value == 1 { Lang::En } else { Lang::Id }
}

pub fn save(lang: Lang) {
    let value = u32::from(lang == Lang::En);
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            VALUE,
            REG_DWORD,
            (&raw const value).cast(),
            size_of::<u32>() as u32,
        );
    }
}