use crate::domain::amount::Amount;

#[derive(Debug, Clone)]
pub enum Command {
    Deposit {
        client_id: u16,
        tx_id: u32,
        amount: Amount,
    },
    Withdrawal {
        client_id: u16,
        tx_id: u32,
        amount: Amount,
    },
    Dispute {
        client_id: u16,
        tx_id: u32,
    },
    Resolve {
        client_id: u16,
        tx_id: u32,
    },
    Chargeback {
        client_id: u16,
        tx_id: u32,
    },
}
