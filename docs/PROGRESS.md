# Progress

Where the project is. Update it at the end of every step, in the same commit.
Newest status first; done items keep their commit so you can `git show` them.

## Now

- **Phase 0** (months 1–2): Rust core and CLI. Foundations and object store done; CLI in progress.
- **Current step:** 8, the `ark` CLI. Done: 8a clap and `ark init`.
- **Next step:** 8b, `ark put <file>`: store a file, print its `ObjectId`.
- **Then (agreed order):** 8c `ark cat <id>`; 9 chunking (FastCDC) and blobs; 10 trees,
  versions and refs; 11 `ark save`/`log`/`restore`; 12 benchmark on a real 500 MB Revit file.

## Learning path

| Step | What                                                                         | Status                              | Commits                                              |
|------|------------------------------------------------------------------------------|-------------------------------------|------------------------------------------------------|
| 1    | Strict workspace lints                                                       | done                                | `1022652`                                            |
| 2    | `ObjectId`: BLAKE3 newtype, hex Display/FromStr, typed error                 | done                                | `5dc4e8c`..`e4aee78`                                 |
| 3    | Property tests with proptest                                                 | done                                | `aedd1af`                                            |
| 4    | `cargo xtask ci` + `ark-core` dependency rules                               | done                                | `55d55f2`, `0afd1f2`                                 |
| 5    | xtask subtasks, GitHub Actions matrix, cargo-deny, nightly CI                | done                                | `bb6dbfb`..`576ea13`                                 |
| 6    | `docs/`: LESSONS, INVARIANTS, DECISIONS, ARCHITECTURE, PROGRESS, features    | done                                | `533f600`, `b04bd44`, `88c4db8`                      |  
| 7    | Object store: write/read by `ObjectId`, verify on read (I4), crash-safe (I3) | done                                | `6b61ba5`..`96f5d1b`, this one                       |
| 8    | `ark` CLI with clap: `init`, `put`, `cat`                                    | in progress (8a done, 8b next)      | this one                                             |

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

3 of 8: I1 at the object level (whole-file restore when `ark restore` exists), I3 (crash-safe
writes; a kill-the-process test comes with `archctl crash`) and I4 (memory and disk stores).
