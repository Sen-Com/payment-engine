mod common;

use {
    common::{chargeback, deposit, dispute, withdraw},
    payments_engine::{domain::engine::Engine, errors::Error, output::csv::write_accounts},
    rust_decimal::Decimal,
    serde::Deserialize,
    std::io,
};

#[derive(Debug, Deserialize, PartialEq)]
struct OutputRow {
    client: u16,
    available: Decimal,
    held: Decimal,
    total: Decimal,
    locked: bool,
}

fn render(engine: &Engine) -> Result<String, Error> {
    let mut buffer = Vec::new();
    write_accounts(&mut buffer, engine)?;
    Ok(String::from_utf8(buffer).unwrap())
}

fn parse_rows(output: &str) -> Vec<OutputRow> {
    let mut reader = csv::Reader::from_reader(output.as_bytes());
    let mut rows = reader
        .deserialize::<OutputRow>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    rows.sort_by_key(|row| row.client);
    rows
}

struct WriteFails;

impl io::Write for WriteFails {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("write failed"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Default)]
struct FlushFails {
    buffer: Vec<u8>,
}

impl io::Write for FlushFails {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.buffer.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush failed"))
    }
}

#[test]
fn writes_header_for_empty_engine() {
    let engine = Engine::default();

    let output = render(&engine).unwrap();

    assert_eq!(output, "client,available,held,total,locked\n");
}

#[test]
fn writes_single_account_with_expected_columns_and_values() {
    let mut engine = Engine::default();
    deposit(&mut engine, 7, 1, Decimal::new(25, 1));

    let output = render(&engine).unwrap();

    assert_eq!(
        output.lines().next().unwrap(),
        "client,available,held,total,locked"
    );

    assert_eq!(
        parse_rows(&output),
        vec![OutputRow {
            client: 7,
            available: Decimal::new(25, 1),
            held: Decimal::ZERO,
            total: Decimal::new(25, 1),
            locked: false,
        }]
    );
}

#[test]
fn writes_multiple_accounts_regardless_of_hashmap_order() {
    let mut engine = Engine::default();
    deposit(&mut engine, 2, 1, Decimal::TWO);
    deposit(&mut engine, 1, 2, Decimal::ONE);

    let output = render(&engine).unwrap();

    assert_eq!(
        parse_rows(&output),
        vec![
            OutputRow {
                client: 1,
                available: Decimal::ONE,
                held: Decimal::ZERO,
                total: Decimal::ONE,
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
fn writes_negative_available_and_held_balances() {
    let mut engine = Engine::default();
    deposit(&mut engine, 1, 1, Decimal::TWO);
    withdraw(&mut engine, 1, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    let output = render(&engine).unwrap();

    assert_eq!(
        parse_rows(&output),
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
fn writes_locked_accounts_after_chargeback() {
    let mut engine = Engine::default();
    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    chargeback(&mut engine, 1, 1);

    let output = render(&engine).unwrap();

    assert_eq!(
        parse_rows(&output),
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
fn surfaces_io_errors_when_buffered_writes_fail() {
    let engine = Engine::default();

    let result = write_accounts(WriteFails, &engine);

    assert!(matches!(result, Err(Error::Io(_))));
}

#[test]
fn surfaces_io_errors_from_flush() {
    let mut engine = Engine::default();
    deposit(&mut engine, 1, 1, Decimal::ONE);

    let result = write_accounts(FlushFails::default(), &engine);

    assert!(matches!(result, Err(Error::Io(_))));
}
