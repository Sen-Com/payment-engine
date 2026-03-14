use {crate::errors::Error, rust_decimal::Decimal};

#[derive(Debug, Clone, Copy)]
pub struct Amount(Decimal);

impl Amount {
    pub const MAX_SCALE: u32 = 4;
}

impl TryFrom<Decimal> for Amount {
    type Error = Error;

    fn try_from(value: Decimal) -> Result<Self, Self::Error> {
        let value = value.normalize();
        if value.scale() > Self::MAX_SCALE {
            return Err(Error::TxAmountPrecisionInvalid);
        }

        if value <= Decimal::ZERO {
            return Err(Error::TxAmountInvalid);
        }

        Ok(Self(value))
    }
}

impl From<Amount> for Decimal {
    fn from(amount: Amount) -> Self {
        amount.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_more_than_four_fractional_digits() {
        assert!(matches!(
            Amount::try_from(Decimal::new(123456, 5)),
            Err(Error::TxAmountPrecisionInvalid)
        ));
    }

    #[test]
    fn normalizes_trailing_zeros() {
        let amount = Amount::try_from(Decimal::new(123000, 5)).unwrap();
        assert_eq!(Decimal::from(amount), Decimal::new(123, 2));
    }

    #[test]
    fn rejects_non_positive_values() {
        assert!(matches!(
            Amount::try_from(Decimal::ZERO),
            Err(Error::TxAmountInvalid)
        ));
        assert!(matches!(
            Amount::try_from(Decimal::NEGATIVE_ONE),
            Err(Error::TxAmountInvalid)
        ));
    }
}
