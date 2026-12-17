//! ArchHub core: content-addressed storage.
pub mod store;

/// The ID of a stored object: the BLAKE3 hash of its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId([u8; 32]);
impl ObjectId {
    /// Hashes data and returns its ID.
    #[must_use]
    pub fn of(data: &[u8]) -> Self {
        Self(*blake3::hash(data).as_bytes())
    }
}

impl std::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// Why a string could not be parsed as an [`ObjectId`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseObjectIdError {
    /// The string was not exactly 64 characters long
    WrongLength(usize),
    /// The string contained a character that is not `0-9` or `a-f`.
    InvalidChar {
        /// Position of the bad character.
        index: usize,
        /// The bad character itself.
        found: char,
    },
}

impl std::fmt::Display for ParseObjectIdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongLength(len) => {
                write!(f, "object id must be 64 hex characters, got {len}")
            }
            Self::InvalidChar { index, found } => {
                write!(
                    f,
                    "invalid character {found:?} at position {index} in object id"
                )
            }
        }
    }
}

impl std::error::Error for ParseObjectIdError {}

impl std::str::FromStr for ObjectId {
    type Err = ParseObjectIdError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() != 64 {
            return Err(ParseObjectIdError::WrongLength(s.len()));
        }
        let mut bytes = [0u8; 32];
        for (index, found) in s.chars().enumerate() {
            let value = match found {
                '0'..='9' => found as u8 - b'0',
                'a'..='f' => found as u8 - b'a' + 10,
                _ => return Err(ParseObjectIdError::InvalidChar { index, found }),
            };
            if let Some(byte) = bytes.get_mut(index / 2) {
                if index % 2 == 0 {
                    *byte = value << 4;
                } else {
                    *byte |= value;
                }
            }
        }
        Ok(Self(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_is_64_lowercase_hex_chars() {
        let id = ObjectId::of(b"Hello");
        let text = id.to_string();
        assert_eq!(text.len(), 64);
        assert!(
            text.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn parse_roundtrips_display() {
        let id = ObjectId::of(b"hello");
        let text = id.to_string();
        assert_eq!(text.parse::<ObjectId>(), Ok(id));
    }

    #[test]
    fn parse_rejects_wrong_length() {
        assert_eq!(
            "abc".parse::<ObjectId>(),
            Err(ParseObjectIdError::WrongLength(3))
        );
    }

    #[test]
    fn parse_rejects_invalid_char() {
        // 64 characters, all valid except a 'z' at position 10.
        let text = format!("{}z{}", "0".repeat(10), "0".repeat(53));
        assert_eq!(
            text.parse::<ObjectId>(),
            Err(ParseObjectIdError::InvalidChar {
                index: 10,
                found: 'z'
            })
        );
    }

    #[test]
    fn parse_rejects_uppercase() {
        let upper = ObjectId::of(b"hello").to_string().to_uppercase();
        assert!(matches!(
            upper.parse::<ObjectId>(),
            Err(ParseObjectIdError::InvalidChar { .. })
        ));
    }

    use proptest::prelude::*;

    proptest! {
        #[test]
        fn parse_roundtrips_any_id(bytes: [u8; 32]) {
            let id = ObjectId(bytes);
            prop_assert_eq!(id.to_string().parse::<ObjectId>(), Ok(id));
        }

        #[test]
        fn parse_never_panics(s in ".*") {
            let _ = s.parse::<ObjectId>();
        }
    }
}
