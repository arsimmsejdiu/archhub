# ArchHub

Version control for architecture projects ("GitHub for buildings").
Rust workspace; later a C# Revit plugin and a TypeScript UI.

## How we work
- Arsim is learning Rust while building this. Explain the why, let him write
  the code, and review it. Do not write large changes for him unless he asks.
- One concept per step. Small commits. Every step ends with `cargo xtask ci` passing.
- Read `docs/LESSONS.md` and `docs/INVARIANTS.md` before changing code.
  When a mistake gets corrected, add a lesson.
- Update `docs/PROGRESS.md` at the end of every step, in the same commit.

## Commands
- Build: `cargo build`
- Run: `cargo run -p ark-cli -- <command>` (e.g. `-- --help`, `-- init <folder>`)
- Test: `cargo test`
- Format: `cargo fmt`
- Lint: `cargo clippy --all-targets`
- All checks (what CI runs): `cargo xtask ci`, or one of `cargo xtask deps|fmt|deny|clippy|test`

## Layout
- `crates/ark-cli/` – the `ark` command (clap): `init` so far
- `crates/ark-core/` – core types (`ObjectId`) and object stores (`MemStore`, `FileStore`); must stay sync and offline
- `crates/xtask/` – dev tasks and CI checks
- `docs/` – ARCHITECTURE, DECISIONS, INVARIANTS, LESSONS, PROGRESS, features/ (one file per feature)

Full background (decisions, architecture, business plan, factory rules, learning path):
the `archhub-context` skill in `.claude/skills/`. Read it at the start of each session.
