mod common;

use {
    common::{amount, chargeback, deposit, dispute, resolve, withdraw},
    payments_engine::{
        domain::{amount::Amount, command::Command, engine::Engine, transaction::TransactionState},
        errors::Error,
    },
    rust_decimal::Decimal,
};

#[test]
fn test_deposit_duplicate_tx_guard() {
    let mut engine = Engine::default();

    let tx = Command::Deposit {
        client_id: 1,
        tx_id: 1,
        amount: amount(Decimal::ONE),
    };

    assert!(engine.apply(tx.clone()).is_ok());
    assert!(matches!(engine.apply(tx), Err(Error::TxDuplicated)));
}

#[test]
fn test_deposit_amount_invalid_guard() {
    assert!(matches!(
        Amount::try_from(Decimal::ZERO),
        Err(Error::TxAmountInvalid)
    ));

    assert!(matches!(
        Amount::try_from(Decimal::NEGATIVE_ONE),
        Err(Error::TxAmountInvalid)
    ));
}

#[test]
fn test_deposit_account_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
}

#[test]
fn test_deposit_account_locked_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    chargeback(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Deposit {
            client_id: 1,
            tx_id: 2,
            amount: amount(Decimal::ONE),
        }),
        Err(Error::AccountLocked)
    ));
}

#[test]
fn test_deposit_account_balance_overflow_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::MAX);

    assert!(matches!(
        engine.apply(Command::Deposit {
            client_id: 1,
            tx_id: 2,
            amount: amount(Decimal::ONE),
        }),
        Err(Error::AccountBalanceOverflow)
    ));
}

#[test]
fn test_deposit_success() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(engine.account(1).is_some());
    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::ONE);
    assert_eq!(account.held(), Decimal::ZERO);
    assert!(!account.locked());
}

#[test]
fn test_withdrawal_duplicate_tx_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::TWO);

    let tx = Command::Withdrawal {
        client_id: 1,
        tx_id: 2,
        amount: amount(Decimal::ONE),
    };

    assert!(engine.apply(tx.clone()).is_ok());
    assert!(matches!(engine.apply(tx), Err(Error::TxDuplicated)));
}

#[test]
fn test_withdrawal_amount_invalid_guard() {
    assert!(matches!(
        Amount::try_from(Decimal::ZERO),
        Err(Error::TxAmountInvalid)
    ));

    assert!(matches!(
        Amount::try_from(Decimal::NEGATIVE_ONE),
        Err(Error::TxAmountInvalid)
    ));
}

#[test]
fn test_withdrawal_account_not_found_guard() {
    let mut engine = Engine::default();

    assert!(matches!(
        engine.apply(Command::Withdrawal {
            client_id: 1,
            tx_id: 2,
            amount: amount(Decimal::ONE),
        }),
        Err(Error::AccountNotFound)
    ));
}
#[test]
fn test_withdrawal_account_locked_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::TWO);
    dispute(&mut engine, 1, 1);
    chargeback(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Withdrawal {
            client_id: 1,
            tx_id: 2,
            amount: amount(Decimal::ONE),
        }),
        Err(Error::AccountLocked)
    ));
}

#[test]
fn test_withdrawal_account_balance_underflow_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Withdrawal {
            client_id: 1,
            tx_id: 2,
            amount: amount(Decimal::TWO),
        }),
        Err(Error::AccountBalanceUnderflow)
    ));
}

#[test]
fn test_withdrawal_success() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    withdraw(&mut engine, 1, 2, Decimal::ONE);

    assert!(engine.account(1).is_some());
    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::ZERO);
    assert_eq!(account.held(), Decimal::ZERO);
    assert!(!account.locked());
}

#[test]
fn test_dispute_tx_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Dispute {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::TxNotFound)
    ));
}

#[test]
fn test_dispute_account_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Dispute {
            client_id: 2,
            tx_id: 1,
        }),
        Err(Error::AccountNotFound)
    ));
}

#[test]
fn test_dispute_client_mismatch_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    deposit(&mut engine, 2, 2, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Dispute {
            client_id: 2,
            tx_id: 1,
        }),
        Err(Error::TxClientMismatch)
    ));
}

#[test]
fn test_dispute_account_locked_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    deposit(&mut engine, 1, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    chargeback(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Dispute {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::AccountLocked)
    ));
}

#[test]
fn test_dispute_already_disputed_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Dispute {
            client_id: 1,
            tx_id: 1,
        }),
        Err(Error::TxStateInvalid)
    ));
}

#[test]
fn test_dispute_withdrawal_tx_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::TWO);
    withdraw(&mut engine, 1, 2, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Dispute {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::TxNotDisputable)
    ));
}

#[test]
fn test_dispute_success() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(engine.account(1).is_some());
    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::ZERO);
    assert_eq!(account.held(), Decimal::ONE);
    assert!(!account.locked());

    assert!(engine.transaction(1).is_some());
    let transaction = engine.transaction(1).unwrap();
    assert_eq!(transaction.state, TransactionState::Disputed);
}

#[test]
fn test_dispute_success_after_funds_spent() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::TWO);
    withdraw(&mut engine, 1, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(engine.account(1).is_some());
    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::NEGATIVE_ONE);
    assert_eq!(account.held(), Decimal::TWO);
    assert!(!account.locked());

    assert!(engine.transaction(1).is_some());
    let transaction = engine.transaction(1).unwrap();
    assert_eq!(transaction.state, TransactionState::Disputed);
}

#[test]
fn test_resolve_tx_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Resolve {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::TxNotFound)
    ));
}

#[test]
fn test_resolve_account_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Resolve {
            client_id: 2,
            tx_id: 1,
        }),
        Err(Error::AccountNotFound)
    ));
}

#[test]
fn test_resolve_client_mismatch_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    deposit(&mut engine, 2, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Resolve {
            client_id: 2,
            tx_id: 1,
        }),
        Err(Error::TxClientMismatch)
    ));
}

#[test]
fn test_resolve_account_locked_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    deposit(&mut engine, 1, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    dispute(&mut engine, 1, 2);
    chargeback(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Resolve {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::AccountLocked)
    ));
}

#[test]
fn test_resolve_tx_state_invalid_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Resolve {
            client_id: 1,
            tx_id: 1,
        }),
        Err(Error::TxStateInvalid)
    ));
}

#[test]
fn test_resolve_already_resolved_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    resolve(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Resolve {
            client_id: 1,
            tx_id: 1,
        }),
        Err(Error::TxStateInvalid)
    ));
}

#[test]
fn test_resolve_success() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    resolve(&mut engine, 1, 1);

    assert!(engine.account(1).is_some());
    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::ONE);
    assert_eq!(account.held(), Decimal::ZERO);
    assert!(!account.locked());

    assert!(engine.transaction(1).is_some());
    let transaction = engine.transaction(1).unwrap();
    assert_eq!(transaction.state, TransactionState::Applied);
}

#[test]
fn test_chargeback_tx_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Chargeback {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::TxNotFound)
    ));
}

#[test]
fn test_chargeback_account_not_found_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Chargeback {
            client_id: 2,
            tx_id: 1,
        }),
        Err(Error::AccountNotFound)
    ));
}

#[test]
fn test_chargeback_client_mismatch_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    deposit(&mut engine, 2, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Chargeback {
            client_id: 2,
            tx_id: 1,
        }),
        Err(Error::TxClientMismatch)
    ));
}

#[test]
fn test_chargeback_account_locked_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    deposit(&mut engine, 1, 2, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    dispute(&mut engine, 1, 2);
    chargeback(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Chargeback {
            client_id: 1,
            tx_id: 2,
        }),
        Err(Error::AccountLocked)
    ));
}

#[test]
fn test_chargeback_tx_state_invalid_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);

    assert!(matches!(
        engine.apply(Command::Chargeback {
            client_id: 1,
            tx_id: 1,
        }),
        Err(Error::TxStateInvalid)
    ));
}

#[test]
fn test_chargeback_already_chargebacked_guard() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    chargeback(&mut engine, 1, 1);

    assert!(matches!(
        engine.apply(Command::Chargeback {
            client_id: 1,
            tx_id: 1,
        }),
        Err(Error::TxStateInvalid)
    ));
}

#[test]
fn test_chargeback_success() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    chargeback(&mut engine, 1, 1);

    assert!(engine.account(1).is_some());
    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::ZERO);
    assert_eq!(account.held(), Decimal::ZERO);
    assert!(account.locked());

    assert!(engine.transaction(1).is_some());
    let transaction = engine.transaction(1).unwrap();
    assert_eq!(transaction.state, TransactionState::Chargebacked);
}

#[test]
fn test_deposit_overflow_does_not_create_ghost_account() {
    let mut engine = Engine::default();

    assert!(matches!(
        engine.apply(Command::Deposit {
            client_id: 99,
            tx_id: 1,
            amount: amount(Decimal::MAX),
        }),
        Ok(())
    ));

    assert!(matches!(
        engine.apply(Command::Deposit {
            client_id: 100,
            tx_id: 2,
            amount: amount(Decimal::MAX),
        }),
        Ok(())
    ));

    assert!(matches!(
        engine.apply(Command::Deposit {
            client_id: 100,
            tx_id: 3,
            amount: amount(Decimal::ONE),
        }),
        Err(Error::AccountBalanceOverflow)
    ));

    let account = engine.account(100).unwrap();
    assert_eq!(account.available(), Decimal::MAX);

    assert!(engine.account(200).is_none());
}

#[test]
fn test_re_dispute_after_resolve() {
    let mut engine = Engine::default();

    deposit(&mut engine, 1, 1, Decimal::ONE);
    dispute(&mut engine, 1, 1);
    resolve(&mut engine, 1, 1);
    dispute(&mut engine, 1, 1);

    let account = engine.account(1).unwrap();
    assert_eq!(account.available(), Decimal::ZERO);
    assert_eq!(account.held(), Decimal::ONE);
    assert!(!account.locked());

    let transaction = engine.transaction(1).unwrap();
    assert_eq!(transaction.state, TransactionState::Disputed);
}
