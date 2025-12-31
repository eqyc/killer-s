//! 货币金额值对象
//!
//! 提供高精度的货币计算支持，避免浮点数精度问题。
//! 使用 Decimal 类型确保财务计算的准确性。

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Mul, Sub};
use thiserror::Error;

/// 货币金额错误
#[derive(Error, Debug)]
pub enum MoneyError {
    /// 货币不匹配
    #[error("货币类型不匹配: {0} 与 {1}")]
    CurrencyMismatch(String, String),
    /// 金额为负
    #[error("金额不能为负: {0}")]
    NegativeAmount(String),
    /// 解析错误
    #[error("金额解析错误: {0}")]
    ParseError(String),
}

/// 货币金额值对象
///
/// 封装金额和货币代码，提供类型安全的货币运算。
/// 内部使用 `Decimal` 确保财务计算精度。
///
/// # 示例
/// ```
/// use financial_service::domain::value_objects::Money;
/// use rust_decimal_macros::dec;
///
/// let amount = Money::new(dec!(1000.00), "CNY");
/// let tax = Money::new(dec!(60.00), "CNY");
/// let total = amount.add(&tax).unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    /// 金额（高精度十进制）
    amount: Decimal,
    /// ISO 4217 货币代码
    currency_code: String,
}

impl Money {
    /// 创建新的货币金额
    ///
    /// # 参数
    /// * `amount` - 金额
    /// * `currency_code` - ISO 4217 货币代码（如 CNY, USD, EUR）
    pub fn new(amount: Decimal, currency_code: impl Into<String>) -> Self {
        Self {
            amount,
            currency_code: currency_code.into().to_uppercase(),
        }
    }

    /// 创建零金额
    ///
    /// # 参数
    /// * `currency_code` - ISO 4217 货币代码
    pub fn zero(currency_code: impl Into<String>) -> Self {
        Self::new(Decimal::ZERO, currency_code)
    }

    /// 从字符串解析金额
    ///
    /// # 参数
    /// * `amount_str` - 金额字符串
    /// * `currency_code` - 货币代码
    pub fn parse(amount_str: &str, currency_code: impl Into<String>) -> Result<Self, MoneyError> {
        let amount = amount_str
            .parse::<Decimal>()
            .map_err(|e| MoneyError::ParseError(e.to_string()))?;
        Ok(Self::new(amount, currency_code))
    }

    /// 获取金额
    pub fn amount(&self) -> Decimal {
        self.amount
    }

    /// 获取货币代码
    pub fn currency_code(&self) -> &str {
        &self.currency_code
    }

    /// 是否为零
    pub fn is_zero(&self) -> bool {
        self.amount.is_zero()
    }

    /// 是否为正数
    pub fn is_positive(&self) -> bool {
        self.amount.is_sign_positive() && !self.amount.is_zero()
    }

    /// 是否为负数
    pub fn is_negative(&self) -> bool {
        self.amount.is_sign_negative()
    }

    /// 取绝对值
    pub fn abs(&self) -> Self {
        Self::new(self.amount.abs(), &self.currency_code)
    }

    /// 取负值
    pub fn negate(&self) -> Self {
        Self::new(-self.amount, &self.currency_code)
    }

    /// 四舍五入到指定小数位
    ///
    /// # 参数
    /// * `dp` - 小数位数
    pub fn round(&self, dp: u32) -> Self {
        Self::new(self.amount.round_dp(dp), &self.currency_code)
    }

    /// 加法运算
    ///
    /// # 错误
    /// 如果货币类型不匹配，返回错误
    pub fn add(&self, other: &Money) -> Result<Self, MoneyError> {
        if self.currency_code != other.currency_code {
            return Err(MoneyError::CurrencyMismatch(
                self.currency_code.clone(),
                other.currency_code.clone(),
            ));
        }
        Ok(Self::new(self.amount + other.amount, &self.currency_code))
    }

    /// 减法运算
    ///
    /// # 错误
    /// 如果货币类型不匹配，返回错误
    pub fn subtract(&self, other: &Money) -> Result<Self, MoneyError> {
        if self.currency_code != other.currency_code {
            return Err(MoneyError::CurrencyMismatch(
                self.currency_code.clone(),
                other.currency_code.clone(),
            ));
        }
        Ok(Self::new(self.amount - other.amount, &self.currency_code))
    }

    /// 乘以数量
    ///
    /// # 参数
    /// * `multiplier` - 乘数
    pub fn multiply(&self, multiplier: Decimal) -> Self {
        Self::new(self.amount * multiplier, &self.currency_code)
    }

    /// 乘以百分比
    ///
    /// # 参数
    /// * `percentage` - 百分比（如 10.0 表示 10%）
    pub fn multiply_percentage(&self, percentage: Decimal) -> Self {
        let multiplier = percentage / Decimal::from(100);
        self.multiply(multiplier)
    }

    /// 除以数量
    ///
    /// # 参数
    /// * `divisor` - 除数
    pub fn divide(&self, divisor: Decimal) -> Self {
        Self::new(self.amount / divisor, &self.currency_code)
    }

    /// 转换为字符串（格式：金额 货币代码）
    pub fn to_display_string(&self) -> String {
        format!("{:.2} {}", self.amount, self.currency_code)
    }
}

impl Default for Money {
    fn default() -> Self {
        Self::zero("CNY")
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency_code)
    }
}

impl Add for Money {
    type Output = Result<Self, MoneyError>;

    fn add(self, rhs: Self) -> Self::Output {
        Money::add(&self, &rhs)
    }
}

impl Sub for Money {
    type Output = Result<Self, MoneyError>;

    fn sub(self, rhs: Self) -> Self::Output {
        Money::subtract(&self, &rhs)
    }
}

impl Mul<Decimal> for Money {
    type Output = Self;

    fn mul(self, rhs: Decimal) -> Self::Output {
        self.multiply(rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new() {
        let money = Money::new(dec!(100.00), "CNY");
        assert_eq!(money.amount(), dec!(100.00));
        assert_eq!(money.currency_code(), "CNY");
    }

    #[test]
    fn test_zero() {
        let money = Money::zero("USD");
        assert!(money.is_zero());
        assert_eq!(money.currency_code(), "USD");
    }

    #[test]
    fn test_add() {
        let a = Money::new(dec!(100.00), "CNY");
        let b = Money::new(dec!(50.00), "CNY");
        let result = Money::add(&a, &b).unwrap();
        assert_eq!(result.amount(), dec!(150.00));
    }

    #[test]
    fn test_add_currency_mismatch() {
        let a = Money::new(dec!(100.00), "CNY");
        let b = Money::new(dec!(50.00), "USD");
        let result = Money::add(&a, &b);
        assert!(matches!(result, Err(MoneyError::CurrencyMismatch(_, _))));
    }

    #[test]
    fn test_subtract() {
        let a = Money::new(dec!(100.00), "CNY");
        let b = Money::new(dec!(30.00), "CNY");
        let result = Money::subtract(&a, &b).unwrap();
        assert_eq!(result.amount(), dec!(70.00));
    }

    #[test]
    fn test_multiply() {
        let money = Money::new(dec!(100.00), "CNY");
        let result = money.multiply(dec!(3));
        assert_eq!(result.amount(), dec!(300.00));
    }

    #[test]
    fn test_multiply_percentage() {
        let money = Money::new(dec!(100.00), "CNY");
        let result = money.multiply_percentage(dec!(10));
        assert_eq!(result.amount(), dec!(10.00));
    }

    #[test]
    fn test_round() {
        let money = Money::new(dec!(100.456), "CNY");
        let rounded = money.round(2);
        assert_eq!(rounded.amount(), dec!(100.46));
    }

    #[test]
    fn test_serialization() {
        let money = Money::new(dec!(123.45), "CNY");
        let json = serde_json::to_string(&money).unwrap();
        let deserialized: Money = serde_json::from_str(&json).unwrap();
        assert_eq!(money, deserialized);
    }

    #[test]
    fn test_display() {
        let money = Money::new(dec!(1234.56), "CNY");
        assert_eq!(format!("{}", money), "1234.56 CNY");
    }
}
