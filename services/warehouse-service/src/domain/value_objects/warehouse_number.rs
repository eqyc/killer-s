//! 仓库编号值对象
//!
//! 封装仓库的业务编号，如 "0001", "0002"。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 仓库编号错误
#[derive(Error, Debug)]
pub enum WarehouseNumberError {
    /// 编号为空
    #[error("仓库编号不能为空")]
    Empty,
    /// 编号格式无效
    #[error("仓库编号格式无效: {0}")]
    InvalidFormat(String),
    /// 编号长度无效
    #[error("仓库编号长度必须为 {expected} 位，当前为 {actual} 位")]
    InvalidLength { expected: usize, actual: usize },
}

/// 仓库编号值对象
///
/// 业务标识符，通常为 4 位数字，如 "0001", "1000"。
///
/// # 示例
/// ```
/// use warehouse_service::domain::value_objects::WarehouseNumber;
///
/// let number = WarehouseNumber::new("0001").unwrap();
/// assert_eq!(number.value(), "0001");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WarehouseNumber(String);

impl WarehouseNumber {
    /// 仓库编号标准长度
    pub const LENGTH: usize = 4;

    /// 创建新的仓库编号
    ///
    /// # 参数
    /// * `number` - 编号字符串
    ///
    /// # 错误
    /// - 如果编号为空，返回 `Empty`
    /// - 如果编号长度不正确，返回 `InvalidLength`
    pub fn new(number: impl Into<String>) -> Result<Self, WarehouseNumberError> {
        let number = number.into();

        if number.is_empty() {
            return Err(WarehouseNumberError::Empty);
        }

        if number.len() != Self::LENGTH {
            return Err(WarehouseNumberError::InvalidLength {
                expected: Self::LENGTH,
                actual: number.len(),
            });
        }

        Ok(Self(number))
    }

    /// 从数字创建仓库编号（自动补齐前导零）
    ///
    /// # 参数
    /// * `num` - 数字编号
    ///
    /// # 示例
    /// ```
    /// use warehouse_service::domain::value_objects::WarehouseNumber;
    ///
    /// let number = WarehouseNumber::from_number(1).unwrap();
    /// assert_eq!(number.value(), "0001");
    /// ```
    pub fn from_number(num: u32) -> Result<Self, WarehouseNumberError> {
        if num > 9999 {
            return Err(WarehouseNumberError::InvalidFormat(format!(
                "数字 {} 超出范围 (0-9999)",
                num
            )));
        }
        Ok(Self(format!("{:04}", num)))
    }

    /// 获取编号值
    pub fn value(&self) -> &str {
        &self.0
    }

    /// 获取数字值
    pub fn as_number(&self) -> u32 {
        self.0.parse().unwrap_or(0)
    }
}

impl fmt::Display for WarehouseNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for WarehouseNumber {
    type Err = WarehouseNumberError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let number = WarehouseNumber::new("0001").unwrap();
        assert_eq!(number.value(), "0001");
    }

    #[test]
    fn test_new_invalid_length() {
        let result = WarehouseNumber::new("01");
        assert!(matches!(
            result,
            Err(WarehouseNumberError::InvalidLength { .. })
        ));
    }

    #[test]
    fn test_new_empty() {
        let result = WarehouseNumber::new("");
        assert!(matches!(result, Err(WarehouseNumberError::Empty)));
    }

    #[test]
    fn test_from_number() {
        let number = WarehouseNumber::from_number(1).unwrap();
        assert_eq!(number.value(), "0001");
        assert_eq!(number.as_number(), 1);
    }

    #[test]
    fn test_from_number_overflow() {
        let result = WarehouseNumber::from_number(10000);
        assert!(matches!(
            result,
            Err(WarehouseNumberError::InvalidFormat(_))
        ));
    }

    #[test]
    fn test_serialization() {
        let number = WarehouseNumber::new("1000").unwrap();
        let json = serde_json::to_string(&number).unwrap();
        let deserialized: WarehouseNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(number, deserialized);
    }
}
