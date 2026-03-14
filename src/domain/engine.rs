use {
    crate::{
        domain::{
            account::Account,
            command::Command,
            transaction::{Transaction, TransactionKind, TransactionState},
        },
        errors::Error,
    },
    std::collections::HashMap,
};

pub struct Engine {
    accounts: HashMap<u16, Account>,
    transactions: HashMap<u32, Transaction>,
}

impl Engine {
    fn new(accounts: HashMap<u16, Account>, transactions: HashMap<u32, Transaction>) -> Self {
        Self {
            accounts,
            transactions,
        }
    }
    pub fn apply(&mut self, command: Command) -> Result<(), Error> {
        match command {
            Command::Deposit {
                client_id,
                tx_id,
                amount,
            } => {
                if self.transactions.contains_key(&tx_id) {
                    return Err(Error::TxDuplicated);
                }

                match self.accounts.get_mut(&client_id) {
                    Some(account) => account.deposit(amount)?,
                    None => {
                        let mut account = Account::default();
                        account.deposit(amount)?;
                        self.accounts.insert(client_id, account);
                    }
                }

                self.transactions.insert(
                    tx_id,
                    Transaction {
                        tx_id,
                        client_id,
                        amount,
                        kind: TransactionKind::Deposit,
                        state: TransactionState::Applied,
                    },
                );

                Ok(())
            }
            Command::Withdrawal {
                client_id,
                tx_id,
                amount,
            } => {
                if self.transactions.contains_key(&tx_id) {
                    return Err(Error::TxDuplicated);
                }

                let account = self
                    .accounts
                    .get_mut(&client_id)
                    .ok_or(Error::AccountNotFound)?;

                account.withdraw(amount)?;

                self.transactions.insert(
                    tx_id,
                    Transaction {
                        tx_id,
                        client_id,
                        amount,
                        kind: TransactionKind::Withdrawal,
                        state: TransactionState::Applied,
                    },
                );

                Ok(())
            }
            Command::Dispute { client_id, tx_id } => {
                let disputed_tx = self.transactions.get_mut(&tx_id).ok_or(Error::TxNotFound)?;

                let account = self
                    .accounts
                    .get_mut(&client_id)
                    .ok_or(Error::AccountNotFound)?;

                if disputed_tx.client_id != client_id {
                    return Err(Error::TxClientMismatch);
                }

                if disputed_tx.state != TransactionState::Applied {
                    return Err(Error::TxStateInvalid);
                }

                if disputed_tx.kind != TransactionKind::Deposit {
                    return Err(Error::TxNotDisputable);
                }

                account.hold(disputed_tx.amount)?;
                disputed_tx.state = TransactionState::Disputed;
                Ok(())
            }
            Command::Resolve { client_id, tx_id } => {
                let resolved_tx = self.transactions.get_mut(&tx_id).ok_or(Error::TxNotFound)?;

                let account = self
                    .accounts
                    .get_mut(&client_id)
                    .ok_or(Error::AccountNotFound)?;

                if resolved_tx.client_id != client_id {
                    return Err(Error::TxClientMismatch);
                }

                if resolved_tx.state != TransactionState::Disputed {
                    return Err(Error::TxStateInvalid);
                }

                if resolved_tx.kind != TransactionKind::Deposit {
                    return Err(Error::TxNotResolvable);
                }

                account.release(resolved_tx.amount)?;

                resolved_tx.state = TransactionState::Applied;
                Ok(())
            }

            Command::Chargeback { client_id, tx_id } => {
                let chargeback_tx = self.transactions.get_mut(&tx_id).ok_or(Error::TxNotFound)?;

                let account = self
                    .accounts
                    .get_mut(&client_id)
                    .ok_or(Error::AccountNotFound)?;

                if chargeback_tx.client_id != client_id {
                    return Err(Error::TxClientMismatch);
                }

                if chargeback_tx.state != TransactionState::Disputed {
                    return Err(Error::TxStateInvalid);
                }

                if chargeback_tx.kind != TransactionKind::Deposit {
                    return Err(Error::TxNotChargebackable);
                }

                account.chargeback(chargeback_tx.amount)?;

                chargeback_tx.state = TransactionState::Chargebacked;
                Ok(())
            }
        }
    }

    pub fn account(&self, client_id: u16) -> Option<&Account> {
        self.accounts.get(&client_id)
    }

    pub fn transaction(&self, tx_id: u32) -> Option<&Transaction> {
        self.transactions.get(&tx_id)
    }

    pub fn accounts(&self) -> impl Iterator<Item = (u16, &Account)> {
        self.accounts
            .iter()
            .map(|(client_id, account)| (*client_id, account))
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(HashMap::new(), HashMap::new())
    }
}
