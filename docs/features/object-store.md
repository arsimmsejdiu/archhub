# Object store

## What
Keeps content by its BLAKE3 id: bytes go in, an `ObjectId` comes out, the same
id gives the same bytes back. Every read is checked against its hash (I4), and
writes survive a crash at any moment (I3). Same content is stored once.

## How to reach it
Not reachable by users yet. In code, through the `ObjectStore` trait:
`store.put(&bytes)?` gives an `ObjectId`; `store.get(id)?` gives the bytes back.
`ark save` and `ark restore` will use it once the CLI exists.

## Code
- `crates/ark-core/src/store.rs`
  - `ObjectStore`: the trait (`put`, `get`); every store must follow it.
  - `StoreError`: `NotFound`, `Corrupt { expected, found }`, `Io`.
  - `check_hash`: the I4 check, shared by every store.
  - `MemStore`: a `HashMap` in memory, for tests.
  - `FileStore`: one file per object in `root/ab/cdef…` (first two hex characters
    are the folder). `put` writes through `write_temp` + `fs::rename` + `sync_folder`.
- Tests are in the same file, `mod tests`. `check_store_contract` and `check_roundtrip`
  run the same rules against every store type.

## How to verify
- `cargo test -p ark-core store` runs all store tests (17 tests in ark-core in total).
- `cargo test -p ark-core roundtrips` runs only the I1 property tests.
- Break I4: in `FileStore::get`, comment out `check_hash(id, &data)?;` and only
  `file_store_rejects_a_damaged_file` fails.
- Break I3: in `write_temp`, make the temp path the real path
  (`let tmp = path.to_path_buf();`) and `crash_before_rename_leaves_no_object`
  fails with `Corrupt` instead of `NotFound`. That is the bug a direct `fs::write` had.
- Break unique temp names: change `.create_new(true)` to `.create(true).truncate(true)`
  and `temp_files_never_overwrite_each_other` fails.
- Break I1 for big inputs only: after the `rename` in `put`, add
  `if data.len() > 100 { fs::write(&path, &data[..100])?; }`. The contract test (4 bytes)
  still passes; `file_store_roundtrips_any_bytes` fails and prints a `minimal failing input`.

## Gotchas
- **Never write to the real path directly.** A crash leaves a half file under the
  real name; reads reject it, but `put` sees the file exists and never rewrites it,
  so the object stays broken for good. Always temp file → fsync → rename.
- **fsync the file before the rename.** Without it the OS may save the rename before
  the data, and the real name ends up full of zeros.
- **fsync the folder after the rename** so `Ok` really means saved. Skipping it does not
  break I3 (a lost rename is the old state), but `put` would claim a save it can lose.
- Folder fsync runs on Unix only (`cfg!(unix)`); Windows cannot open a folder as a file.
- When `put` creates a new `ab/` folder, the root folder is not fsynced, so a crash can
  lose the new folder entry. Again the old state, so I3 holds; fix with the durability pass.
- **Leftover `*.tmpN` files.** A crash between write and rename leaves them. Nothing reads
  them, and they cannot be mistaken for objects (object names have no dot). They only cost
  disk space. Do not delete them in `open`: another process may be writing that file right
  now. Its rename would fail and its save would return an error. Cleanup belongs in a later
  `verify-store` / gc pass run by `ark-agent` while it holds the store lock.
- A `put` can now fail (`StoreError::Io`), for example on a full disk. Callers must handle it.
- **The disk roundtrip test runs 32 cases, not 256**: every put does two fsyncs (about
  7.5 s for 256 cases on macOS). `ProptestConfig::with_cases(32)` also ignores the
  `PROPTEST_CASES` environment variable, so a deeper nightly run needs the case count read
  from the environment first. The memory test uses the default and does follow it.
- If a property test fails, proptest writes the case to `crates/ark-core/proptest-regressions/`.
  Commit that file only when it records a real bug, not a break-it experiment.

## Invariants
- **I3** crash leaves old or new state: temp file + `sync_all` + atomic `rename` in
  `FileStore::put`; tests `crash_before_rename_leaves_no_object`,
  `temp_files_never_overwrite_each_other`. A real kill-the-process test comes with `archctl crash`.
- **I4** every read checked: `check_hash` in `MemStore::get` and `FileStore::get`;
  tests `corrupted_object_is_rejected`, `file_store_rejects_a_damaged_file`.
- **I1** byte-identical restore, at the object level: `check_roundtrip` puts 1–9 random
  values of 0–1023 bytes, then checks every `get` returns the same bytes under
  `ObjectId::of(value)`; tests `mem_store_roundtrips_any_bytes`, `file_store_roundtrips_any_bytes`.
  Whole-file restore gets its own test when `ark restore` exists.
