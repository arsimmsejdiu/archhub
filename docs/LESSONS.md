# Lessons

Mistakes we made once and how we stop them recurring.
Each entry names the trust-ladder level that now catches it:
1 architecture · 2 static check · 3 rule/doc · 4 review · 5 verification.

## Strings escape the type checker (2026-12)

- **What:** `--al-targets` typo in an xtask argument compiled fine and only failed at runtime.
- **Why:** the compiler checks Rust, not the text inside strings.
- **Now caught by:** 2. `cargo xtask ci` runs clippy with those exact args, so a typo fails CI.

## Tests catch logic bugs that types cannot (2026-12)

- **What:** the hex parser checked `== 2` where it meant `== 0`. It compiled and passed clippy.
- **Why:** types and lints check shape, not meaning. A wrong number has the right type.
- **Now caught by:** 5. Unit tests and proptest roundtrips (`parse(display(id)) == id`) in `ark-core`.

## `cargo add` at the root edits the virtual manifest (2026-12)

- **What:** `cargo add --dev proptest` from the repo root put `[dev-dependencies]` in the
  root `Cargo.toml`, and Cargo refused to load the workspace.
- **Why:** the root is a virtual manifest (`[workspace]` only, no `[package]`); dependencies
  belong to a crate. Shared versions go in `[workspace.dependencies]`.
- **Now caught by:** 2. Cargo rejects the file. Habit: always `cargo add -p <crate>`.

## Dev-dependencies only exist inside `#[cfg(test)]` (2026-12)

- **What:** proptest code placed after the closing `}` of `mod tests` failed with
  "cannot find crate proptest".
- **Why:** code outside the test module is compiled into the real library, which cannot see
  dev-dependencies. This is a feature: test tools can never ship.
- **Now caught by:** 2. The compiler.

## `//!` must come first; `///` documents the next item (2026-12)

- **What:** a crate doc comment below `use` lines did not compile.
- **Why:** `//!` documents the thing it is inside (the crate) and is only allowed at the top.
- **Now caught by:** 2. The compiler, plus `missing_docs` reminds us to write it.

## TOML keys use hyphens, Rust uses underscores (2026-12)

- **What:** `confidence_threshold` in `deny.toml` was rejected; the key is `confidence-threshold`.
- **Why:** to TOML `_` and `-` are different characters. Cargo's files use hyphens
  (`rust-version`, `dev-dependencies`); Rust identifiers use underscores.
- **Now caught by:** 2. cargo-deny rejects unknown keys. Tools that silently ignore unknown
  keys would not, so prefer strict tools.

## YAML indentation is structure (2026-12)

- **What:** `ci.yml` failed twice to parse ("nested mappings", "must start at the same column").
- **Why:** sibling keys must start in the same column; a stray indent changes what belongs
  to what. Off by one space is enough.
- **Now caught by:** 2. GitHub and the editor reject invalid YAML. Habit: 2 spaces per level,
  and in a step list the keys after `- ` line up under the first key, not under the `-`.

## A trailing `;` turns a return value into `()` (2026-12)

- **What:** four `MemStore` methods ended with `self.objects.len();` and failed with
  `expected usize, found ()`.
- **Why:** the last expression _without_ `;` is the function's return value. A `;` makes
  it a statement: the value is computed, thrown away, and the function returns `()`.
- **Now caught by:** 2. The compiler (type mismatch); its hint says "remove this semicolon".

## A fix after a commit needs its own message, or `--amend` (2026-12)

- **What:** two pairs of commits had identical messages ("Add in-memory object store",
  "Verify objects…"); the second of each pair was a docs fix, but `git log` can't tell.
- **Why:** the fix was committed by reusing the last message instead of saying what it fixed.
- **Now caught by:** 4. Review (`git log --oneline -5` before pushing). Not pushed yet:
  `git commit --amend --no-edit`. Already pushed: a new commit named for the fix.

## A test without `#[test]` never runs (2026-12)

- **What:** two `FileStore` tests had no `#[test]` above them. `cargo test` would have
  passed without running them.
- **Why:** `#[test]` is what tells Cargo to run a function as a test. Without it, the
  function is an ordinary helper that nothing calls. (The reverse of `check_store_contract`,
  a helper that takes an argument and so must *not* have `#[test]`.)
- **Now caught by:** 2. clippy with `-D warnings` fails on dead code ("function is never used").
  Check: the test count in `cargo test` goes up by the number of tests you added.

## Doc comments are Markdown about the code, not notes (2026-12)

- **What:** a learning note pasted as `///` above the `use` lines failed clippy with
  "backticks are unbalanced" (`` `fs::write`` `` opened with one backtick, closed with two).
- **Why:** doc comments are rendered as Markdown, so backticks come in pairs. And `///`
  documents the item below it; on a `use` line it is never shown. Docs say what the code
  does for someone using it; notes on how Rust works go in `book.md`.
- **Now caught by:** 2. clippy `doc_markdown` (pedantic) for the backticks; 4. review for
  the content.

## Docs must name tests that exist (2026-12)

- **What:** the test was typed as `temp_files_never_override_each_other`, but INVARIANTS and
  the object-store feature map name `temp_files_never_overwrite_each_other`. Committed in
  `96f5d1b`; found in step 8a.
- **Why:** test names in docs are text, so nothing checks them (like the first lesson). And
  the words differ: *overwrite* is "write over", *override* is "take precedence".
- **Now caught by:** 4. Review: after a step, `grep` each test name in the docs against the
  code. A later xtask check can make it 2: every test named in `INVARIANTS.md` must exist.
