use {
    crate::{
        domain::{amount::Amount, command::Command},
        errors::Error,
    },
    rust_decimal::Decimal,
    serde::Deserialize,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RecordKind {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, serde::Deserialize)]
pub struct Record {
    #[serde(rename = "type")]
    kind: RecordKind,
    client: u16,
    tx: u32,
    amount: Option<Decimal>,
}

impl TryFrom<Record> for Command {
    type Error = Error;
    fn try_from(record: Record) -> Result<Self, Self::Error> {
        match record.kind {
            RecordKind::Deposit => Ok(Command::Deposit {
                client_id: record.client,
                tx_id: record.tx,
                amount: Amount::try_from(record.amount.ok_or(Error::MalformedRecord)?)?,
            }),
            RecordKind::Withdrawal => Ok(Command::Withdrawal {
                client_id: record.client,
                tx_id: record.tx,
                amount: Amount::try_from(record.amount.ok_or(Error::MalformedRecord)?)?,
            }),
            RecordKind::Dispute => {
                if record.amount.is_some() {
                    return Err(Error::MalformedRecord);
                }
                Ok(Command::Dispute {
                    client_id: record.client,
                    tx_id: record.tx,
                })
            }
            RecordKind::Resolve => {
                if record.amount.is_some() {
                    return Err(Error::MalformedRecord);
                }
                Ok(Command::Resolve {
                    client_id: record.client,
                    tx_id: record.tx,
                })
            }
            RecordKind::Chargeback => {
                if record.amount.is_some() {
                    return Err(Error::MalformedRecord);
                }
                Ok(Command::Chargeback {
                    client_id: record.client,
                    tx_id: record.tx,
                })
            }
        }
    }
}
