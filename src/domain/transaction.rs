use crate::domain::amount::Amount;

#[derive(Debug, Clone)]
pub struct Transaction {
    pub tx_id: u32,
    pub client_id: u16,
    pub amount: Amount,
    pub kind: TransactionKind,
    pub state: TransactionState,
}
#[derive(Debug, Clone, PartialEq)]
pub enum TransactionKind {
    Deposit,
    Withdrawal,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransactionState {
    Applied,
    Disputed,
    Chargebacked,
}
