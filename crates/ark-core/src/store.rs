//! Object stores: content goes in, an `ObjectId` comes out.
//!
//! [`MemStore`] keeps objects in memory (for tests); [`FileStore`] keeps them on disk.
use crate::ObjectId;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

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

impl From<io::Error> for StoreError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Checks that `data` really is the object `id` (I4). Every store calls this on read.
fn check_hash(id: ObjectId, data: &[u8]) -> Result<(), StoreError> {
    let found = ObjectId::of(data);
    if found == id {
        Ok(())
    } else {
        Err(StoreError::Corrupt {
            expected: id,
            found,
        })
    }
}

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
        check_hash(id, data)?;
        Ok(data.clone())
    }
}

/// Keeps each object as a file named after its id, under a root folder.
///
/// An id `ab12…` is stored at `root/ab/12…`: the first two hex characters pick a
/// subfolder, so no single folder ends up with millions of files.
#[derive(Debug)]
pub struct FileStore {
    root: PathBuf,
}

impl FileStore {
    /// Opens the store in `root`, creating the folder if it does not exist.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if the folder cannot be created.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, StoreError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    /// Where the object `id` lives on disk.
    fn path_of(&self, id: ObjectId) -> PathBuf {
        let hex = id.to_string();
        self.root.join(&hex[..2]).join(&hex[2..])
    }

    /// Writes `data` to a new temporary file next to `path` and flushes it to disk.
    ///
    /// Temp names end in `.tmpN`; object names never contain a dot, so a crash
    /// can leave junk behind but never a half-written object.
    fn write_temp(path: &Path, data: &[u8]) -> Result<PathBuf, StoreError> {
        for n in 0..1000 {
            let tmp = path.with_extension(format!("tmp{n}"));
            match OpenOptions::new().write(true).create_new(true).open(&tmp) {
                Ok(mut file) => {
                    file.write_all(data)?;
                    file.sync_all()?;
                    return Ok(tmp);
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(err.into()),
            }
        }
        Err(io::Error::from(io::ErrorKind::AlreadyExists).into())
    }
}

/// Makes a rename inside `folder` survive power loss. Unix only: Windows cannot open folders.
fn sync_folder(folder: &Path) -> Result<(), StoreError> {
    if cfg!(unix) {
        File::open(folder)?.sync_all()?;
    }
    Ok(())
}

impl ObjectStore for FileStore {
    fn put(&mut self, data: &[u8]) -> Result<ObjectId, StoreError> {
        let id = ObjectId::of(data);
        let path = self.path_of(id);
        if path.exists() {
            return Ok(id);
        }
        let folder = path.parent().unwrap_or(&self.root);
        fs::create_dir_all(folder)?;
        let tmp = Self::write_temp(&path, data)?;
        fs::rename(&tmp, &path)?;
        sync_folder(folder)?;
        Ok(id)
    }

    fn get(&self, id: ObjectId) -> Result<Vec<u8>, StoreError> {
        let data = match fs::read(self.path_of(id)) {
            Ok(data) => data,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Err(StoreError::NotFound(id));
            }
            Err(err) => return Err(StoreError::Io(err)),
        };
        check_hash(id, &data)?;
        Ok(data)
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

    #[test]
    fn file_store_follows_the_contract() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut store = FileStore::open(dir.path()).expect("open");
        check_store_contract(&mut store);
    }
    #[test]
    fn file_store_keeps_objects_after_reopening() {
        let dir = tempfile::tempdir().expect("temp dir");
        let id = {
            let mut store = FileStore::open(dir.path()).expect("open");
            store.put(b"stair").expect("put")
        };
        let store = FileStore::open(dir.path()).expect("reopen");
        assert_eq!(store.get(id).expect("get"), b"stair");
    }

    #[test]
    fn file_store_rejects_a_damaged_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut store = FileStore::open(dir.path()).expect("open");
        let id = store.put(b"roof").expect("put");
        fs::write(store.path_of(id), b"r00f").expect("damage the file");
        assert!(matches!(
            store.get(id),
            Err(StoreError::Corrupt { expected, .. }) if expected == id
        ));
    }

    #[test]
    fn crash_before_rename_leaves_no_object() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut store = FileStore::open(dir.path()).expect("open");
        let id = ObjectId::of(b"beam");
        let path = store.path_of(id);
        fs::create_dir_all(path.parent().expect("folder")).expect("create folder");
        FileStore::write_temp(&path, b"be").expect("half a temp file"); // power fails here
        assert!(matches!(store.get(id), Err(StoreError::NotFound(missing)) if missing == id));
        assert_eq!(store.put(b"beam").expect("put after crash"), id);
        assert_eq!(store.get(id).expect("get"), b"beam");
    }

    #[test]
    fn temp_files_never_overwrite_each_other() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("object");
        let first = FileStore::write_temp(&path, b"first").expect("first temp");
        let second = FileStore::write_temp(&path, b"second").expect("second temp");
        assert_ne!(first, second);
        assert_eq!(fs::read(&first).expect("read first"), b"first");
    }

    /// I1 for any store: every value put in comes back byte for byte, under its own id.
    fn check_roundtrip(store: &mut impl ObjectStore, values: &[Vec<u8>]) {
        let ids: Vec<ObjectId> = values
            .iter()
            .map(|value| store.put(value).expect("put"))
            .collect();
        for (id, value) in ids.iter().zip(values) {
            assert_eq!(*id, ObjectId::of(value));
            assert_eq!(&store.get(*id).expect("get"), value);
        }
    }

    use proptest::collection::vec;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn mem_store_roundtrips_any_bytes(values in vec(vec(any::<u8>(), 0..1024), 1..10)) {
            check_roundtrip(&mut MemStore::new(), &values);
        }
    }

    proptest! {
        // Every put is two fsyncs, and they are slow: fewer cases keep `cargo test` fast.
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn file_store_roundtrips_any_bytes(values in vec(vec(any::<u8>(), 0..1024), 1..10)) {
            let dir = tempfile::tempdir().expect("temp dir");
            let mut store = FileStore::open(dir.path()).expect("open");
            check_roundtrip(&mut store, &values);
        }
    }
}
