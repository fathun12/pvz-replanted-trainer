mod pattern;
mod resolve;

use super::error::{Error, Result};
pub use pattern::Pattern;
pub use resolve::rip_relative;

pub fn unique(pattern: &Pattern, data: &[u8]) -> Result<usize> {
    let mut found = pattern.find_all(data);
    match (found.next(), found.next()) {
        (Some(index), None) => Ok(index),
        (None, _) => Err(Error::Signature(0)),
        _ => Err(Error::Signature(2 + found.count())),
    }
}