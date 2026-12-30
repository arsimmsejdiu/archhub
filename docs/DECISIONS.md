# Decisions

Why ArchHub is built the way it is. Append-only: never edit an old entry.
To change a decision, add a new one that says "Supersedes Dn" and set the
old one's status to "Superseded by Dm" (the only edit allowed).

## D1: Rust for everything that stores or syncs data (2026-12)

- **Status:** Accepted
- **Context:** The core must never lose or corrupt an architect's files.
- **Decision:** Rust for storage, hashing, sync and the local agent. C# only for
  Revit/Rhino/AutoCAD plugins, Python for 3ds Max and AI review, TypeScript for UI.
- **Why:** Memory safety without a garbage collector, strong types for ids and
  errors, one fast binary per platform.
- **Rejected:** C# everywhere (ties the core to .NET and Windows); Go (weaker
  type system for the invariants we want).
- **Consequences:** Slower start while Arsim learns Rust; plugins need a bridge
  to the core (see D4).

## D2: Content-addressed storage with BLAKE3 (2026-12)

- **Status:** Accepted
- **Context:** Projects hold large files (500 MB+ Revit models) that change a
  little between versions, and every byte must come back exactly as saved.
- **Decision:** Every object is stored under its BLAKE3 hash (`ObjectId`). Files
  are split into chunks; chunks, files, folders and versions are all objects.
- **Why:** Same content always gets the same id, so an unchanged chunk is stored
  once, however many versions use it. The id is also the checksum: a read can
  prove the bytes are right (I4). BLAKE3 is very fast and parallel.
- **Rejected:** Random ids (UUIDs): no deduplication, no built-in integrity check.
  SHA-256: equally safe, but several times slower on large files.
- **Consequences:** Objects are immutable (changing a byte changes the id), which
  fits append-only history (D6). Ids are 64 hex characters in paths and output.

## D3: The CLI is called `ark`, not `arch` (2026-12)

- **Status:** Accepted
- **Context:** The open-source core is called Arch.
- **Decision:** The command-line tool is `ark`.
- **Why:** `arch` is already a standard Unix command (prints the CPU architecture);
  shadowing it would break scripts and confuse users.
- **Rejected:** `arch` (clash); `archhub` (too long to type, and it is the paid product's name).
- **Consequences:** Crate names use the `ark-` prefix (`ark-core`, `ark-cli`, `ark-agent`).

## D4: Thin plugins talk to a local agent over HTTP (2026-12)

- **Status:** Accepted
- **Context:** Revit, Rhino and AutoCAD plugins are written in C#; the core is Rust.
  A crash inside Revit loses the architect's unsaved work.
- **Decision:** Plugins stay thin and call a local Rust background service
  (`ark-agent`) over localhost HTTP/JSON, authenticated with a per-user token.
- **Why:** A bug in the core cannot crash Revit; any language (C#, Python, the
  Tauri app) can use the same API; the agent can keep syncing when Revit is closed.
- **Rejected:** FFI (Rust library loaded into Revit) as the main path: a Rust
  panic or memory bug would take Revit down, and every plugin language needs its
  own bindings. FFI stays allowed for small in-process jobs if ever needed.
- **Consequences:** The agent must be installed and running; the API needs
  versioning and auth from day one.

## D5: `ark-core` stays sync and offline (2026-12)

- **Status:** Accepted
- **Context:** `ark-core` holds chunking, hashing, objects, versions and restore:
  the code that must never lose data.
- **Decision:** `ark-core` has no async runtime, network, database or UI
  dependencies (no tokio, reqwest, hyper, axum, sqlx, tauri).
- **Why:** Small, deterministic and easy to test (including crash and property
  tests). Async and network belong in `ark-agent` and `archhub-api`.
- **Rejected:** An async core: harder to test, and it would pull a runtime into
  every user of the core.
- **Consequences:** Enforced by `cargo xtask deps` in CI (trust-ladder level 2).
  Callers that need async wrap core calls themselves.

## D6: History is append-only; restore creates a new version (2026-12)

- **Status:** Accepted
- **Context:** Architects overwrite models and lose work ("Final_v3_REAL.rvt").
- **Decision:** Versions are never changed or removed. A restore (project, file or
  element) creates a new version on top. Only an explicit admin purge deletes.
- **Why:** Nothing is ever lost, and even a restore can be undone. Matches
  content addressing (D2), where objects cannot change anyway.
- **Rejected:** Git-style history rewriting (reset, rebase, force-push): too
  dangerous for users who are not developers.
- **Consequences:** Storage grows over time (kept small by chunk dedup); purge
  needs its own admin tooling. Invariants I2 and I5.

## D7: No automatic merge of Revit files (2026-12)

- **Status:** Accepted
- **Context:** `.rvt` is a closed binary format; two people's changes cannot be
  merged line by line like text.
- **Decision:** Conflicts are avoided or resolved by choice: adopt a whole option,
  pick single elements into another option, or lock a file before editing.
- **Why:** A wrong automatic merge would silently corrupt a building model.
  Predictable tools are better than clever ones here.
- **Rejected:** Automatic three-way merge of models (research topic, maybe later).
- **Consequences:** Locks (I6) are a core feature, not an extra. Sync turns
  conflicts into options, never overwrites (I7).

## D8: Plugins export a model index (2026-12)

- **Status:** Accepted
- **Context:** Element history, compare, element restore, builder change notices
  and AI review all need to know what is inside a model.
- **Decision:** On every version the plugin exports an index per model: element
  id, category, key parameters and a geometry hash. The version stores its hash.
- **Why:** Gives element-level features without parsing the closed Revit format,
  using Revit's own API where the data is reliable.
- **Rejected:** Reverse-engineering `.rvt` (fragile, legally risky); exporting
  full IFC on every save (slow and lossy).
- **Consequences:** Element features only work for versions saved through a
  plugin; each supported app needs its own exporter.

## D9: AI review: rules decide, the LLM explains (2026-12)

- **Status:** Accepted
- **Context:** ArchHub AI checks versions for code issues (egress, corridor widths,
  fire ratings) and coordination problems.
- **Decision:** Deterministic rules on the model index decide pass or fail. The
  LLM only summarises changes and explains findings in plain language.
- **Why:** Code compliance must be repeatable and auditable: the same model must
  always give the same result, with a rule to point at.
- **Rejected:** Letting the LLM judge compliance directly (not repeatable, can
  invent problems or miss real ones).
- **Consequences:** Every check needs a written rule; the LLM's output is never
  the source of a pass or fail.

## D10: One check list in xtask; stop early locally, parallel on CI (2026-12)

- **Status:** Accepted
- **Context:** Checks run on laptops, in agent loops and on GitHub Actions.
- **Decision:** Every check is a named `xtask` subtask (`deps`, `fmt`, `deny`,
  `clippy`, `test`). `cargo xtask ci` runs them cheapest first and stops at the
  first failure; CI runs each as a parallel job with `fail-fast: false`.
- **Why:** One definition per check, so CI and laptop cannot drift. Locally the
  first failure is the one to fix; remotely you want every failure in one run.
- **Rejected:** Separate `cargo` commands in the workflow file (they drift);
  one CI job running `cargo xtask ci` (shows one failure per round trip).
- **Consequences:** A new check is added in one place (`run_check` and `CHECKS`)
  plus the CI matrix list.
  

## D11: Licenses are allowed one by one, each with a reason (2026-12)

- **Status:** Accepted
- **Context:** clap's derive macro pulls in `unicode-ident`, licensed
  `(MIT OR Apache-2.0) AND Unicode-3.0`. cargo-deny rejected it: only MIT and Apache-2.0
  were allowed.
- **Decision:** Allow `Unicode-3.0`. Any new license goes into `deny.toml` by hand,
  with a comment naming the crate that needs it and why the license is acceptable.
- **Why:** Unicode-3.0 is short, permissive and OSI approved (use, copy, sell; keep the
  notice). Almost every Rust macro crate depends on `unicode-ident`. Adding licenses one
  at a time keeps copyleft (GPL, AGPL) from slipping in through a dependency, which would
  matter for the paid ArchHub platform.
- **Rejected:** Allowing every OSI-approved license (would let copyleft in); avoiding
  clap's derive (more code for no gain).
- **Consequences:** A dependency with a new license fails `cargo xtask deny` until a
  person decides. The comment in `deny.toml` is where the reason lives.
