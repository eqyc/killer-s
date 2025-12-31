//! 凭证编号值对象
//!
//! 用于标识会计凭证的唯一编号。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 凭证编号错误
#[derive(Error, Debug)]
pub enum DocumentNumberError {
    /// 凭证编号为空
    #[error("凭证编号不能为空")]
    Empty,
    /// 凭证编号过长
    #[error("凭证编号长度不能超过 {max_len} 位，当前长度: {actual_len}")]
    TooLong { max_len: usize, actual_len: usize },
    /// 凭证编号格式无效
    #[error("凭证编号格式无效: {0}")]
    InvalidFormat(String),
}

/// 凭证编号值对象
///
/// 表示会计凭证的编号，通常为 10 位数字字符串。
/// 凭证编号在公司代码和会计年度内唯一。
/// 示例: "0000000001", "0000000002"
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocumentNumber(String);

impl DocumentNumber {
    /// 凭证编号最大长度
    pub const MAX_LENGTH: usize = 10;

    /// 创建新的凭证编号
    ///
    /// # 参数
    /// * `number` - 凭证编号字符串
    ///
    /// # 错误
    /// - 如果编号为空，返回 `Empty` 错误
    /// - 如果编号超过最大长度，返回 `TooLong` 错误
    pub fn new(number: impl Into<String>) -> Result<Self, DocumentNumberError> {
        let number = number.into();

        if number.is_empty() {
            return Err(DocumentNumberError::Empty);
        }

        if number.len() > Self::MAX_LENGTH {
            return Err(DocumentNumberError::TooLong {
                max_len: Self::MAX_LENGTH,
                actual_len: number.len(),
            });
        }

        Ok(Self(number))
    }

    /// 从序列号生成凭证编号（左侧补零）
    ///
    /// # 参数
    /// * `sequence` - 序列号
    pub fn from_sequence(sequence: u64) -> Self {
        Self(format!("{:0>10}", sequence))
    }

    /// 创建新的凭证编号，不进行验证（仅供内部使用）
    pub(crate) fn new_unchecked(number: String) -> Self {
        Self(number)
    }

    /// 获取凭证编号字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 获取凭证编号长度
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// 判断是否为空
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// 解析为数字（如果可能）
    pub fn to_number(&self) -> Option<u64> {
        self.0.parse::<u64>().ok()
    }

    /// 填充为指定长度（左侧补零）
    pub fn padded(&self, length: usize) -> String {
        format!("{:0>width$}", self.0, width = length)
    }
}

impl fmt::Display for DocumentNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for DocumentNumber {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for DocumentNumber {
    type Error = DocumentNumberError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for DocumentNumber {
    type Error = DocumentNumberError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let number = DocumentNumber::new("0000000001").unwrap();
        assert_eq!(number.as_str(), "0000000001");
    }

    #[test]
    fn test_from_sequence() {
        let number = DocumentNumber::from_sequence(123);
        assert_eq!(number.as_str(), "0000000123");
    }

    #[test]
    fn test_new_empty() {
        let result = DocumentNumber::new("");
        assert!(matches!(result, Err(DocumentNumberError::Empty)));
    }

    #[test]
    fn test_new_too_long() {
        let result = DocumentNumber::new("12345678901");
        assert!(matches!(
            result,
            Err(DocumentNumberError::TooLong { .. })
        ));
    }

    #[test]
    fn test_to_number() {
        let number = DocumentNumber::new("0000000123").unwrap();
        assert_eq!(number.to_number(), Some(123));

        let alpha_number = DocumentNumber::new("ABC123").unwrap();
        assert_eq!(alpha_number.to_number(), None);
    }

    #[test]
    fn test_padded() {
        let number = DocumentNumber::new("123").unwrap();
        assert_eq!(number.padded(10), "0000000123");
    }

    #[test]
    fn test_serialization() {
        let number = DocumentNumber::new("0000000001").unwrap();
        let json = serde_json::to_string(&number).unwrap();
        let deserialized: DocumentNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(number, deserialized);
    }
}
