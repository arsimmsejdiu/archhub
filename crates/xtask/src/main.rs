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

/// Runs every check CI runs, cheapest first. Stops at the first failure.
fn ci() -> ExitCode {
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
