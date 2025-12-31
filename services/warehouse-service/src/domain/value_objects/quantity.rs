//! 数量值对象
//!
//! 表示仓库中的物料数量及其计量单位。

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Sub};
use thiserror::Error;

/// 数量错误
#[derive(Error, Debug)]
pub enum QuantityError {
    /// 单位不匹配
    #[error("计量单位不匹配: {0} 与 {1}")]
    UnitMismatch(String, String),
    /// 数量为负
    #[error("数量不能为负: {0}")]
    NegativeQuantity(String),
    /// 解析错误
    #[error("数量解析错误: {0}")]
    ParseError(String),
    /// 数量不足
    #[error("数量不足: 需要 {required}，可用 {available}")]
    InsufficientQuantity { required: Decimal, available: Decimal },
}

/// 数量值对象
///
/// 封装数量值和计量单位。
/// 使用 `Decimal` 支持小数数量（如 1.5 KG）。
///
/// # 示例
/// ```
/// use warehouse_service::domain::value_objects::Quantity;
/// use rust_decimal_macros::dec;
///
/// let qty = Quantity::new(dec!(10), "EA");  // 10 个
/// let weight = Quantity::new(dec!(25.5), "KG");  // 25.5 公斤
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    /// 数量值
    value: Decimal,
    /// 计量单位
    unit: String,
}

impl Quantity {
    /// 创建新的数量
    ///
    /// # 参数
    /// * `value` - 数量值
    /// * `unit` - 计量单位（如 EA, KG, M, L 等）
    pub fn new(value: Decimal, unit: impl Into<String>) -> Self {
        Self {
            value,
            unit: unit.into().to_uppercase(),
        }
    }

    /// 创建零数量
    ///
    /// # 参数
    /// * `unit` - 计量单位
    pub fn zero(unit: impl Into<String>) -> Self {
        Self::new(Decimal::ZERO, unit)
    }

    /// 创建单位数量（值为1）
    ///
    /// # 参数
    /// * `unit` - 计量单位
    pub fn one(unit: impl Into<String>) -> Self {
        Self::new(Decimal::ONE, unit)
    }

    /// 从字符串解析数量
    ///
    /// # 参数
    /// * `value_str` - 数量值字符串
    /// * `unit` - 计量单位
    pub fn parse(value_str: &str, unit: impl Into<String>) -> Result<Self, QuantityError> {
        let value = value_str
            .parse::<Decimal>()
            .map_err(|e| QuantityError::ParseError(e.to_string()))?;
        Ok(Self::new(value, unit))
    }

    /// 获取数量值
    pub fn value(&self) -> Decimal {
        self.value
    }

    /// 获取计量单位
    pub fn unit(&self) -> &str {
        &self.unit
    }

    /// 是否为零
    pub fn is_zero(&self) -> bool {
        self.value.is_zero()
    }

    /// 是否为正数
    pub fn is_positive(&self) -> bool {
        self.value.is_sign_positive() && !self.value.is_zero()
    }

    /// 是否为负数
    pub fn is_negative(&self) -> bool {
        self.value.is_sign_negative()
    }

    /// 取绝对值
    pub fn abs(&self) -> Self {
        Self::new(self.value.abs(), &self.unit)
    }

    /// 取负值
    pub fn negate(&self) -> Self {
        Self::new(-self.value, &self.unit)
    }

    /// 加法运算
    ///
    /// # 错误
    /// 如果计量单位不匹配，返回错误
    pub fn add(&self, other: &Quantity) -> Result<Self, QuantityError> {
        if self.unit != other.unit {
            return Err(QuantityError::UnitMismatch(
                self.unit.clone(),
                other.unit.clone(),
            ));
        }
        Ok(Self::new(self.value + other.value, &self.unit))
    }

    /// 减法运算
    ///
    /// # 错误
    /// 如果计量单位不匹配，返回错误
    pub fn subtract(&self, other: &Quantity) -> Result<Self, QuantityError> {
        if self.unit != other.unit {
            return Err(QuantityError::UnitMismatch(
                self.unit.clone(),
                other.unit.clone(),
            ));
        }
        Ok(Self::new(self.value - other.value, &self.unit))
    }

    /// 乘以数量
    ///
    /// # 参数
    /// * `multiplier` - 乘数
    pub fn multiply(&self, multiplier: Decimal) -> Self {
        Self::new(self.value * multiplier, &self.unit)
    }

    /// 除以数量
    ///
    /// # 参数
    /// * `divisor` - 除数
    pub fn divide(&self, divisor: Decimal) -> Self {
        Self::new(self.value / divisor, &self.unit)
    }

    /// 比较是否大于等于
    pub fn is_greater_or_equal(&self, other: &Quantity) -> Result<bool, QuantityError> {
        if self.unit != other.unit {
            return Err(QuantityError::UnitMismatch(
                self.unit.clone(),
                other.unit.clone(),
            ));
        }
        Ok(self.value >= other.value)
    }

    /// 比较是否小于等于
    pub fn is_less_or_equal(&self, other: &Quantity) -> Result<bool, QuantityError> {
        if self.unit != other.unit {
            return Err(QuantityError::UnitMismatch(
                self.unit.clone(),
                other.unit.clone(),
            ));
        }
        Ok(self.value <= other.value)
    }

    /// 确保数量非负
    pub fn ensure_non_negative(&self) -> Result<(), QuantityError> {
        if self.is_negative() {
            return Err(QuantityError::NegativeQuantity(format!(
                "{} {}",
                self.value, self.unit
            )));
        }
        Ok(())
    }

    /// 确保数量足够
    pub fn ensure_sufficient(&self, required: &Quantity) -> Result<(), QuantityError> {
        if self.unit != required.unit {
            return Err(QuantityError::UnitMismatch(
                self.unit.clone(),
                required.unit.clone(),
            ));
        }
        if self.value < required.value {
            return Err(QuantityError::InsufficientQuantity {
                required: required.value,
                available: self.value,
            });
        }
        Ok(())
    }
}

impl Default for Quantity {
    fn default() -> Self {
        Self::zero("EA")
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit)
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

/// 常用计量单位常量
pub mod units {
    /// 件（Each）
    pub const EA: &str = "EA";
    /// 千克
    pub const KG: &str = "KG";
    /// 克
    pub const G: &str = "G";
    /// 吨
    pub const T: &str = "T";
    /// 米
    pub const M: &str = "M";
    /// 厘米
    pub const CM: &str = "CM";
    /// 毫米
    pub const MM: &str = "MM";
    /// 升
    pub const L: &str = "L";
    /// 毫升
    pub const ML: &str = "ML";
    /// 箱
    pub const CS: &str = "CS";
    /// 托盘
    pub const PAL: &str = "PAL";
    /// 卷
    pub const ROL: &str = "ROL";
    /// 套
    pub const SET: &str = "SET";
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new() {
        let qty = Quantity::new(dec!(10), "EA");
        assert_eq!(qty.value(), dec!(10));
        assert_eq!(qty.unit(), "EA");
    }

    #[test]
    fn test_zero() {
        let qty = Quantity::zero("KG");
        assert!(qty.is_zero());
        assert_eq!(qty.unit(), "KG");
    }

    #[test]
    fn test_add() {
        let a = Quantity::new(dec!(10), "EA");
        let b = Quantity::new(dec!(5), "EA");
        let result = Quantity::add(&a, &b).unwrap();
        assert_eq!(result.value(), dec!(15));
    }

    #[test]
    fn test_add_unit_mismatch() {
        let a = Quantity::new(dec!(10), "EA");
        let b = Quantity::new(dec!(5), "KG");
        let result = Quantity::add(&a, &b);
        assert!(matches!(result, Err(QuantityError::UnitMismatch(_, _))));
    }

    #[test]
    fn test_subtract() {
        let a = Quantity::new(dec!(10), "EA");
        let b = Quantity::new(dec!(3), "EA");
        let result = Quantity::subtract(&a, &b).unwrap();
        assert_eq!(result.value(), dec!(7));
    }

    #[test]
    fn test_multiply() {
        let qty = Quantity::new(dec!(10), "EA");
        let result = qty.multiply(dec!(3));
        assert_eq!(result.value(), dec!(30));
    }

    #[test]
    fn test_ensure_sufficient() {
        let available = Quantity::new(dec!(100), "EA");
        let required = Quantity::new(dec!(50), "EA");
        assert!(available.ensure_sufficient(&required).is_ok());

        let insufficient = Quantity::new(dec!(30), "EA");
        assert!(insufficient.ensure_sufficient(&required).is_err());
    }

    #[test]
    fn test_serialization() {
        let qty = Quantity::new(dec!(25.5), "KG");
        let json = serde_json::to_string(&qty).unwrap();
        let deserialized: Quantity = serde_json::from_str(&json).unwrap();
        assert_eq!(qty, deserialized);
    }

    #[test]
    fn test_display() {
        let qty = Quantity::new(dec!(100), "EA");
        assert_eq!(format!("{}", qty), "100 EA");
    }

    #[test]
    fn test_comparison() {
        let a = Quantity::new(dec!(10), "EA");
        let b = Quantity::new(dec!(5), "EA");
        assert!(a.is_greater_or_equal(&b).unwrap());
        assert!(b.is_less_or_equal(&a).unwrap());
    }
}
