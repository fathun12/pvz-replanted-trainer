use crate::logic::error::{Error, Result};
use crate::logic::game::signatures as find;
use crate::logic::process::Process;
use crate::logic::scan::{self, Pattern};

pub const FACTORS: [f32; 5] = [1.5, 2.0, 3.0, 4.0, 5.0];
pub const NORMAL: f32 = 1.0;

pub fn setter(process: &Process) -> Result<usize> {
    let pattern = Pattern::parse(find::TIME_SCALE).ok_or(Error::Signature(0))?;
    let image = process.image();
    pattern
        .find_all(&image)
        .find(|&index| {
            scan::rip_relative(&image, index + 24, 3, 7)
                .and_then(|name| image.get(name..))
                .is_some_and(|text| text.starts_with(find::TIME_SCALE_NAME))
        })
        .map(|index| process.module.base + index)
        .ok_or(Error::Signature(0))
}