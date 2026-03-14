use rust_decimal::Decimal;

use crate::{domain::amount::Amount, errors::Error};

#[derive(Debug, Clone, Copy)]
pub struct Account {
    available: Decimal,
    held: Decimal,
    locked: bool,
}

impl Account {
    fn new(available: Decimal, held: Decimal, locked: bool) -> Self {
        Self {
            available,
            held,
            locked,
        }
    }

    fn require_unlocked(&self) -> Result<(), Error> {
        if self.locked {
            return Err(Error::AccountLocked);
        }
        Ok(())
    }

    pub(crate) fn deposit(&mut self, amount: Amount) -> Result<(), Error> {
        let amount: Decimal = amount.into();
        self.require_unlocked()?;

        self.available = self
            .available
            .checked_add(amount)
            .ok_or(Error::AccountBalanceOverflow)?;
        Ok(())
    }

    pub(crate) fn withdraw(&mut self, amount: Amount) -> Result<(), Error> {
        self.require_unlocked()?;

        if self.available < amount.into() {
            return Err(Error::AccountBalanceUnderflow);
        }

        self.available = self
            .available
            .checked_sub(amount.into())
            .ok_or(Error::AccountBalanceUnderflow)?;
        Ok(())
    }

    pub(crate) fn hold(&mut self, amount: Amount) -> Result<(), Error> {
        self.require_unlocked()?;

        let next_available = self
            .available
            .checked_sub(amount.into())
            .ok_or(Error::AccountBalanceUnderflow)?;

        let next_held = self
            .held
            .checked_add(amount.into())
            .ok_or(Error::AccountBalanceOverflow)?;

        self.available = next_available;
        self.held = next_held;

        Ok(())
    }

    pub(crate) fn release(&mut self, amount: Amount) -> Result<(), Error> {
        self.require_unlocked()?;

        if self.held < amount.into() {
            return Err(Error::AccountBalanceUnderflow);
        }

        let next_available = self
            .available
            .checked_add(amount.into())
            .ok_or(Error::AccountBalanceOverflow)?;

        let next_held = self
            .held
            .checked_sub(amount.into())
            .ok_or(Error::AccountBalanceUnderflow)?;

        self.available = next_available;
        self.held = next_held;

        Ok(())
    }

    pub(crate) fn chargeback(&mut self, amount: Amount) -> Result<(), Error> {
        self.require_unlocked()?;

        if self.held < amount.into() {
            return Err(Error::AccountBalanceUnderflow);
        }

        let next_held = self
            .held
            .checked_sub(amount.into())
            .ok_or(Error::AccountBalanceUnderflow)?;

        self.held = next_held;
        self.locked = true;

        Ok(())
    }

    pub fn total(&self) -> Result<Decimal, Error> {
        self.available
            .checked_add(self.held)
            .ok_or(Error::AccountBalanceOverflow)
    }

    pub fn available(&self) -> Decimal {
        self.available
    }

    pub fn held(&self) -> Decimal {
        self.held
    }

    pub fn locked(&self) -> bool {
        self.locked
    }
}

impl Default for Account {
    fn default() -> Self {
        Self::new(Decimal::ZERO, Decimal::ZERO, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_release_balance_underflow_guard() {
        let mut account = Account::new(Decimal::ZERO, Decimal::ZERO, false);

        assert!(matches!(
            account.release(Amount::try_from(Decimal::ONE).unwrap()),
            Err(Error::AccountBalanceUnderflow)
        ));
    }

    #[test]
    fn test_release_balance_overflow_guard() {
        let mut account = Account::new(Decimal::MAX, Decimal::ONE, false);

        assert!(matches!(
            account.release(Amount::try_from(Decimal::ONE).unwrap()),
            Err(Error::AccountBalanceOverflow)
        ));
    }

    #[test]
    fn test_chargeback_balance_underflow_guard() {
        let mut account = Account::new(Decimal::ZERO, Decimal::ZERO, false);

        assert!(matches!(
            account.chargeback(Amount::try_from(Decimal::ONE).unwrap()),
            Err(Error::AccountBalanceUnderflow)
        ));
    }
}
