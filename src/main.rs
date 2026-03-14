use {
    crate::cli::Cli,
    clap::Parser,
    payments_engine::{
        domain::{command::Command, engine::Engine},
        input::csv::Record,
        output::csv::write_accounts,
    },
};

mod cli;

fn main() {
    let cli: Cli = Cli::parse();

    let mut engine: Engine = Engine::default();

    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_path(&cli.input)
        .expect("Failed to read input file");

    for result in reader.deserialize() {
        let record: Record = match result {
            Ok(record) => record,
            Err(_) => {
                // Silently drop record
                continue;
            }
        };
        let command = match Command::try_from(record) {
            Ok(command) => command,
            Err(_) => {
                // Silently drop record
                continue;
            }
        };
        match engine.apply(command) {
            Ok(_) => (),
            Err(_) => {
                // Silently drop command
                continue;
            }
        };
    }

    write_accounts(std::io::stdout().lock(), &engine).expect("Failed to write output");
}
