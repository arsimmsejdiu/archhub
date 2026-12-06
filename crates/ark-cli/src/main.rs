//! The `ark` command-line tool.

fn main() {
    println!("{}", greeting());
}

/// The message `ark` prints for now.
fn greeting() -> &'static str {
    "Hello from ArchHub! Every version. Every option. Nothing lost."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_mentions_archhub() {
        assert!(greeting().contains("ArchHub"));
    }
}
