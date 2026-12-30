# Feature map

One file per feature. It is the first thing to read before changing a feature,
for people and agents alike. Copy the template below into `<feature>.md`.

| Feature      | File              | Status                |
|--------------|-------------------|-----------------------|
| CI checks    | `ci-checks.md`    | built                 |
| Object store | `object-store.md` | built (memory, disk)  |
| `ark` CLI    | `cli.md`          | in progress (`init`)  |

## Template

```markdown
# <Feature name>

## What
What it does, for whom, in two or three sentences.

## How to reach it
The command, button or API call that uses it.

## Code
Where it lives: crates, files, main types and functions.

## How to verify
The exact commands that prove it works, and what you should see.

## Gotchas
Things that surprised us or are easy to get wrong.

## Invariants
Which of I1–I8 it touches, and how each is protected here.
```
