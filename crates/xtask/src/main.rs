//! Developer tasks for ArchHub. Run with `cargo xtask <task>`.

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let task = std::env::args().nth(1);
    if let Some("ci") = task.as_deref() {
        ci()
    } else {
        eprintln!("usage: cargo xtask ci");
        ExitCode::FAILURE
    }
}

/// Crates `ark-core` must never depend on, directly or indirectly.
/// `ark-core` stays sync and offline: no async runtime, network, database or UI.
const BANNED_IN_CORE: [&str; 6] = ["tokio", "reqwest", "hyper", "sqlx", "tauri", "axum"];

/// Return `true` if no banned crate appears in `ark-core`'s dependency tree.
fn check_core_deps() -> bool {
    println!("==> dependency rules for ark-core");
    let output = Command::new("cargo")
        .args([
            "tree", "-p", "ark-core", "-e", "normal", "--prefix", "none", "--format", "{p}",
        ])
        .output();
    let Ok(output) = output else {
        eprintln!("FAILED: could not run cargo tree");
        return false;
    };
    if !output.status.success() {
        eprintln!("FAILED: cargo tree");
        return false;
    }
    let tree = String::from_utf8_lossy(&output.stdout);
    let mut ok = true;
    for line in tree.lines() {
        let name = line.split_whitespace().next().unwrap_or_default();
        if BANNED_IN_CORE.contains(&name) {
            eprintln!("FAILED: ark-core must not depend on {name}");
            ok = false;
        }
    }
    ok
}

/// Runs every check CI runs, cheapest first. Stops at the first failure.
fn ci() -> ExitCode {
    if !check_core_deps() {
        return ExitCode::FAILURE;
    }
    let steps: [&[&str]; 3] = [
        &["fmt", "--all", "--check"],
        &["clippy", "--all-targets", "--", "-D", "warnings"],
        &["test"],
    ];
    for args in steps {
        println!("==> cargo {}", args.join(" "));
        let passed = Command::new("cargo")
            .args(args)
            .status()
            .is_ok_and(|status| status.success());
        if !passed {
            eprintln!("FAILED: cargo {}", args.join(" "));
            return ExitCode::FAILURE;
        }
    }
    println!("all checks passed");
    ExitCode::SUCCESS
}
