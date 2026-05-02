use anyhow::Result;
use clap::Parser;

/// Enumerate strings matching a regex-like pattern (see docs/).
#[derive(Parser)]
#[command(name = "abf", version, about)]
struct Cli {
    /// Pattern in the regex-based format language (docs/format-language.md).
    pattern: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    // Enumeration logic: implement per docs/spec.md once format-language is fixed.
    println!("pattern: {}", cli.pattern);
    println!("(enumeration not implemented yet)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("ab", 2)]
    #[case("rust", 4)]
    fn string_length_matches(#[case] s: &str, #[case] expected: usize) {
        assert_eq!(s.len(), expected);
    }
}
