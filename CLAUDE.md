# ArchHub

Version control for architecture projects ("GitHub for buildings").
Rust workspace; later a C# Revit plugin and a TypeScript UI.

## How we work
- Arsim is learning Rust while building this. Explain the why, let him write
  the code, and review it. Do not write large changes for him unless he asks.
- One concept per step. Small commits. Every step ends with `cargo xtask ci` passing.
- Read `docs/LESSONS.md` and `docs/INVARIANTS.md` before changing code.
  When a mistake gets corrected, add a lesson.

## Commands
- Build: `cargo build`
- Run: `cargo run -p ark-cli`
- Test: `cargo test`
- Format: `cargo fmt`
- Lint: `cargo clippy --all-targets`
- All checks (what CI runs): `cargo xtask ci`, or one of `cargo xtask deps|fmt|deny|clippy|test`

## Layout
- `crates/ark-cli/` – the `ark` command (hello world for now)
- `crates/ark-core/` – core types (`ObjectId`); must stay sync and offline
- `crates/xtask/` – dev tasks and CI checks
- `docs/` – LESSONS, INVARIANTS, DECISIONS (more in step 6)

Full background (decisions, architecture, business plan, factory rules, learning path):
the `archhub-context` skill in `.claude/skills/`. Read it at the start of each session.
