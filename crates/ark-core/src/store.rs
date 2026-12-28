//! An in-memory object store: content goes in, an `ObjectId` comes out.

use crate::ObjectId;
use std::collections::HashMap;

/// Why reading an object from a store failed.
#[derive(Debug)]
pub enum StoreError {
    /// Nothing is stored under this id.
    NotFound(ObjectId),
    /// The stored bytes hash to `found`, not to the `expected` id: they were damaged.
    Corrupt {
        /// The id that was asked for.
        expected: ObjectId,
        /// The hash of the bytes actually stored.
        found: ObjectId,
    },
    /// The operating system refused: disk full, no permission, file vanished.
    Io(std::io::Error),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "object {id} not found"),
            Self::Corrupt { expected, found } => {
                write!(
                    f,
                    "object {expected} is corrupt: its content hashes to {found}"
                )
            }
            Self::Io(err) => write!(f, "storage I/O failed: {err}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// What every object store can do, whether it keeps objects in memory or on disk.
///
/// Implementations must follow the contract checked by `check_store_contract`
/// in the tests: get returns exactly what put stored (I1), the same content gets
/// the same id, and every read is checked against its hash (I4).
pub trait ObjectStore {
    /// Stores `data` and returns its id. Storing the same bytes twice keeps one copy.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if the object could not be written.
    fn put(&mut self, data: &[u8]) -> Result<ObjectId, StoreError>;

    /// Returns a copy of the bytes stored under `id`, checked against their hash (I4).
    ///
    /// # Errors
    ///
    /// [`StoreError::NotFound`] if nothing is stored under `id`, and
    /// [`StoreError::Corrupt`] if the stored bytes no longer hash to `id`.
    /// [`StoreError::Io`] if they could not be read.
    fn get(&self, id: ObjectId) -> Result<Vec<u8>, StoreError>;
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
    fn put(&mut self, data: &[u8]) -> Result<ObjectId, StoreError> {
        let id = ObjectId::of(data);
        self.objects.entry(id).or_insert_with(|| data.to_vec());
        Ok(id)
    }

    fn get(&self, id: ObjectId) -> Result<Vec<u8>, StoreError> {
        let Some(data) = self.objects.get(&id) else {
            return Err(StoreError::NotFound(id));
        };
        let found = ObjectId::of(data);
        if found != id {
            return Err(StoreError::Corrupt {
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
        let id = store.put(b"wall").expect("put");
        assert_eq!(
            store.get(id).expect("get"),
            b"wall",
            "get returns what put stored (I1)"
        );
        assert_eq!(
            store.put(b"wall").expect("put again"),
            id,
            "same content gets the same id"
        );
        let missing = ObjectId::of(b"never stored");
        assert!(matches!(
            store.get(missing),
            Err(StoreError::NotFound(id)) if id == missing
        ));
    }

    #[test]
    fn mem_store_follows_the_contract() {
        check_store_contract(&mut MemStore::new());
    }

    #[test]
    fn same_content_is_saved_once() {
        let mut store = MemStore::new();
        store.put(b"door").expect("put");
        store.put(b"door").expect("put again");
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn corrupted_object_is_rejected() {
        let mut store = MemStore::new();
        let id = store.put(b"window").expect("put");
        store.corrupt(id);
        assert!(matches!(
            store.get(id),
            Err(StoreError::Corrupt { expected, .. }) if expected == id
        ));
    }
}
