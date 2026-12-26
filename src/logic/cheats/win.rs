use crate::logic::error::{Error, Result};
use crate::logic::game::signatures as find;
use crate::logic::process::Process;
use crate::logic::scan::{self, Pattern};

pub fn fade_out(process: &Process) -> Result<usize> {
    let signature = format!(
        "{} {}{}",
        find::FADE_HEAD,
        "?? ".repeat(find::FADE_GAP),
        find::FADE_TAIL
    );
    let pattern = Pattern::parse(&signature).ok_or(Error::Signature(0))?;
    Ok(process.module.base + scan::unique(&pattern, &process.image())?)
}