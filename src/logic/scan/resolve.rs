pub fn rip_relative(code: &[u8], at: usize, displacement: usize, length: usize) -> Option<usize> {
    let start = at.checked_add(displacement)?;
    let bytes = code.get(start..start.checked_add(4)?)?;
    let relative = i32::from_le_bytes(bytes.try_into().ok()?);
    at.checked_add(length)?.checked_add_signed(relative as isize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_forward_and_backward() {
        assert_eq!(rip_relative(&[0x48, 0x8B, 0x05, 0x10, 0, 0, 0], 0, 3, 7), Some(0x17));
        let code = [0, 0, 0, 0, 0, 0, 0, 0, 0xE8, 0xF8, 0xFF, 0xFF, 0xFF];
        assert_eq!(rip_relative(&code, 8, 1, 5), Some(5));
    }
}