use {
    rust_decimal::Decimal,
    serde::Deserialize,
    std::{
        fs,
        path::PathBuf,
        process::{Command, Output},
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    },
};

const BINARY_PATH: &str = env!("CARGO_BIN_EXE_payments-engine");
static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Deserialize, PartialEq)]
struct OutputRow {
    client: u16,
    available: Decimal,
    held: Decimal,
    total: Decimal,
    locked: bool,
}

struct TempInputFile {
    dir: PathBuf,
    path: PathBuf,
}

impl TempInputFile {
    fn new(contents: &str) -> Self {
        let dir = unique_temp_dir();
        fs::create_dir_all(&dir).unwrap();

        let path = dir.join("transactions.csv");
        fs::write(&path, contents).unwrap();

        Self { dir, path }
    }
}

impl Drop for TempInputFile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn unique_temp_dir() -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let counter = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);

    std::env::temp_dir().join(format!(
        "payments-engine-e2e-{}-{}-{}",
        std::process::id(),
        timestamp,
        counter
    ))
}

fn run_with_args<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Command::new(BINARY_PATH).args(args).output().unwrap()
}

fn run_with_csv(contents: &str) -> Output {
    let input = TempInputFile::new(contents);
    run_with_args([input.path.as_os_str()])
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "expected success\nstdout:\n{}\nstderr:\n{}",
        stdout(output),
        stderr(output)
    );
}

fn assert_failure(output: &Output) {
    assert!(
        !output.status.success(),
        "expected failure\nstdout:\n{}\nstderr:\n{}",
        stdout(output),
        stderr(output)
    );
}

fn parse_rows(output: &str) -> Vec<OutputRow> {
    let mut reader = csv::Reader::from_reader(output.as_bytes());
    let mut rows = reader
        .deserialize::<OutputRow>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    for row in &rows {
        assert_eq!(row.available.checked_add(row.held), Some(row.total));
    }

    rows.sort_by_key(|row| row.client);
    rows
}

#[test]
fn help_flag_prints_usage_and_exits_successfully() {
    let output = run_with_args(["--help"]);

    assert_success(&output);

    let stdout = stdout(&output);
    assert!(stdout.contains("Process payment transactions from a CSV file"));
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("<INPUT>"));
    assert!(stdout.contains("--version"));
}

#[test]
fn version_flag_prints_version_and_exits_successfully() {
    let output = run_with_args(["--version"]);

    assert_success(&output);

    assert_eq!(stdout(&output).trim(), "payments-engine 0.1.0");
}

#[test]
fn missing_input_path_exits_with_a_clap_error() {
    let output = run_with_args(std::iter::empty::<&str>());

    assert_failure(&output);

    let stderr = stderr(&output);
    assert!(stderr.contains("required arguments were not provided"));
    assert!(stderr.contains("<INPUT>"));
}

#[test]
fn nonexistent_input_file_exits_with_a_startup_error() {
    let output = run_with_args(["/tmp/this-file-should-not-exist-payments-engine.csv"]);

    assert_failure(&output);

    let stderr = stderr(&output);
    assert!(stderr.contains("Failed to read input file"));
}

#[test]
fn header_only_input_writes_only_the_output_header() {
    let output = run_with_csv("type,client,tx,amount\n");

    assert_success(&output);
    assert_eq!(stdout(&output), "client,available,held,total,locked\n");
}

#[test]
fn single_deposit_file_writes_the_expected_account_row() {
    let output = run_with_csv("type,client,tx,amount\ndeposit,1,1,1.5\n");

    assert_success(&output);

    let stdout = stdout(&output);
    assert_eq!(
        stdout,
        "client,available,held,total,locked\n1,1.5,0,1.5,false\n"
    );
}

#[test]
fn valid_whitespace_heavy_multi_client_input_is_processed_end_to_end() {
    let output = run_with_csv(
        "type, client, tx, amount\n\
         deposit, 1, 1, 1.5\n\
         deposit, 2, 2, 2.0\n\
         withdrawal, 2, 3, 0.5\n\
         deposit, 1, 4, 1.0\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![
            OutputRow {
                client: 1,
                available: Decimal::new(25, 1),
                held: Decimal::ZERO,
                total: Decimal::new(25, 1),
                locked: false,
            },
            OutputRow {
                client: 2,
                available: Decimal::new(15, 1),
                held: Decimal::ZERO,
                total: Decimal::new(15, 1),
                locked: false,
            },
        ]
    );
}

#[test]
fn dispute_and_resolve_round_trip_restores_the_original_balance() {
    let output = run_with_csv(
        "type,client,tx,amount\n\
         deposit,1,1,2.0\n\
         dispute,1,1,\n\
         resolve,1,1,\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![OutputRow {
            client: 1,
            available: Decimal::TWO,
            held: Decimal::ZERO,
            total: Decimal::TWO,
            locked: false,
        }]
    );
}

#[test]
fn chargeback_locks_the_account_and_later_transactions_are_ignored() {
    let output = run_with_csv(
        "type,client,tx,amount\n\
         deposit,1,1,2.0\n\
         dispute,1,1,\n\
         chargeback,1,1,\n\
         deposit,1,2,1.0\n\
         withdrawal,1,3,1.0\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![OutputRow {
            client: 1,
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: true,
        }]
    );
}

#[test]
fn disputing_a_spent_deposit_keeps_the_negative_available_balance_visible() {
    let output = run_with_csv(
        "type,client,tx,amount\n\
         deposit,1,1,2.0\n\
         withdrawal,1,2,1.0\n\
         dispute,1,1,\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![OutputRow {
            client: 1,
            available: Decimal::NEGATIVE_ONE,
            held: Decimal::TWO,
            total: Decimal::ONE,
            locked: false,
        }]
    );
}

#[test]
fn invalid_rows_are_dropped_without_stopping_later_valid_transactions() {
    let output = run_with_csv(
        "type,client,tx,amount\n\
         deposit,1,1,1.0\n\
         withdrawal,1,2,0.25\n\
         banana,1,3,1.0\n\
         deposit,1,4,abc\n\
         deposit,1,5,\n\
         deposit,1,10\n\
         deposit,1,1,2.0\n\
         withdrawal,1,6,10.0\n\
         dispute,1,999,\n\
         resolve,1,1,\n\
         deposit,2,7,1.0\n\
         deposit,1,8,1.23456\n\
         deposit,1,9,0.5\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![
            OutputRow {
                client: 1,
                available: Decimal::new(125, 2),
                held: Decimal::ZERO,
                total: Decimal::new(125, 2),
                locked: false,
            },
            OutputRow {
                client: 2,
                available: Decimal::ONE,
                held: Decimal::ZERO,
                total: Decimal::ONE,
                locked: false,
            },
        ]
    );
}

#[test]
fn spec_example_produces_expected_output() {
    let output = run_with_csv(
        "type, client, tx, amount\n\
         deposit, 1, 1, 1.0\n\
         deposit, 2, 2, 2.0\n\
         deposit, 1, 3, 2.0\n\
         withdrawal, 1, 4, 1.5\n\
         withdrawal, 2, 5, 3.0\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![
            OutputRow {
                client: 1,
                available: Decimal::new(15, 1),
                held: Decimal::ZERO,
                total: Decimal::new(15, 1),
                locked: false,
            },
            OutputRow {
                client: 2,
                available: Decimal::TWO,
                held: Decimal::ZERO,
                total: Decimal::TWO,
                locked: false,
            },
        ]
    );
}

#[test]
fn re_dispute_after_resolve_round_trip() {
    let output = run_with_csv(
        "type,client,tx,amount\n\
         deposit,1,1,3.0\n\
         dispute,1,1,\n\
         resolve,1,1,\n\
         dispute,1,1,\n\
         chargeback,1,1,\n",
    );

    assert_success(&output);

    assert_eq!(
        parse_rows(&stdout(&output)),
        vec![OutputRow {
            client: 1,
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: true,
        }]
    );
}
