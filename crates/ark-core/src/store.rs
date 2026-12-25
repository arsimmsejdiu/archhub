//! An in-memory object store: content goes in, an `ObjectId` comes out.

use crate::ObjectId;
use std::collections::HashMap;

/// Why reading an object from a store failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Nothing is stored under this id.
    NotFound(ObjectId),
    /// The stored bytes hash to `found`, not to the `expected` id: they were damaged.
    Corrupt {
        /// The id that was asked for.
        expected: ObjectId,
        /// The hash of the bytes actually stored.
        found: ObjectId,
    },
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "object {id} not found"),
            Self::Corrupt { expected, found } => {
                write!(
                    f,
                    "object {expected} is corrupt: its content hashes to {found}"
                )
            }
        }
    }
}

impl std::error::Error for ReadError {}

/// What every object store can do, whether it keeps objects in memory or on disk.
///
/// Implementations must follow the contract checked by `check_store_contract`
/// in the tests: get returns exactly what put stored (I1), the same content gets
/// the same id, and every read is checked against its hash (I4).
pub trait ObjectStore {
    /// Stores `data` and returns its id. Storing the same bytes twice keeps one copy.
    fn put(&mut self, data: &[u8]) -> ObjectId;

    /// Returns a copy of the bytes stored under `id`, checked against their hash (I4).
    ///
    /// # Errors
    ///
    /// [`ReadError::NotFound`] if nothing is stored under `id`, and
    /// [`ReadError::Corrupt`] if the stored bytes no longer hash to `id`.
    fn get(&self, id: ObjectId) -> Result<Vec<u8>, ReadError>;
}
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
    /// Flips one bit of a stored object, to test that corruption is caught.
    #[cfg(test)]
    fn corrupt(&mut self, id: ObjectId) {
        if let Some(byte) = self.objects.get_mut(&id).and_then(|data| data.first_mut()) {
            *byte ^= 1;
        }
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

impl ObjectStore for MemStore {
    fn put(&mut self, data: &[u8]) -> ObjectId {
        let id = ObjectId::of(data);
        self.objects.entry(id).or_insert_with(|| data.to_vec());
        id
    }

    fn get(&self, id: ObjectId) -> Result<Vec<u8>, ReadError> {
        let Some(data) = self.objects.get(&id) else {
            return Err(ReadError::NotFound(id));
        };
        let found = ObjectId::of(data);
        if found != id {
            return Err(ReadError::Corrupt {
                expected: id,
                found,
            });
        }
        Ok(data.clone())
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    /// The rules every `ObjectStore` must follow. Call it once per store type.
    fn check_store_contract(store: &mut impl ObjectStore) {
        let id = store.put(b"wall");
        assert_eq!(
            store.get(id),
            Ok(b"wall".to_vec()),
            "get returns what put stored (I1)"
        );
        assert_eq!(store.put(b"wall"), id, "same content gets the same id");
        let missing = ObjectId::of(b"never stored");
        assert_eq!(store.get(missing), Err(ReadError::NotFound(missing)));
    }

    #[test]
    fn mem_store_follows_the_contract() {
        check_store_contract(&mut MemStore::new());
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
    fn missing_id_gives_not_found() {
        let store = MemStore::new();
        let id = ObjectId::of(b"never found");
        assert_eq!(store.get(id), Err(ReadError::NotFound(id)));
    }

    #[test]
    fn corrupted_object_is_rejected() {
        let mut store = MemStore::new();
        let id = store.put(b"window");
        store.corrupt(id);
        assert!(matches!(
            store.get(id),
            Err(ReadError::Corrupt { expected, .. }) if expected == id
        ));
    }
}
