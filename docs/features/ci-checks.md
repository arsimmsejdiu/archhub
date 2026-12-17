# CI checks

## What
Every check the code must pass before it merges: dependency rules, formatting,
supply-chain rules, lints and tests. One list, run the same way on a laptop,
in an agent loop and on GitHub (D10).

## How to reach it
- All checks, stop at the first failure: `cargo xtask ci`
- One check: `cargo xtask deps|fmt|deny|clippy|test`
- On GitHub: runs on every push to `main`, every pull request, nightly at
  06:00 UTC, and by hand (Actions → CI → Run workflow).

## Code
- `crates/xtask/src/main.rs`: `CHECKS` (order, cheapest first), `run_check`
  (what each name runs), `check_core_deps` (banned crates in `ark-core`), `cargo`.
- `.cargo/config.toml`: the `cargo xtask` alias.
- `.github/workflows/ci.yml`: matrix with one parallel job per check, `fail-fast: false`.
- `deny.toml`: license allow-list, advisories, sources.

## How to verify
- `cargo xtask ci` ends with `all checks passed` and exit code 0.
- Break it: add `fn  x(){}` to any file; `cargo xtask ci` stops at fmt.
- Break it: `cargo add tokio -p ark-core`; `cargo xtask deps` fails. Then `cargo remove tokio -p ark-core`.
- Break it: set `allow = ["MIT"]` in `deny.toml`; `cargo xtask deny` rejects blake3.

## Gotchas
- A new check goes in three places: `CHECKS`, `run_check`, and the CI matrix list.
  Also the usage line in `main` (text, so the compiler cannot check it).
- cargo-deny is not installed on CI runners; the workflow installs it only in the
  `deny` job (`taiki-e/install-action`).
- GitHub turns off the nightly schedule after 60 days without commits on a public repo.
- TOML keys use hyphens; YAML indentation is structure (see `LESSONS.md`).

## Package repeatable engineering skills and playbooks (Future rules/checks for when we create subagents)(we get on this later).
- Run agents with /goal, /loop, /grill-me, /swarm and more (we build more skilles so we are highly effective).
- Let Claude agents routines collect bugs, user complaints, and feature ideas.
- Route work to cloud agents that continue while offline.
- Creating subagents for each role on the app like in real company with engineers,
  but in this case ai agents engineers.
- Reuire agents to verify their work before it is trusted.
- Scale from one agent to many agents working in parallel.
- The key is not "run more agents." It is making one agent trustworthy enough that safely run many tasks in parallel.
- From skill, agent routines, cloud agents, and verification loops so agents can own, verify, and ship tasks end to end.
- Research -> build -> Launch -> Improuve.

## Ideas worth remembering

- A recurring review comment points to two possible edits. Change the API so the mistake is hard to express, or add a check that catches it and tells the author what to fix.
- Claude Agents feature map helps the agent identify what the user meant, and its reusable CLI lets the agent exercise that feature.
- Track what users experience alongside what the team ships. Agents paired its PR volume and revert rate with comparisons of startup, typing and chat navigation against launch.

## Invariants
None directly. It is the gate that will run the tests protecting I1–I8.
