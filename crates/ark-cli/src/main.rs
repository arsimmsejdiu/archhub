//! The `ark` command-line tool.
use ark_core::store::FileStore;
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
/// Version control for architecture projects
#[derive(Parser)]
#[command(name = "ark", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The things `ark` can do.
#[derive(Subcommand)]
enum Command {
    /// Create an empty ArchHub project in a folder.
    Init {
        /// The project folder
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Runs one command and returns what to print.
fn run(command: Command) -> Result<String, String> {
    match command {
        Command::Init { path } => init(&path),
    }
}

/// Creates `path/.arch/objects`. Refuses if `path/.arch` already exists.
fn init(path: &Path) -> Result<String, String> {
    let arch = path.join(".arch");
    if arch.exists() {
        return Err(format!("{} is already an ArchHub project", path.display()));
    }
    FileStore::open(arch.join("objects")).map_err(|err| err.to_string())?;
    Ok(format!("Created an ArchHub project in {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn init_creates_the_objects_folder() {
        let dir = tempfile::tempdir().expect("temp dir");
        init(dir.path()).expect("init");
        assert!(dir.path().join(".arch").join("objects").is_dir());
    }

    #[test]
    fn init_twice_is_refused() {
        let dir = tempfile::tempdir().expect("temp dir");
        init(dir.path()).expect("first hit");
        let err = init(dir.path()).expect_err("second hit");
        assert!(err.contains("already"));
    }
}
