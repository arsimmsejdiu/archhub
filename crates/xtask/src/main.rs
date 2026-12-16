//! Developer tasks for ArchHub. Run with `cargo xtask <task>`.

use std::process::{Command, ExitCode};

/// Every check, cheapest first. `ci` runs them in this order.
const CHECKS: [&str; 5] = ["deps", "fmt", "deny", "clippy", "test"];

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    let result = if task == "ci" {
        Some(ci())
    } else {
        run_check(&task)
    };
    match result {
        Some(true) => ExitCode::SUCCESS,
        Some(false) => ExitCode::FAILURE,
        None => {
            eprintln!("usage: cargo xtask <ci|deps|fmt|deny|clippy|test>");
            ExitCode::FAILURE
        }
    }
}

/// Runs one check by name. `None` means there is no check with that name.
fn run_check(name: &str) -> Option<bool> {
    let passed = match name {
        "deps" => check_core_deps(),
        "fmt" => cargo(&["fmt", "--all", "--check"]),
        "clippy" => cargo(&["clippy", "--all-targets", "--", "-D", "warnings"]),
        "test" => cargo(&["test"]),
        "deny" => cargo(&["deny", "check"]),
        _ => return None,
    };
    Some(passed)
}

/// Runs `cargo <args>` and returns `true` if it succeeded.
fn cargo(args: &[&str]) -> bool {
    println!("==> cargo {}", args.join(" "));
    let passed = Command::new("cargo")
        .args(args)
        .status()
        .is_ok_and(|status| status.success());
    if !passed {
        eprintln!("FAILED: cargo {}", args.join(" "));
    }
    passed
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

/// Runs every check, cheapest first. Stops at the first failure.
fn ci() -> bool {
    let passed = CHECKS.iter().all(|check| run_check(check) == Some(true));
    if passed {
        println!("all checks passed");
    }
    passed
}
