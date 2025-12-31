//! 公司代码值对象
//!
//! 用于标识独立的法人实体。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 公司代码错误
#[derive(Error, Debug)]
pub enum CompanyCodeError {
    /// 公司代码为空
    #[error("公司代码不能为空")]
    Empty,
    /// 公司代码过长
    #[error("公司代码长度不能超过 {max_len} 位，当前长度: {actual_len}")]
    TooLong { max_len: usize, actual_len: usize },
    /// 公司代码格式无效
    #[error("公司代码格式无效: {0}")]
    InvalidFormat(String),
}

/// 公司代码值对象
///
/// 表示独立的法人实体，通常为 4 位字符串。
/// 示例: "1000", "2000", "CN01"
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CompanyCode(String);

impl CompanyCode {
    /// 公司代码最大长度
    pub const MAX_LENGTH: usize = 4;

    /// 创建新的公司代码
    ///
    /// # 参数
    /// * `code` - 公司代码字符串
    ///
    /// # 错误
    /// - 如果代码为空，返回 `Empty` 错误
    /// - 如果代码超过最大长度，返回 `TooLong` 错误
    pub fn new(code: impl Into<String>) -> Result<Self, CompanyCodeError> {
        let code = code.into().to_uppercase();

        if code.is_empty() {
            return Err(CompanyCodeError::Empty);
        }

        if code.len() > Self::MAX_LENGTH {
            return Err(CompanyCodeError::TooLong {
                max_len: Self::MAX_LENGTH,
                actual_len: code.len(),
            });
        }

        Ok(Self(code))
    }

    /// 创建新的公司代码，不进行验证（仅供内部使用）
    pub(crate) fn new_unchecked(code: String) -> Self {
        Self(code)
    }

    /// 获取公司代码字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 获取公司代码长度
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// 判断是否为空
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// 填充为指定长度（左侧补零）
    pub fn padded(&self, length: usize) -> String {
        format!("{:0>width$}", self.0, width = length)
    }
}

impl fmt::Display for CompanyCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for CompanyCode {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CompanyCode {
    type Error = CompanyCodeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for CompanyCode {
    type Error = CompanyCodeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let code = CompanyCode::new("1000").unwrap();
        assert_eq!(code.as_str(), "1000");
    }

    #[test]
    fn test_new_uppercase() {
        let code = CompanyCode::new("cn01").unwrap();
        assert_eq!(code.as_str(), "CN01");
    }

    #[test]
    fn test_new_empty() {
        let result = CompanyCode::new("");
        assert!(matches!(result, Err(CompanyCodeError::Empty)));
    }

    #[test]
    fn test_new_too_long() {
        let result = CompanyCode::new("12345");
        assert!(matches!(result, Err(CompanyCodeError::TooLong { .. })));
    }

    #[test]
    fn test_padded() {
        let code = CompanyCode::new("100").unwrap();
        assert_eq!(code.padded(4), "0100");
    }

    #[test]
    fn test_serialization() {
        let code = CompanyCode::new("1000").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        let deserialized: CompanyCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, deserialized);
    }
}
