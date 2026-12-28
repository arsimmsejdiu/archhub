# Invariants

Rules ArchHub must never break. Every change to storage, sync or locks
is checked against this list. "Enforced by" must name a test, type or check.

| Id | Invariant                                                                       | Enforced by                                                                         |
|----|---------------------------------------------------------------------------------|-------------------------------------------------------------------------------------|
| I1 | Restore gives byte-identical files.                                             | not yet (step 7: roundtrip test)                                                    |
| I2 | History is append-only; only an explicit admin purge deletes.                   | not yet                                                                             |
| I3 | A crash at any moment leaves the store valid (old or new state, never mixed).   | not yet (crash tests)                                                               |
| I4 | Every object read is checked against its hash.                                  | `MemStore::get` and `FileStore::get` via `check_hash`; tests `store::tests::corrupted_object_is_rejected` `store::tests::file_store_rejects_a_damaged_file` |
| I5 | Restore creates a new version and never removes history.                        | not yet                                                                             |
| I6 | At most one holder per file lock.                                               | not yet (server)                                                                    |
| I7 | Sync never loses a version; conflicts become options, not overwrites.           | not yet (sync-sim)                                                                  |
| I8 | Milestones cannot be moved or deleted without admin rights; changes are logged. | not yet                                                                             |
