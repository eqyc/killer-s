//! 数量值对象
//!
//! 提供高精度的数量计算支持，包含数量和计量单位。

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Mul, Sub};
use thiserror::Error;

/// 数量错误
#[derive(Error, Debug)]
pub enum QuantityError {
    /// 计量单位不匹配
    #[error("计量单位不匹配: {0} 与 {1}")]
    UnitMismatch(String, String),
    /// 数量为负
    #[error("数量不能为负: {0}")]
    NegativeQuantity(String),
    /// 解析错误
    #[error("数量解析错误: {0}")]
    ParseError(String),
    /// 计量单位为空
    #[error("计量单位不能为空")]
    EmptyUnit,
}

/// 数量值对象
///
/// 封装数量和计量单位，提供类型安全的数量运算。
/// 内部使用 `Decimal` 确保计算精度。
///
/// # 示例
/// ```
/// use materials_service::domain::value_objects::Quantity;
/// use rust_decimal_macros::dec;
///
/// let qty = Quantity::new(dec!(100.0), "EA");
/// let additional = Quantity::new(dec!(50.0), "EA");
/// let total = qty.add(&additional).unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    /// 数量（高精度十进制）
    amount: Decimal,
    /// 计量单位（如 EA, KG, M, L）
    unit_of_measure: String,
}

impl Quantity {
    /// 创建新的数量
    ///
    /// # 参数
    /// * `amount` - 数量
    /// * `unit_of_measure` - 计量单位
    pub fn new(amount: Decimal, unit_of_measure: impl Into<String>) -> Result<Self, QuantityError> {
        let unit_of_measure = unit_of_measure.into().trim().to_uppercase();

        if unit_of_measure.is_empty() {
            return Err(QuantityError::EmptyUnit);
        }

        Ok(Self {
            amount,
            unit_of_measure,
        })
    }

    /// 创建零数量
    ///
    /// # 参数
    /// * `unit_of_measure` - 计量单位
    pub fn zero(unit_of_measure: impl Into<String>) -> Result<Self, QuantityError> {
        Self::new(Decimal::ZERO, unit_of_measure)
    }

    /// 从字符串解析数量
    ///
    /// # 参数
    /// * `amount_str` - 数量字符串
    /// * `unit_of_measure` - 计量单位
    pub fn parse(amount_str: &str, unit_of_measure: impl Into<String>) -> Result<Self, QuantityError> {
        let amount = amount_str
            .parse::<Decimal>()
            .map_err(|e| QuantityError::ParseError(e.to_string()))?;
        Self::new(amount, unit_of_measure)
    }

    /// 获取数量
    pub fn amount(&self) -> Decimal {
        self.amount
    }

    /// 获取计量单位
    pub fn unit_of_measure(&self) -> &str {
        &self.unit_of_measure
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
        Self {
            amount: self.amount.abs(),
            unit_of_measure: self.unit_of_measure.clone(),
        }
    }

    /// 取负值
    pub fn negate(&self) -> Self {
        Self {
            amount: -self.amount,
            unit_of_measure: self.unit_of_measure.clone(),
        }
    }

    /// 四舍五入到指定小数位
    ///
    /// # 参数
    /// * `dp` - 小数位数
    pub fn round(&self, dp: u32) -> Self {
        Self {
            amount: self.amount.round_dp(dp),
            unit_of_measure: self.unit_of_measure.clone(),
        }
    }

    /// 加法运算
    ///
    /// # 错误
    /// 如果计量单位不匹配，返回错误
    pub fn add(&self, other: &Quantity) -> Result<Self, QuantityError> {
        if self.unit_of_measure != other.unit_of_measure {
            return Err(QuantityError::UnitMismatch(
                self.unit_of_measure.clone(),
                other.unit_of_measure.clone(),
            ));
        }
        Ok(Self {
            amount: self.amount + other.amount,
            unit_of_measure: self.unit_of_measure.clone(),
        })
    }

    /// 减法运算
    ///
    /// # 错误
    /// 如果计量单位不匹配，返回错误
    pub fn subtract(&self, other: &Quantity) -> Result<Self, QuantityError> {
        if self.unit_of_measure != other.unit_of_measure {
            return Err(QuantityError::UnitMismatch(
                self.unit_of_measure.clone(),
                other.unit_of_measure.clone(),
            ));
        }
        Ok(Self {
            amount: self.amount - other.amount,
            unit_of_measure: self.unit_of_measure.clone(),
        })
    }

    /// 乘以数值
    ///
    /// # 参数
    /// * `multiplier` - 乘数
    pub fn multiply(&self, multiplier: Decimal) -> Self {
        Self {
            amount: self.amount * multiplier,
            unit_of_measure: self.unit_of_measure.clone(),
        }
    }

    /// 除以数值
    ///
    /// # 参数
    /// * `divisor` - 除数
    pub fn divide(&self, divisor: Decimal) -> Self {
        Self {
            amount: self.amount / divisor,
            unit_of_measure: self.unit_of_measure.clone(),
        }
    }

    /// 转换为字符串（格式：数量 单位）
    pub fn to_display_string(&self) -> String {
        format!("{} {}", self.amount, self.unit_of_measure)
    }

    /// 验证数量不为负
    pub fn ensure_non_negative(&self) -> Result<(), QuantityError> {
        if self.is_negative() {
            return Err(QuantityError::NegativeQuantity(self.to_display_string()));
        }
        Ok(())
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.unit_of_measure)
    }
}

impl Add for Quantity {
    type Output = Result<Self, QuantityError>;

    fn add(self, rhs: Self) -> Self::Output {
        Quantity::add(&self, &rhs)
    }
}

impl Sub for Quantity {
    type Output = Result<Self, QuantityError>;

    fn sub(self, rhs: Self) -> Self::Output {
        Quantity::subtract(&self, &rhs)
    }
}

impl Mul<Decimal> for Quantity {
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
        let qty = Quantity::new(dec!(100.0), "EA").unwrap();
        assert_eq!(qty.amount(), dec!(100.0));
        assert_eq!(qty.unit_of_measure(), "EA");
    }

    #[test]
    fn test_zero() {
        let qty = Quantity::zero("KG").unwrap();
        assert!(qty.is_zero());
        assert_eq!(qty.unit_of_measure(), "KG");
    }

    #[test]
    fn test_add() {
        let a = Quantity::new(dec!(100.0), "EA").unwrap();
        let b = Quantity::new(dec!(50.0), "EA").unwrap();
        let result = Quantity::add(&a, &b).unwrap();
        assert_eq!(result.amount(), dec!(150.0));
    }

    #[test]
    fn test_add_unit_mismatch() {
        let a = Quantity::new(dec!(100.0), "EA").unwrap();
        let b = Quantity::new(dec!(50.0), "KG").unwrap();
        let result = Quantity::add(&a, &b);
        assert!(matches!(result, Err(QuantityError::UnitMismatch(_, _))));
    }

    #[test]
    fn test_subtract() {
        let a = Quantity::new(dec!(100.0), "EA").unwrap();
        let b = Quantity::new(dec!(30.0), "EA").unwrap();
        let result = Quantity::subtract(&a, &b).unwrap();
        assert_eq!(result.amount(), dec!(70.0));
    }

    #[test]
    fn test_multiply() {
        let qty = Quantity::new(dec!(100.0), "EA").unwrap();
        let result = qty.multiply(dec!(3));
        assert_eq!(result.amount(), dec!(300.0));
    }

    #[test]
    fn test_round() {
        let qty = Quantity::new(dec!(100.456), "KG").unwrap();
        let rounded = qty.round(2);
        assert_eq!(rounded.amount(), dec!(100.46));
    }

    #[test]
    fn test_serialization() {
        let qty = Quantity::new(dec!(123.45), "EA").unwrap();
        let json = serde_json::to_string(&qty).unwrap();
        let deserialized: Quantity = serde_json::from_str(&json).unwrap();
        assert_eq!(qty, deserialized);
    }

    #[test]
    fn test_display() {
        let qty = Quantity::new(dec!(1234.56), "KG").unwrap();
        assert_eq!(format!("{}", qty), "1234.56 KG");
    }
}
