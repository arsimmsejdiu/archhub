# ArchHub

Version control for architecture projects. Every version. Every option. Nothing lost.

## 1. Install the tools

### Windows
1. Install **Visual Studio Build Tools** (Rust needs its C++ linker):
   https://visualstudio.microsoft.com/visual-cpp-build-tools/ →
   select **"Desktop development with C++"**.
2. Install **Rust**: download and run `rustup-init.exe` from https://rustup.rs
   and accept the defaults.
3. Install **Git**: https://git-scm.com/download/win

### macOS
1. In Terminal: `xcode-select --install`
2. Install **Rust**: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. Git comes with step 1.

### Editor
Install **VS Code** (https://code.visualstudio.com) and the
**rust-analyzer** extension. It gives autocomplete, errors as you type and
"go to definition".

Close and reopen your terminal, then check:

```
rustc --version
cargo --version
```

## 2. Get the code

```
git clone https://github.com/arsimmsejdiu/archhub.git
cd archhub
code .
```

The first build downloads the exact Rust version pinned in
`rust-toolchain.toml`, so everyone uses the same compiler.

## 3. Run it

```
cargo run -p ark-cli
```

You should see:

```
Hello from ArchHub! Every version. Every option. Nothing lost.
```

## 4. Everyday commands

| Command | What it does |
|---|---|
| `cargo build` | Compile everything |
| `cargo run -p ark-cli` | Run the `ark` tool |
| `cargo test` | Run all tests |
| `cargo fmt` | Format the code |
| `cargo clippy --all-targets` | Check for mistakes and bad patterns |

## Project layout

```
archhub/
  Cargo.toml            workspace: shared settings for all crates
  rust-toolchain.toml   pinned Rust version
  rustfmt.toml          code formatting rules
  crates/
    ark-cli/            the `ark` command (hello world for now)
```
