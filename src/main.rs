#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logic;
mod ui;

const _: () = assert!(usize::BITS == 64, "trainer wajib dibuild 64-bit");

fn main() {
    ui::run();
}