use {
    payments_engine::{domain::command::Command, errors::Error, input::csv::Record},
    rust_decimal::Decimal,
};

fn reader(input: &str) -> csv::Reader<&[u8]> {
    csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(input.as_bytes())
}

fn deserialize_record(input: &str) -> Result<Record, csv::Error> {
    let mut reader = reader(input);
    reader.deserialize().next().unwrap()
}

fn deserialize_command(input: &str) -> Result<Command, Error> {
    let record = deserialize_record(input).unwrap();
    Command::try_from(record)
}

#[test]
fn parses_deposit_command() {
    let command = deserialize_command("type,client,tx,amount\ndeposit,1,2,1.0\n").unwrap();

    match command {
        Command::Deposit {
            client_id,
            tx_id,
            amount,
        } => {
            let amount: Decimal = amount.into();
            assert_eq!(client_id, 1);
            assert_eq!(tx_id, 2);
            assert_eq!(amount, Decimal::ONE);
        }
        other => panic!("expected deposit command, got {other:?}"),
    }
}

#[test]
fn parses_withdrawal_command() {
    let command = deserialize_command("type,client,tx,amount\nwithdrawal,7,9,2.5\n").unwrap();

    match command {
        Command::Withdrawal {
            client_id,
            tx_id,
            amount,
        } => {
            let amount: Decimal = amount.into();
            assert_eq!(client_id, 7);
            assert_eq!(tx_id, 9);
            assert_eq!(amount, Decimal::new(25, 1));
        }
        other => panic!("expected withdrawal command, got {other:?}"),
    }
}

#[test]
fn parses_deposit_command_with_exactly_four_fractional_digits() {
    let command = deserialize_command("type,client,tx,amount\ndeposit,1,2,1.2345\n").unwrap();

    match command {
        Command::Deposit {
            client_id,
            tx_id,
            amount,
        } => {
            let amount: Decimal = amount.into();
            assert_eq!(client_id, 1);
            assert_eq!(tx_id, 2);
            assert_eq!(amount, Decimal::new(12345, 4));
        }
        other => panic!("expected deposit command, got {other:?}"),
    }
}

#[test]
fn parses_withdrawal_command_with_smallest_supported_positive_amount() {
    let command = deserialize_command("type,client,tx,amount\nwithdrawal,7,9,0.0001\n").unwrap();

    match command {
        Command::Withdrawal {
            client_id,
            tx_id,
            amount,
        } => {
            let amount: Decimal = amount.into();
            assert_eq!(client_id, 7);
            assert_eq!(tx_id, 9);
            assert_eq!(amount, Decimal::new(1, 4));
        }
        other => panic!("expected withdrawal command, got {other:?}"),
    }
}

#[test]
fn parses_dispute_command_with_empty_amount_column() {
    let command = deserialize_command("type,client,tx,amount\ndispute,1,3,\n").unwrap();

    assert!(matches!(
        command,
        Command::Dispute {
            client_id: 1,
            tx_id: 3
        }
    ));
}

#[test]
fn parses_resolve_command_with_empty_amount_column() {
    let command = deserialize_command("type,client,tx,amount\nresolve,2,4,\n").unwrap();

    assert!(matches!(
        command,
        Command::Resolve {
            client_id: 2,
            tx_id: 4
        }
    ));
}

#[test]
fn parses_chargeback_command_with_empty_amount_column() {
    let command = deserialize_command("type,client,tx,amount\nchargeback,5,8,\n").unwrap();

    assert!(matches!(
        command,
        Command::Chargeback {
            client_id: 5,
            tx_id: 8
        }
    ));
}

#[test]
fn rejects_dispute_command_with_non_empty_amount_column() {
    let result = deserialize_command("type,client,tx,amount\ndispute,1,3,1.0\n");

    assert!(matches!(result, Err(Error::MalformedRecord)));
}

#[test]
fn rejects_resolve_command_with_non_empty_amount_column() {
    let result = deserialize_command("type,client,tx,amount\nresolve,2,4,1.0\n");

    assert!(matches!(result, Err(Error::MalformedRecord)));
}

#[test]
fn rejects_chargeback_command_with_non_empty_amount_column() {
    let result = deserialize_command("type,client,tx,amount\nchargeback,5,8,1.0\n");

    assert!(matches!(result, Err(Error::MalformedRecord)));
}

#[test]
fn trims_headers_and_fields_before_command_creation() {
    let command =
        deserialize_command(" type , client , tx , amount \n deposit , 1 , 2 , 1.0 \n").unwrap();

    match command {
        Command::Deposit {
            client_id,
            tx_id,
            amount,
        } => {
            let amount: Decimal = amount.into();
            assert_eq!(client_id, 1);
            assert_eq!(tx_id, 2);
            assert_eq!(amount, Decimal::ONE);
        }
        other => panic!("expected deposit command, got {other:?}"),
    }
}

#[test]
fn uses_header_names_instead_of_column_positions() {
    let command = deserialize_command("tx,amount,type,client\n11,3.5,deposit,9\n").unwrap();

    match command {
        Command::Deposit {
            client_id,
            tx_id,
            amount,
        } => {
            let amount: Decimal = amount.into();
            assert_eq!(client_id, 9);
            assert_eq!(tx_id, 11);
            assert_eq!(amount, Decimal::new(35, 1));
        }
        other => panic!("expected deposit command, got {other:?}"),
    }
}

#[test]
fn rejects_unknown_transaction_kind_during_csv_deserialization() {
    let result = deserialize_record("type,client,tx,amount\nbanana,1,2,1.0\n");

    assert!(result.is_err());
}

#[test]
fn rejects_invalid_decimal_during_csv_deserialization() {
    let result = deserialize_record("type,client,tx,amount\ndeposit,1,2,abc\n");

    assert!(result.is_err());
}

#[test]
fn rejects_missing_amount_for_deposit_at_command_boundary() {
    let result = deserialize_command("type,client,tx,amount\ndeposit,1,2,\n");

    assert!(matches!(result, Err(Error::MalformedRecord)));
}

#[test]
fn rejects_missing_amount_for_withdrawal_at_command_boundary() {
    let result = deserialize_command("type,client,tx,amount\nwithdrawal,1,2,\n");

    assert!(matches!(result, Err(Error::MalformedRecord)));
}

#[test]
fn rejects_missing_type_header_during_csv_deserialization() {
    let result = deserialize_record("kind,client,tx,amount\ndeposit,1,2,1.0\n");

    assert!(result.is_err());
}

#[test]
fn rejects_short_records_missing_the_amount_column() {
    let result = deserialize_record("type,client,tx,amount\ndispute,1,2\n");

    assert!(result.is_err());
}
