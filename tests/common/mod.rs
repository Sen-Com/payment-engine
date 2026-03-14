#![allow(dead_code)]

use {
    payments_engine::domain::{amount::Amount, command::Command, engine::Engine},
    rust_decimal::Decimal,
};

pub fn amount(value: Decimal) -> Amount {
    Amount::try_from(value).unwrap()
}

pub fn deposit(engine: &mut Engine, client_id: u16, tx_id: u32, value: Decimal) {
    assert!(
        engine
            .apply(Command::Deposit {
                client_id,
                tx_id,
                amount: amount(value),
            })
            .is_ok()
    );
}

pub fn withdraw(engine: &mut Engine, client_id: u16, tx_id: u32, value: Decimal) {
    assert!(
        engine
            .apply(Command::Withdrawal {
                client_id,
                tx_id,
                amount: amount(value),
            })
            .is_ok()
    );
}

pub fn dispute(engine: &mut Engine, client_id: u16, tx_id: u32) {
    assert!(engine.apply(Command::Dispute { client_id, tx_id }).is_ok());
}

pub fn resolve(engine: &mut Engine, client_id: u16, tx_id: u32) {
    assert!(engine.apply(Command::Resolve { client_id, tx_id }).is_ok());
}

pub fn chargeback(engine: &mut Engine, client_id: u16, tx_id: u32) {
    assert!(
        engine
            .apply(Command::Chargeback { client_id, tx_id })
            .is_ok()
    );
}
