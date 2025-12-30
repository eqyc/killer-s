//! 销售订单编号值对象
//!
//! 人类可读的订单编号，遵循特定的编号规则。
//! 格式：`SO-{年份}-{序列号}`，例如：SO-2024-000001

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 订单编号解析错误
#[derive(Error, Debug)]
pub enum OrderNumberError {
    /// 格式无效
    #[error("订单编号格式无效: {0}")]
    InvalidFormat(String),
    /// 前缀无效
    #[error("订单编号前缀无效，期望 'SO'")]
    InvalidPrefix,
    /// 年份无效
    #[error("订单编号年份无效: {0}")]
    InvalidYear(String),
    /// 序列号无效
    #[error("订单编号序列号无效: {0}")]
    InvalidSequence(String),
}

/// 销售订单编号
///
/// 人类可读的订单唯一编号，由以下部分组成：
/// - 前缀：`SO`（Sales Order）
/// - 年份：四位数字
/// - 序列号：六位数字，自动补零
///
/// # 示例
/// ```
/// use sales_service::domain::value_objects::OrderNumber;
///
/// let number = OrderNumber::generate(2024, 1);
/// assert_eq!(number.to_string(), "SO-2024-000001");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OrderNumber {
    /// 年份
    year: u16,
    /// 序列号
    sequence: u32,
    /// 完整编号字符串（缓存）
    formatted: String,
}

impl OrderNumber {
    /// 生成新的订单编号
    ///
    /// # 参数
    /// * `year` - 年份（如 2024）
    /// * `sequence` - 序列号
    ///
    /// # 示例
    /// ```
    /// let number = OrderNumber::generate(2024, 1);
    /// assert_eq!(number.to_string(), "SO-2024-000001");
    /// ```
    pub fn generate(year: u16, sequence: u32) -> Self {
        let formatted = format!("SO-{:04}-{:06}", year, sequence);
        Self {
            year,
            sequence,
            formatted,
        }
    }

    /// 从当前年份生成订单编号
    ///
    /// # 参数
    /// * `sequence` - 序列号
    pub fn generate_current_year(sequence: u32) -> Self {
        let year = chrono::Utc::now().year() as u16;
        Self::generate(year, sequence)
    }

    /// 从字符串解析订单编号
    ///
    /// # 参数
    /// * `s` - 订单编号字符串（如 "SO-2024-000001"）
    ///
    /// # 错误
    /// 如果格式不符合规范，返回相应错误
    pub fn parse(s: &str) -> Result<Self, OrderNumberError> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() != 3 {
            return Err(OrderNumberError::InvalidFormat(s.to_string()));
        }

        // 验证前缀
        if parts[0] != "SO" {
            return Err(OrderNumberError::InvalidPrefix);
        }

        // 解析年份
        let year = parts[1]
            .parse::<u16>()
            .map_err(|_| OrderNumberError::InvalidYear(parts[1].to_string()))?;

        // 解析序列号
        let sequence = parts[2]
            .parse::<u32>()
            .map_err(|_| OrderNumberError::InvalidSequence(parts[2].to_string()))?;

        Ok(Self {
            year,
            sequence,
            formatted: s.to_string(),
        })
    }

    /// 获取年份
    pub fn year(&self) -> u16 {
        self.year
    }

    /// 获取序列号
    pub fn sequence(&self) -> u32 {
        self.sequence
    }

    /// 获取格式化的编号字符串
    pub fn as_str(&self) -> &str {
        &self.formatted
    }
}

impl fmt::Display for OrderNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.formatted)
    }
}

impl std::str::FromStr for OrderNumber {
    type Err = OrderNumberError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

use chrono::Datelike;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate() {
        let number = OrderNumber::generate(2024, 1);
        assert_eq!(number.to_string(), "SO-2024-000001");
        assert_eq!(number.year(), 2024);
        assert_eq!(number.sequence(), 1);
    }

    #[test]
    fn test_generate_large_sequence() {
        let number = OrderNumber::generate(2024, 999999);
        assert_eq!(number.to_string(), "SO-2024-999999");
    }

    #[test]
    fn test_parse_valid() {
        let number = OrderNumber::parse("SO-2024-000001").unwrap();
        assert_eq!(number.year(), 2024);
        assert_eq!(number.sequence(), 1);
    }

    #[test]
    fn test_parse_invalid_prefix() {
        let result = OrderNumber::parse("PO-2024-000001");
        assert!(matches!(result, Err(OrderNumberError::InvalidPrefix)));
    }

    #[test]
    fn test_parse_invalid_format() {
        let result = OrderNumber::parse("SO-2024");
        assert!(matches!(result, Err(OrderNumberError::InvalidFormat(_))));
    }

    #[test]
    fn test_serialization() {
        let number = OrderNumber::generate(2024, 42);
        let json = serde_json::to_string(&number).unwrap();
        let deserialized: OrderNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(number, deserialized);
    }
}
