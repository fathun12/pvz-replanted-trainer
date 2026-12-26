use super::Hook;
use super::catalog::Text;
use super::freeze::is_running;
use super::relocate::cell;
use crate::logic::error::{Error, Result};
use crate::logic::game::signatures as find;
use crate::logic::process::Process;
use crate::logic::scan::{self, Pattern};

pub const ZOMBIES: [(Text, i32); 19] = [
    (Text("Biasa", "Normal"), 0),
    (Text("Bendera", "Flag"), 1),
    (Text("Cone", "Conehead"), 2),
    (Text("Galah", "Pole Vaulter"), 3),
    (Text("Bucket", "Buckethead"), 4),
    (Text("Koran", "Newspaper"), 5),
    (Text("Pintu", "Screen Door"), 6),
    (Text("Football", "Football"), 7),
    (Text("Dancer", "Dancing"), 8),
    (Text("Zomboni", "Zomboni"), 12),
    (Text("Jack", "Jack-in-Box"), 15),
    (Text("Balon", "Balloon"), 16),
    (Text("Penggali", "Digger"), 17),
    (Text("Pogo", "Pogo"), 18),
    (Text("Tangga", "Ladder"), 21),
    (Text("Katapel", "Catapult"), 22),
    (Text("Gargantuar", "Gargantuar"), 23),
    (Text("Imp", "Imp"), 24),
    (Text("Giga Garg", "Giga Garg"), 32),
];

pub fn spawner_address(process: &Process) -> Result<usize> {
    let pattern = Pattern::parse(find::ZOMBIE_AT_CELL).ok_or(Error::Signature(0))?;
    Ok(process.module.base + scan::unique(&pattern, &process.image())?)
}

pub fn add_zombie(process: &Process, board: &Hook, mouse: &Hook, kind: i32) {
    if is_running(process, board.slot())
        && let Ok((x, y)) = mouse.point(process)
        && let Some((column, row)) = cell(process, board.slot(), x, y)
    {
        let _ = board.request_spawn(process, kind, column, row);
    }
}