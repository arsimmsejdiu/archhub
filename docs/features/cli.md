# `ark` CLI

## What
The `ark` command: version control for an architecture project from the terminal.
Architects will mostly use the plugins instead (D4); the CLI is for us, for scripts
and for agents, and it is the first place each core feature becomes usable.

## How to reach it
- During development: `cargo run -p ark-cli -- <command>` (everything after `--` goes to `ark`).
- `ark --help`, `ark <command> --help`, `ark --version`.
- `ark init [folder]` creates `folder/.arch/objects` (default folder: the current one).
  Refuses if `folder/.arch` already exists.

## Code
- `crates/ark-cli/src/main.rs`
  - `Cli` (`#[derive(Parser)]`) and `Command` (`#[derive(Subcommand)]`): the command line
    as types. The `///` comments are the `--help` text.
  - `main`: parse, call `run`, print, choose the exit code. Nothing else.
  - `run`: one `match` arm per command. Returns `Result<String, String>` (what to print).
  - `init`: uses `ark_core::store::FileStore::open` to create the objects folder.
- Depends on `ark-core` (path dependency) and `clap` (feature `derive`).

## How to verify
- `cargo test -p ark-cli`: 3 tests (`cli_definition_is_valid`, `init_creates_the_objects_folder`,
  `init_twice_is_refused`).
- By hand, in a new folder under `/tmp`:
  - `init` prints `Created an ArchHub project in …`, exit code 0.
  - `init` again prints `error: … is already an ArchHub project`, exit code 1.
  - an unknown command (`frobnicate`) prints clap's usage error, exit code 2.
  - `ls -la <folder>/.arch` shows `objects`.

## Gotchas
- **Exit codes are an API.** 0 = ok, 1 = the command failed (`Err` from `run`), 2 = wrong
  usage (clap, before our code runs). The agent and plugins will rely on them.
- **`main` stays thin.** Logic that prints or exits cannot be tested without starting a
  process; logic that returns a value can. Put new commands in functions like `init`.
- **Errors are plain `String`s for now.** When there are several kinds (8b, 8c), turn
  them into a typed `CliError` enum.
- **The crate is `ark-core`, the path in code is `ark_core`.** Hyphens become underscores.
- **clap's derive brought a new license** (`Unicode-3.0` via `unicode-ident`); see D11.
- Messages are user-facing text: the product is spelled **ArchHub**. Nothing checks
  spelling; review does.

## Invariants
- **I2** (append-only) in spirit: `init` never touches an existing `.arch`; it refuses
  instead. Once `init` writes `refs/` and `config.toml`, running it again silently could
  reset `main` to an empty history.
