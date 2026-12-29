# Progress

Where the project is. Update it at the end of every step, in the same commit.
Newest status first; done items keep their commit so you can `git show` them.

## Now

- **Phase 0** (months 1–2): Rust core and CLI. Foundations done; object store in progress.
- **Current step:** 7, object store. Done: 7a in-memory store, 7b verify on read (I4), 7c `ObjectStore` trait, 7d1 `StoreError` with `Io`, 7d2 `FileStore` (objects on disk), 7e crash-safe writes (I3).
- **Next step:** 7f, roundtrip property test for every store (I1); that finishes step 7.

## Learning path

| Step | What                                                                         | Status                              | Commits                                              |
|------|------------------------------------------------------------------------------|-------------------------------------|------------------------------------------------------|
| 1    | Strict workspace lints                                                       | done                                | `1022652`                                            |
| 2    | `ObjectId`: BLAKE3 newtype, hex Display/FromStr, typed error                 | done                                | `5dc4e8c`..`e4aee78`                                 |
| 3    | Property tests with proptest                                                 | done                                | `aedd1af`                                            |
| 4    | `cargo xtask ci` + `ark-core` dependency rules                               | done                                | `55d55f2`, `0afd1f2`                                 |
| 5    | xtask subtasks, GitHub Actions matrix, cargo-deny, nightly CI                | done                                | `bb6dbfb`..`576ea13`                                 |
| 6    | `docs/`: LESSONS, INVARIANTS, DECISIONS, ARCHITECTURE, PROGRESS, features    | done                                | `533f600`, `b04bd44`, `88c4db8`                      |  
| 7    | Object store: write/read by `ObjectId`, verify on read (I4), crash-safe (I3) | in progress (7a–7e done, 7f next)   | `6b61ba5`..`432aeb2`, this one                       |

## Roadmap

| Phase | Months | Goal                                                                        | Status      |
|-------|--------|-----------------------------------------------------------------------------|-------------|
| 0     | 1–2    | Core and CLI (init, save, log, restore); benchmark a real 500 MB Revit file | in progress |
| 1     | 3–5    | Agent, API, Revit plugin, sync and locks; pilot at Kolektiva/LDA            |             |
| 2     | 6–9    | Options/adopt, milestones, thumbnails, desktop app, basic web hub           |             |
| 3     | 10–14  | Model index, compare, element restore, reviews, viewer access, paid plans   |             |
| 4     | 15–24  | ArchHub AI, RFIs, field markups, as-built, SSO, self-hosting                |             |
| 5     | later  | More apps (3ds Max, Rhino, AutoCAD, ArchiCAD), IFC compare                  |             |

## Invariants enforced

2 of 8: I3 (crash-safe writes; a kill-the-process test comes with `archctl crash`) and I4
(memory and disk stores). Step 7 still targets I1.
