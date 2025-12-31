//! 交货单号值对象
//!
//! 封装入库/出库交货单的业务编号。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 交货单号错误
#[derive(Error, Debug)]
pub enum DeliveryNumberError {
    /// 编号为空
    #[error("交货单号不能为空")]
    Empty,
    /// 编号过长
    #[error("交货单号长度不能超过 {max} 个字符，当前为 {actual} 个字符")]
    TooLong { max: usize, actual: usize },
}

/// 交货单号值对象
///
/// 入库交货单和出库交货单的唯一业务标识。
/// 通常格式如 "IB2024010001", "OB2024010001"。
///
/// # 示例
/// ```
/// use warehouse_service::domain::value_objects::DeliveryNumber;
///
/// let number = DeliveryNumber::new("IB2024010001").unwrap();
/// assert_eq!(number.value(), "IB2024010001");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DeliveryNumber(String);

impl DeliveryNumber {
    /// 最大长度
    pub const MAX_LENGTH: usize = 20;

    /// 创建新的交货单号
    ///
    /// # 参数
    /// * `number` - 交货单号字符串
    ///
    /// # 错误
    /// - 如果编号为空，返回 `Empty`
    /// - 如果编号过长，返回 `TooLong`
    pub fn new(number: impl Into<String>) -> Result<Self, DeliveryNumberError> {
        let number = number.into();

        if number.is_empty() {
            return Err(DeliveryNumberError::Empty);
        }

        if number.len() > Self::MAX_LENGTH {
            return Err(DeliveryNumberError::TooLong {
                max: Self::MAX_LENGTH,
                actual: number.len(),
            });
        }

        Ok(Self(number))
    }

    /// 生成入库交货单号
    ///
    /// # 参数
    /// * `year` - 年份
    /// * `sequence` - 序列号
    ///
    /// # 示例
    /// ```
    /// use warehouse_service::domain::value_objects::DeliveryNumber;
    ///
    /// let number = DeliveryNumber::generate_inbound(2024, 1);
    /// assert_eq!(number.value(), "IB2024000001");
    /// ```
    pub fn generate_inbound(year: u16, sequence: u32) -> Self {
        Self(format!("IB{}{:06}", year, sequence))
    }

    /// 生成出库交货单号
    ///
    /// # 参数
    /// * `year` - 年份
    /// * `sequence` - 序列号
    ///
    /// # 示例
    /// ```
    /// use warehouse_service::domain::value_objects::DeliveryNumber;
    ///
    /// let number = DeliveryNumber::generate_outbound(2024, 1);
    /// assert_eq!(number.value(), "OB2024000001");
    /// ```
    pub fn generate_outbound(year: u16, sequence: u32) -> Self {
        Self(format!("OB{}{:06}", year, sequence))
    }

    /// 获取单号值
    pub fn value(&self) -> &str {
        &self.0
    }

    /// 是否为入库交货单
    pub fn is_inbound(&self) -> bool {
        self.0.starts_with("IB")
    }

    /// 是否为出库交货单
    pub fn is_outbound(&self) -> bool {
        self.0.starts_with("OB")
    }
}

impl fmt::Display for DeliveryNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for DeliveryNumber {
    type Err = DeliveryNumberError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let number = DeliveryNumber::new("IB2024010001").unwrap();
        assert_eq!(number.value(), "IB2024010001");
    }

    #[test]
    fn test_new_empty() {
        let result = DeliveryNumber::new("");
        assert!(matches!(result, Err(DeliveryNumberError::Empty)));
    }

    #[test]
    fn test_new_too_long() {
        let long_number = "IB".to_string() + &"0".repeat(20);
        let result = DeliveryNumber::new(long_number);
        assert!(matches!(result, Err(DeliveryNumberError::TooLong { .. })));
    }

    #[test]
    fn test_generate_inbound() {
        let number = DeliveryNumber::generate_inbound(2024, 1);
        assert_eq!(number.value(), "IB2024000001");
        assert!(number.is_inbound());
        assert!(!number.is_outbound());
    }

    #[test]
    fn test_generate_outbound() {
        let number = DeliveryNumber::generate_outbound(2024, 100);
        assert_eq!(number.value(), "OB2024000100");
        assert!(number.is_outbound());
        assert!(!number.is_inbound());
    }

    #[test]
    fn test_serialization() {
        let number = DeliveryNumber::new("IB2024010001").unwrap();
        let json = serde_json::to_string(&number).unwrap();
        let deserialized: DeliveryNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(number, deserialized);
    }
}
