use crate::error::DomainError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    amount: Decimal,
    currency: &'static str,
}

impl Money {
    pub fn new(amount: Decimal, currency: &'static str) -> Self {
        Self { amount, currency }
    }

    pub fn zero(currency: &'static str) -> Self {
        Self {
            amount: Decimal::ZERO,
            currency,
        }
    }

    pub fn amount(&self) -> Decimal {
        self.amount
    }

    pub fn currency(&self) -> &str {
        self.currency
    }
}

impl Add for Money {
    type Output = Result<Money, DomainError>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.currency != rhs.currency {
            return Err(DomainError::CurrencyMismatch {
                expected: self.currency.to_string(),
                actual: rhs.currency.to_string(),
            });
        }
        Ok(Money {
            amount: self.amount + rhs.amount,
            currency: self.currency,
        })
    }
}

impl Sub for Money {
    type Output = Result<Money, DomainError>;

    fn sub(self, rhs: Self) -> Self::Output {
        if self.currency != rhs.currency {
            return Err(DomainError::CurrencyMismatch {
                expected: self.currency.to_string(),
                actual: rhs.currency.to_string(),
            });
        }
        Ok(Money {
            amount: self.amount - rhs.amount,
            currency: self.currency,
        })
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_money_addition() {
        let m1 = Money::new(dec!(100), "USD");
        let m2 = Money::new(dec!(50), "USD");
        let sum = (m1 + m2).unwrap();
        assert_eq!(sum.amount(), dec!(150));
        assert_eq!(sum.currency(), "USD");
    }

    #[test]
    fn test_money_currency_mismatch() {
        let m1 = Money::new(dec!(100), "USD");
        let m2 = Money::new(dec!(50), "EUR");
        assert!(matches!(m1 + m2, Err(DomainError::CurrencyMismatch { .. })));
    }
}
