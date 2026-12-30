# Architecture

How ArchHub fits together. Each part is marked **built** or **planned**.
For *why* it is shaped this way, see `DECISIONS.md`; for the rules it must
never break, see `INVARIANTS.md`.

## How to trus agents more ( the pyramid ).

            -----------------------------------------------------------------------------------------------   
       |   |         CODEBASE (good api design, frontent architecture, architecture, refactoring)          |   
       |     |              Static Analysis ( lints, types, compilers, tests, CI)                        |
       |       |                    Verification (formal, runtime)                                     | 
cost   |         |                        prose (rules, skils, Agent.md)                             | 
       |           |                             Human Reiew                                       |      
       |                                                |
       ▼ 

## The big picture

```
 Revit / Rhino / AutoCAD          Desktop app (Tauri)      ark CLI
 thin C# plugins                  TypeScript UI            (ark-cli) Rust
        │                               │                      │
        └──── localhost HTTP/JSON ──────┘                      │
                      │  (per-user token, D4)                  │
                      ▼                                        ▼
               ark-agent (local background service) ──► ark-core (Rust)
                      │                                  chunk, hash, objects,
                      │                                  versions, restore
                      │                                        │
                      │                                        ▼
                      │                                  project/.arch/
                      │                                  (objects, refs, index)
                      ▼
          archhub-api (server) ──► PostgreSQL (metadata, locks)
                      │        └─► S3 (objects)
                      ▼
          archhub-workers (thumbnails, model index, AI review)
                      ▲
          web hub (TypeScript): viewers, builders, clients
```

Rule of thumb: the further down and left, the more it must never lose data,
and the stricter the code (D1, D5).

## Crates

| Crate             | Job                                                                    | Status                                                        |
|-------------------|------------------------------------------------------------------------|---------------------------------------------------------------|
| `ark-core`        | Objects, ids, chunking, versions, restore. Sync and offline only (D5). | **built:** `ObjectId`, `ObjectStore`, `MemStore`, `FileStore` |
| `ark-cli`         | The `ark` command (`init`, `save`, `log`, `restore`).                  | **built:** `ark init` (clap)                                  |
| `xtask`           | Developer checks: `cargo xtask ci` and its subtasks (D10).             | **built**                                                     |      
| `ark-store`       | On-disk object store in `.arch/`, crash-safe writes (I3).              | planned (`FileStore` lives in `ark-core` for now)             |
| `ark-proto`       | Shared request/response types for agent and server.                    | planned                                                       |
| `ark-index`       | Model index: elements per version (D8).                                | planned                                                       |
| `ark-agent`       | Local service the plugins and desktop app talk to (D4).                | planned                                                       |
| `archhub-api`     | Server: sync, locks, accounts (axum, sqlx, S3).                        | planned                                                       |
| `archhub-workers` | Background jobs: thumbnails, index, AI review.                         | planned                                                       |

Dependency direction: everything may depend on `ark-core`; `ark-core` depends
on nothing async, network, database or UI (checked by `cargo xtask deps`).

## Data model (content-addressed, D2)

```
Chunk   1–4 MB piece of a file (FastCDC, zstd)       id = BLAKE3(bytes)
Blob    one file  = list of chunk ids                id = BLAKE3(...)
Tree    one folder = names → blob/tree ids           root tree = whole project
Version tree id, parent ids, author, message,        never changed (D6)
        auto/manual, thumbnails, model-index hash
Ref     name → version id: main, option/<x>          the only things that move
Milestone  protected ref (I8)
Lock    server-side, one holder per file (I6)
```

A version is a snapshot of the **whole project** (models, links, CAD, families,
sheets, renders), so links between files always stay consistent.

## On disk

```
project/
├── ... the architect's files ...
└── .arch/
    ├── objects/      chunks, blobs, trees, versions (by ObjectId)
    ├── refs/         main, options, milestones
    ├── index.redb    local database (model index, caches)
    ├── config.toml
    └── archignore    files never versioned (temp, backups)
```

## Languages

Rust: core, agent, CLI, server. C#: Revit/Rhino/AutoCAD plugins. Python: 3ds Max
plugin and AI review (IfcOpenShell). TypeScript/React: UI shared by the Tauri
desktop app and the web hub.
