#[derive(Debug)]
pub enum Error {
    MalformedRecord,

    TxDuplicated,
    TxNotFound,
    TxAmountInvalid,
    TxAmountPrecisionInvalid,
    TxClientMismatch,
    TxStateInvalid,
    TxNotDisputable,
    TxNotResolvable,
    TxNotChargebackable,

    AccountNotFound,
    AccountLocked,
    AccountBalanceUnderflow,
    AccountBalanceOverflow,

    Csv(csv::Error),
    Io(std::io::Error),
}

impl From<csv::Error> for Error {
    fn from(err: csv::Error) -> Self {
        Self::Csv(err)
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
