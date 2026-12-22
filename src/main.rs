use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
struct Args {}

fn main() {
    Args::parse();
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    #[test]
    fn version_prints_the_package_version() {
        let error = Args::try_parse_from(["agent-office", "--version"])
            .err()
            .unwrap();

        assert_eq!(error.kind(), ErrorKind::DisplayVersion);
        assert_eq!(
            error.to_string(),
            format!("agent-office {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
}
