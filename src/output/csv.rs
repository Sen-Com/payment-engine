use rust_decimal::Decimal;

use crate::{domain::engine::Engine, errors::Error};

const HEADERS: [&str; 5] = ["client", "available", "held", "total", "locked"];

#[derive(serde::Serialize)]
pub struct Record {
    client: u16,
    available: Decimal,
    held: Decimal,
    total: Decimal,
    locked: bool,
}

pub fn write_accounts<W: std::io::Write>(writer: W, engine: &Engine) -> Result<(), Error> {
    let mut csv_writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(writer);

    csv_writer.write_record(HEADERS)?;

    for (client_id, account) in engine.accounts() {
        let record: Record = Record {
            client: client_id,
            available: account.available(),
            held: account.held(),
            total: account.total()?,
            locked: account.locked(),
        };
        csv_writer.serialize(record)?;
    }

    csv_writer.flush()?;
    Ok(())
}
