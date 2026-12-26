use super::Hook;
use super::freeze::is_running;
use super::relocate::cell;
use crate::logic::error::{Error, Result};
use crate::logic::game::signatures as find;
use crate::logic::process::Process;
use crate::logic::scan::{self, Pattern};

pub const ZOMBIES: [(&str, i32); 19] = [
    ("Biasa", 0),
    ("Bendera", 1),
    ("Cone", 2),
    ("Galah", 3),
    ("Bucket", 4),
    ("Koran", 5),
    ("Pintu", 6),
    ("Football", 7),
    ("Dancer", 8),
    ("Zomboni", 12),
    ("Jack", 15),
    ("Balon", 16),
    ("Penggali", 17),
    ("Pogo", 18),
    ("Tangga", 21),
    ("Katapel", 22),
    ("Gargantuar", 23),
    ("Imp", 24),
    ("Giga Garg", 32),
];

pub fn spawner_address(process: &Process) -> Result<usize> {
    let pattern = Pattern::parse(find::ZOMBIE_AT_CELL).ok_or(Error::Signature(0))?;
    Ok(process.module.base + scan::unique(&pattern, &process.image())?)
}

pub fn add_zombie(process: &Process, board: &Hook, mouse: &Hook, kind: i32) {
    if is_running(process, board.slot())
        && let Ok((x, y)) = mouse.point(process)
        && let Some((column, row)) = cell(x, y)
    {
        let _ = board.request_spawn(process, kind, column, row);
    }
}