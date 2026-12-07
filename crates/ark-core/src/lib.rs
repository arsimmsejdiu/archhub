//! ArchHub core: content-addressed storage.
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
}
