//! 科目编号值对象
//!
//! 用于标识总账科目的人类可读编号。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 科目编号错误
#[derive(Error, Debug)]
pub enum AccountNumberError {
    /// 科目编号为空
    #[error("科目编号不能为空")]
    Empty,
    /// 科目编号过长
    #[error("科目编号长度不能超过 {max_len} 位，当前长度: {actual_len}")]
    TooLong { max_len: usize, actual_len: usize },
    /// 科目编号格式无效
    #[error("科目编号格式无效: {0}")]
    InvalidFormat(String),
}

/// 科目编号值对象
///
/// 表示总账科目的编号，通常为 10 位数字字符串。
/// 示例: "1000000000", "1100000000", "4001010000"
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AccountNumber(String);

impl AccountNumber {
    /// 科目编号最大长度
    pub const MAX_LENGTH: usize = 10;

    /// 创建新的科目编号
    ///
    /// # 参数
    /// * `number` - 科目编号字符串
    ///
    /// # 错误
    /// - 如果编号为空，返回 `Empty` 错误
    /// - 如果编号超过最大长度，返回 `TooLong` 错误
    /// - 如果编号包含非数字字符，返回 `InvalidFormat` 错误
    pub fn new(number: impl Into<String>) -> Result<Self, AccountNumberError> {
        let number = number.into();

        if number.is_empty() {
            return Err(AccountNumberError::Empty);
        }

        if number.len() > Self::MAX_LENGTH {
            return Err(AccountNumberError::TooLong {
                max_len: Self::MAX_LENGTH,
                actual_len: number.len(),
            });
        }

        // 验证只包含数字
        if !number.chars().all(|c| c.is_ascii_digit()) {
            return Err(AccountNumberError::InvalidFormat(
                "科目编号必须只包含数字".to_string(),
            ));
        }

        Ok(Self(number))
    }

    /// 创建新的科目编号，不进行验证（仅供内部使用）
    ///
    /// # 警告
    /// 此方法跳过验证，仅用于反序列化等内部场景
    pub(crate) fn new_unchecked(number: String) -> Self {
        Self(number)
    }

    /// 获取科目编号字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 获取科目编号长度
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// 判断是否为空
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// 判断是否为统驭科目（通常以 0 结尾）
    ///
    /// 统驭科目不能直接过账，只能通过子科目过账
    pub fn is_header_account(&self) -> bool {
        self.0.ends_with('0')
    }

    /// 获取科目层级
    ///
    /// 根据科目编号的前缀长度判断层级
    /// 例如：
    /// - "1" 开头的科目为 1 级
    /// - "10" 开头的科目为 2 级
    /// - "100" 开头的科目为 3 级
    pub fn level(&self) -> u8 {
        let mut level = 0;
        for (i, ch) in self.0.chars().enumerate() {
            if ch != '0' || i == 0 {
                level = i as u8 + 1;
            }
        }
        level
    }

    /// 填充为指定长度（左侧补零）
    pub fn padded(&self, length: usize) -> String {
        format!("{:0>width$}", self.0, width = length)
    }
}

impl fmt::Display for AccountNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for AccountNumber {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AccountNumber {
    type Error = AccountNumberError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for AccountNumber {
    type Error = AccountNumberError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let number = AccountNumber::new("1000000000").unwrap();
        assert_eq!(number.as_str(), "1000000000");
    }

    #[test]
    fn test_new_empty() {
        let result = AccountNumber::new("");
        assert!(matches!(result, Err(AccountNumberError::Empty)));
    }

    #[test]
    fn test_new_too_long() {
        let result = AccountNumber::new("12345678901");
        assert!(matches!(result, Err(AccountNumberError::TooLong { .. })));
    }

    #[test]
    fn test_new_invalid_format() {
        let result = AccountNumber::new("ABC1234567");
        assert!(matches!(result, Err(AccountNumberError::InvalidFormat(_))));
    }

    #[test]
    fn test_is_header_account() {
        let header = AccountNumber::new("1000000000").unwrap();
        assert!(header.is_header_account());

        let detail = AccountNumber::new("1000000001").unwrap();
        assert!(!detail.is_header_account());
    }

    #[test]
    fn test_level() {
        assert_eq!(AccountNumber::new("1000000000").unwrap().level(), 1);
        assert_eq!(AccountNumber::new("1100000000").unwrap().level(), 2);
        assert_eq!(AccountNumber::new("1110000000").unwrap().level(), 3);
        assert_eq!(AccountNumber::new("4001010000").unwrap().level(), 6);
    }

    #[test]
    fn test_padded() {
        let number = AccountNumber::new("123").unwrap();
        assert_eq!(number.padded(10), "0000000123");
    }

    #[test]
    fn test_serialization() {
        let number = AccountNumber::new("1000000000").unwrap();
        let json = serde_json::to_string(&number).unwrap();
        let deserialized: AccountNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(number, deserialized);
    }
}
