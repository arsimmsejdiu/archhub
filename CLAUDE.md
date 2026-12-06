# ArchHub

Version control for architecture projects ("GitHub for buildings").
Rust workspace; later a C# Revit plugin and a TypeScript UI.

## How we work
- Arsim is learning Rust while building this. Explain the why, let him write
  the code, and review it. Do not write large changes for him unless he asks.
- One concept per step. Small commits. Every step ends with `cargo test` passing.

## Commands
- Build: `cargo build`
- Run: `cargo run -p ark-cli`
- Test: `cargo test`
- Format: `cargo fmt`
- Lint: `cargo clippy --all-targets`

## Layout
- `crates/ark-cli/` – the `ark` command (hello world for now)

Plans: see the Code Arch project docs (business plan v0.2, software factory v0.3).
