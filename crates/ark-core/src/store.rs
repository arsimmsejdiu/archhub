//! An in-memory object store: content goes in, an `ObjectId` comes out.

use crate::ObjectId;
use std::collections::HashMap;

/// Keeps objects in memory, keyed by the hash of their content.
///
/// Append-only: there is no way to change or remove an object (I2).
#[derive(Debug, Default)]
pub struct MemStore {
    objects: HashMap<ObjectId, Vec<u8>>,
}

impl MemStore {
    /// Creates an empty store
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `data` and returns its id. Storing the same bytes twice keeps one copy.
    pub fn put(&mut self, data: &[u8]) -> ObjectId {
        let id = ObjectId::of(data);
        self.objects.entry(id).or_insert_with(|| data.to_vec());
        id
    }

    /// Returns the bytes stored under `id`, or `None` if there are none.
    #[must_use]
    pub fn get(&self, id: ObjectId) -> Option<&[u8]> {
        self.objects.get(&id).map(Vec::as_slice)
    }

    /// Returns how many distinct objects the store holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// Returns `true` if the store holds no objects.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn get_returns_what_put_stored() {
        let mut store = MemStore::new();
        let id = store.put(b"wall");
        assert_eq!(store.get(id), Some(&b"wall"[..]));
    }

    #[test]
    fn same_content_is_saved_once() {
        let mut store = MemStore::new();
        let first = store.put(b"door");
        let second = store.put(b"door");
        assert_eq!(first, second);
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn missing_id_gives_none() {
        let store = MemStore::new();
        assert_eq!(store.get(ObjectId::of(b"never stored")), None);
    }
}
