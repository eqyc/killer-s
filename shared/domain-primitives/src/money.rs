//! 货币金额值对象
//!
//! 提供类型安全的货币金额表示，
//! 确保不同币种之间不能直接运算。

use crate::error::DomainError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Sub};

/// 货币金额
///
/// 不可变值对象，表示特定币种的金额。
/// 支持同币种的加减运算，自动检测币种不匹配。
///
/// # 示例
/// ```ignore
/// let price = Money::new(dec!(100.00), "CNY");
/// let tax = Money::new(dec!(13.00), "CNY");
/// let total = (price + tax).unwrap();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    /// 金额数值
    amount: Decimal,
    /// 币种代码（ISO 4217）
    currency: &'static str,
}

impl Money {
    /// 创建货币金额
    ///
    /// # 参数
    /// * `amount` - 金额数值
    /// * `currency` - 币种代码（如 "CNY", "USD"）
    pub fn new(amount: Decimal, currency: &'static str) -> Self {
        Self { amount, currency }
    }

    /// 创建零金额
    ///
    /// # 参数
    /// * `currency` - 币种代码
    pub fn zero(currency: &'static str) -> Self {
        Self {
            amount: Decimal::ZERO,
            currency,
        }
    }

    /// 获取金额数值
    pub fn amount(&self) -> Decimal {
        self.amount
    }

    /// 获取币种代码
    pub fn currency(&self) -> &str {
        self.currency
    }
}

/// 货币加法运算
///
/// 仅允许同币种相加，否则返回 `CurrencyMismatch` 错误。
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

/// 货币减法运算
///
/// 仅允许同币种相减，否则返回 `CurrencyMismatch` 错误。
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

/// 单元测试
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
