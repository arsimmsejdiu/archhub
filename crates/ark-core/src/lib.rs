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
