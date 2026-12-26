pub struct Pattern(Vec<Option<u8>>);

impl Pattern {
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text
            .split_whitespace()
            .map(|token| match token {
                "??" => Some(None),
                _ => u8::from_str_radix(token, 16).ok().map(Some),
            })
            .collect::<Option<Vec<_>>>()?;
        (!bytes.is_empty()).then_some(Self(bytes))
    }

    pub fn find_all<'a>(&'a self, data: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
        data.windows(self.0.len())
            .enumerate()
            .filter(|(_, window)| {
                self.0
                    .iter()
                    .zip(*window)
                    .all(|(expected, actual)| expected.is_none_or(|byte| byte == *actual))
            })
            .map(|(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_wildcard_matches() {
        let pattern = Pattern::parse("48 ?? 05").unwrap();
        let data = [0, 0x48, 0x8B, 0x05, 0x48, 0x89, 0x05];
        assert_eq!(pattern.find_all(&data).collect::<Vec<_>>(), [1, 4]);
    }

    #[test]
    fn rejects_invalid_text() {
        assert!(Pattern::parse("").is_none());
        assert!(Pattern::parse("48 GG").is_none());
    }
}