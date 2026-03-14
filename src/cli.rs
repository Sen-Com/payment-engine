use {
    clap::{Parser, ValueHint},
    std::path::PathBuf,
};

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Process payment transactions from a CSV file",
    long_about = None
)]
pub struct Cli {
    #[arg(
        help = "CSV file containing transaction records",
        value_hint = ValueHint::FilePath
    )]
    pub input: PathBuf,
}

#[cfg(test)]
mod tests {
    use {
        super::Cli,
        clap::{CommandFactory, Parser, error::ErrorKind},
        std::path::PathBuf,
    };

    #[test]
    fn command_configuration_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_required_input_path() {
        let cli = Cli::try_parse_from(["payments-engine", "transactions.csv"]).unwrap();

        assert_eq!(cli.input, PathBuf::from("transactions.csv"));
    }

    #[test]
    fn requires_input_argument() {
        let error = Cli::try_parse_from(["payments-engine"]).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn supports_version_flag() {
        let error = Cli::try_parse_from(["payments-engine", "--version"]).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::DisplayVersion);
    }

    #[test]
    fn help_mentions_program_and_input_argument() {
        let help = Cli::command().render_help().to_string();

        assert!(help.contains("Process payment transactions from a CSV file"));
        assert!(help.contains("CSV file containing transaction records"));
        assert!(help.contains("<INPUT>"));
    }
}
