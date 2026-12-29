---
name: archhub-context
description: Full background on ArchHub (vision, decisions, architecture, business plan, software-factory rules, learning plan). Read at the start of every session and before any design, architecture, planning or "what did we decide" question.
---

# ArchHub: project context

Summary of the planning conversation (Nov–Dec 2026) between Arsim and Claude.
Source documents: "ArchHub Plan v0.2" (Word) and "ArchHub Software Factory v0.3" (PDF).

## People and origin
- **Arsim Sejdiu** – founder and developer. Frontend background, learning Rust. Builds ArchHub with Claude.
- **Qendrim** – Arsim's brother, co-founder and architecture expert. Works at Kolektiva, an architecture production office in Kosovo that produces Revit work for Layton Davis Architects (LDA), Salt Lake City. Expert in Revit/BIM, visualisation and IBC code compliance.
- The idea came from the file problems Kolektiva has daily: overwritten models, "Final_v3_REAL.rvt", options drifting, no history, large files sent across time zones.
- Kolektiva + LDA are the first pilot customers.

## How we work (most important)
- **Arsim wants to learn and write the code himself.** Explain the why, let him type, then review like a senior engineer. Do not write large changes unless he asks.
- One concept per step, small commits, `cargo test` green at the end of each step.
- Keep answers short; skip long narration.

## Product vision
Three layers, like Git / GitHub:
- **Arch** – the open-source Rust core (storage, versions, restore, sync). CLI command: **`ark`** (`arch` is already a Unix command).
- **ArchHub** – the paid platform: plugins, desktop app, web hub; sync, locks, options, milestones, compare, builder and client access.
- **ArchHub AI** – reviews every version like CodeRabbit for buildings: change summaries, code checks (egress, corridor widths, fire ratings), coordination checks (deleted elements still tagged). Deterministic rules decide; the LLM only summarises and explains.

Git → ArchHub: repository → project, commit → version, branch → option, pull request → review, tag → milestone, merge → adopt, cherry-pick → pick element, revert → restore, blame → who changed, diff → compare, issues → RFIs/comments.

Key ideas:
- A version is a snapshot of the **whole project** (models, links, CAD, families, sheets, renders), so links stay consistent.
- History is append-only; a restore creates a new version (restores can be undone).
- Restore at three levels: project, file, **single element** (standout feature).
- Revit files cannot be merged line by line: adopt a whole option, pick elements, or lock to avoid conflicts. Automatic merge is later research.
- Plugin-first: architects never need a terminal. Auto-snapshot on save and Sync with Central.
- Builders and clients are **free viewers**: always the current issued set, change notices ("14 changes on Level 2 since your last download"), RFIs, field markups, as-built branch later.

## Architecture (decided)
- **Rust** for everything that stores, hashes, syncs or must never lose data. **C#** for Revit/Rhino/AutoCAD plugins. **Python** for 3ds Max and the AI review (IfcOpenShell). **TypeScript/React** UI shared by the Tauri desktop app and the web hub.
- Plugins are thin and talk to a local Rust background service (**ark-agent**) over localhost HTTP/JSON with a per-user token. FFI only for small in-process jobs if ever needed.
- Planned crates: `ark-core` (chunking, hashing, objects, versions, restore; must stay sync and offline), `ark-store`, `ark-proto`, `ark-index` (model index), `ark-agent`, `ark-cli`, `archhub-api` (axum, PostgreSQL via sqlx, S3 storage), `archhub-workers`. Plus `ui/`, `desktop/` (Tauri), `web/`, `plugins/revit/`, `services/ai-review/`, `docs/`, `testdata/`.
- Data model (content-addressed, BLAKE3): Chunk (1–4 MB, FastCDC, zstd) → Blob (file) → Tree (folder; root = project) → Version (tree, parents, author, message, auto/manual, thumbnails, model-index hash) → Ref (main, option/x) / Milestone (protected) / Lock (server).
- **Model index**: per version, per model: element id, category, key parameters, geometry hash, exported by the plugin. Powers element history, compare, element restore, builder notices and AI review without parsing the closed Revit format.
- On disk: `project/.arch/` with objects, refs, options, milestones, `index.redb`, `config.toml`, `archignore`.
- Libraries: fastcdc, blake3, zstd, redb, tokio, axum, reqwest, clap, notify, sqlx, Tauri.

## Software factory rules (from Lauren Tan's pstack, adapted)
- **Trust before parallel**: one agent doing good unsupervised work before many agents.
- **Trust ladder**: fix every mistake at the highest layer: (1) architecture makes it impossible (append-only store, typed ids, no unsafe), (2) static checks make it fail (clippy pedantic, no unwrap in core, cargo-deny, dependency rules), (3) rules/skills, (4) human review, (5) verification.
- **A correction left only in chat will recur**: turn it into a type, lint, test or doc, and log it in `docs/LESSONS.md`.
- **Build the lever**: `archctl`, an agent-friendly dev CLI (env, fixture, roundtrip, crash, verify-store, sync-sim, lock-race, bench, api, ui shot/flow, report). JSON output, --dry-run, rich --help.
- **Feature map**: `docs/features/*.md`, one per feature: what, how to reach it, code, how to verify, gotchas, invariants.
- **Agent loop**: write → checks (cheapest first) → read the failure, find the cause → fix → repeat. Never weaken a test. Stop after 5 rounds on the same failure and write up. A separate reviewer agent re-verifies.
- **Gates**: feature branch → **Lead gate 1 (Arsim reviews evidence, then code)** → staging (nightly crash/fuzz/sync tests, Qendrim tests on a real project) → **Lead gate 2 (Arsim approves release)** → main. Storage format, sync/locks, migrations, security and billing never auto-merge.
- **Quality bar ("no slop")**: strict types in Rust/TS/C#; lint warnings as errors; coverage floors (core 90%); mutation testing; property tests, fuzzing, crash tests; Playwright end-to-end; performance budgets (>5% slower blocks); design system with tokens, visual regression and zero accessibility violations; security scanning; specialist reviewer agents (correctness, Rust/types, performance, security, design/UX, test quality).
- Revit cannot run in cloud agents: thin plugin with Revit-free logic, a fake Revit adapter for tests, smoke runs on a real Windows machine, weekly check by Qendrim.

### Data-safety invariants
- I1 Restore gives byte-identical files.
- I2 History is append-only (only an explicit admin purge deletes).
- I3 A crash at any moment leaves the store valid (old or new state, never mixed).
- I4 Every object read is checked against its hash.
- I5 Restore creates a new version and never removes history.
- I6 At most one holder per file lock.
- I7 Sync never loses a version; conflicts become options, not overwrites.
- I8 Milestones cannot be moved or deleted without admin rights, and changes are logged.

## Business (proposed, not final)
- Pricing: Free (solo, local); **Team $30/editor/month**; Business $45 (incl. AI); AI add-on $15; self-hosted from $10k/year; builder seat later $15. Only editors pay; viewers are free (growth loop).
- Founding offer: first 20 firms $20/editor/month, locked for 2 years.
- Model like GitHub: free core, paid collaboration, AI on top.
- Targets in order: production offices working for foreign firms → small/mid Revit firms (5–50) → viz studios → larger firms → builders.
- Competitors: Autodesk Docs (~$500/user/year, file history only), Speckle (versions exported data), BricsCAD version control (BricsCAD only), Unity Version Control (games), Git LFS, Mudstack (shut down Sept 2026).
- Validation before building beyond the MVP: Qendrim asks 10–20 firms; target 5 paid founding commitments before month 6.
- Year-1 budget estimate €5.5k–13.7k (Arsim + Claude; no hires until paying customers).
- Honest view: likely a strong profitable business (€1–5M/year) or an acquisition target; a unicorn would need the "GitHub of buildings" expansion.
- Name check: no version-control product called ArchHub found, but similar names exist (ArchiHUB, ACE HUB). Trademark search and domains still to do.

## Roadmap
- Phase 0 (months 1–2): Rust core and CLI (init, save, log, restore); benchmark on a real 500 MB Revit file.
- Phase 1 (3–5): agent and API, Revit plugin (save, history, restore, auto-snapshot, locks), server for sync/locks, pilot at Kolektiva/LDA.
- Phase 2 (6–9): options/adopt, milestones, thumbnails, desktop app, basic web hub, founding firms.
- Phase 3 (10–14): model index, visual compare, element restore, reviews, viewer access, change notices, paid plans.
- Phase 4 (15–24): ArchHub AI, RFIs, field markups, as-built, standards check, SSO, self-hosting.
- Phase 5: more apps (3ds Max, Rhino, AutoCAD, ArchiCAD), IFC compare.

## Current status (29 Dec 2026)
- Repo `arsimmsejdiu/archhub` (public for now; may go private again). Pinned Rust 1.97.0 (`rust-toolchain.toml` with rustfmt + clippy).
- Crates: `ark-cli` (hello world, 1 test), `ark-core` (17 tests), `xtask`. All green.
- `book.md` (repo root) is a raw transcript of the step 2–4 sessions. Read it for detail.
- **Steps 1–7 of the learning path are done:**
  1. Strict workspace lints: `unsafe_code = forbid`, `missing_docs = warn`, clippy `pedantic` plus deny `unwrap_used`, `dbg_macro`, `todo`.
  2. `ark-core`: `ObjectId([u8; 32])` newtype (BLAKE3), derives Debug/Clone/Copy/PartialEq/Eq/Hash; `Display` as lowercase 64-char hex; `FromStr` with `ParseObjectIdError` (wrong length / `InvalidChar { .. }`; uppercase rejected), implements `std::error::Error`. Unit tests caught a real parser bug (Arsim wrote `== 2` instead of `== 0`).
  3. proptest (dev-dependency of `ark-core` only): roundtrip property tests. A `<< 3` vs `<< 4` break-it experiment showed shrinking. Commit `proptest-regressions/` only when it records a real bug.
  4. `cargo xtask ci` (alias in `.cargo/config.toml`): dependency rules first (`cargo tree -p ark-core -e normal`, bans tokio/reqwest/hyper/axum/sqlx/tauri), then fmt --check, clippy -D warnings, test. Stops at the first failure.
  5. CI: `xtask` subtasks `deps|fmt|deny|clippy|test` (`ci` runs them via `CHECKS.iter().all(..)`, stopping at the first failure). `.github/workflows/ci.yml` runs a matrix, one parallel job per subtask, `fail-fast: false`, on push to main, PRs, nightly at 06:00 UTC and manual dispatch. `deny.toml`: licenses allow-list MIT/Apache-2.0, yanked/unknown sources denied, duplicates warn. cargo-deny is installed in CI via `taiki-e/install-action`.
  6. `docs/`: ARCHITECTURE, DECISIONS (D1–D10, append-only), INVARIANTS (I1–I8 with "enforced by"), LESSONS, PROGRESS, `features/` (template + `ci-checks.md`). Update PROGRESS at the end of every step.
  7. Object store in `crates/ark-core/src/store.rs` (feature map: `docs/features/object-store.md`): `ObjectStore` trait (`put`/`get`, both return `Result<_, StoreError>`), `StoreError` (`NotFound`, `Corrupt`, `Io` with `From<io::Error>` and `source`), `check_hash` (I4), `MemStore` (HashMap), `FileStore` (`root/ab/cdef…`; `put` = `write_temp` with `create_new` + `sync_all`, then `rename`, then `sync_folder`, for I3). Tests: `check_store_contract` and `check_roundtrip` helpers used by both stores, crash simulation (`crash_before_rename_leaves_no_object`), proptest roundtrips (disk store 32 cases because fsync is slow). Invariants enforced: I1 (object level), I3, I4.
- **Step 8 is next: plan the next learning path with Arsim.** Proposal in `docs/PROGRESS.md` (clap CLI `ark init` + raw put/cat, then FastCDC chunking and blobs, trees/versions/refs, `ark save/log/restore`, 500 MB benchmark). Open threads: deeper nightly proptest runs (case count from the environment), tmp-file cleanup by ark-agent under a store lock, empty `D11` heading in DECISIONS.

### Notes
- Lessons (mistakes and what now catches them) live in `docs/LESSONS.md`; invariants in `docs/INVARIANTS.md`.
- Session style: Arsim types the Rust code from Claude's step instructions; he often asks Claude to answer the end-of-step question and to write the docs (PROGRESS, INVARIANTS, feature maps, LESSONS) in full, so he can learn the style. Claude prototypes each step in the scratchpad first and states the expected test count.

## Learning path (next steps, one concept each)
1. Strict lints in `Cargo.toml` (why each one exists), fix what they flag.
2. First real type: `ObjectId` (a BLAKE3 hash newtype) with Display/FromStr and a typed error.
3. Unit tests, then property tests (proptest) for `ObjectId`.
4. `xtask`: one command (`cargo xtask ci`) running fmt, clippy, tests and dependency rules (`ark-core` must not depend on tokio/reqwest/hyper/axum/sqlx/tauri).
5. GitHub Actions CI and cargo-deny.
6. docs/ skeleton: ARCHITECTURE, DECISIONS, PROGRESS, INVARIANTS, LESSONS, features/.
7. Then week 3 of the factory: typed, append-only object store with roundtrip and crash tests.
