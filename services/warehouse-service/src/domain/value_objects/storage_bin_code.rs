//! 仓位编码值对象
//!
//! 封装仓位的唯一编码，如 "A-01-01"。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 仓位编码错误
#[derive(Error, Debug)]
pub enum StorageBinCodeError {
    /// 编码为空
    #[error("仓位编码不能为空")]
    Empty,
    /// 编码格式无效
    #[error("仓位编码格式无效: {0}")]
    InvalidFormat(String),
    /// 编码过长
    #[error("仓位编码长度不能超过 {max} 个字符，当前为 {actual} 个字符")]
    TooLong { max: usize, actual: usize },
}

/// 仓位编码值对象
///
/// 标识仓库中的具体存储位置。
/// 通常包含区域、货架、层次等信息，如 "A-01-01", "RECV-01"。
///
/// # 示例
/// ```
/// use warehouse_service::domain::value_objects::StorageBinCode;
///
/// let code = StorageBinCode::new("A-01-01").unwrap();
/// assert_eq!(code.value(), "A-01-01");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StorageBinCode(String);

impl StorageBinCode {
    /// 最大长度
    pub const MAX_LENGTH: usize = 18;

    /// 创建新的仓位编码
    ///
    /// # 参数
    /// * `code` - 编码字符串
    ///
    /// # 错误
    /// - 如果编码为空，返回 `Empty`
    /// - 如果编码过长，返回 `TooLong`
    pub fn new(code: impl Into<String>) -> Result<Self, StorageBinCodeError> {
        let code = code.into().to_uppercase();

        if code.is_empty() {
            return Err(StorageBinCodeError::Empty);
        }

        if code.len() > Self::MAX_LENGTH {
            return Err(StorageBinCodeError::TooLong {
                max: Self::MAX_LENGTH,
                actual: code.len(),
            });
        }

        Ok(Self(code))
    }

    /// 获取编码值
    pub fn value(&self) -> &str {
        &self.0
    }

    /// 检查是否为收货区仓位
    pub fn is_receiving_bin(&self) -> bool {
        self.0.starts_with("RECV")
    }

    /// 检查是否为发货区仓位
    pub fn is_shipping_bin(&self) -> bool {
        self.0.starts_with("SHIP")
    }

    /// 检查是否为质检区仓位
    pub fn is_quality_bin(&self) -> bool {
        self.0.starts_with("QI") || self.0.starts_with("QUALITY")
    }

    /// 检查是否为临时仓位
    pub fn is_temporary_bin(&self) -> bool {
        self.0.starts_with("TEMP")
    }
}

impl fmt::Display for StorageBinCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for StorageBinCode {
    type Err = StorageBinCodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let code = StorageBinCode::new("A-01-01").unwrap();
        assert_eq!(code.value(), "A-01-01");
    }

    #[test]
    fn test_new_case_insensitive() {
        let code = StorageBinCode::new("a-01-01").unwrap();
        assert_eq!(code.value(), "A-01-01");
    }

    #[test]
    fn test_new_empty() {
        let result = StorageBinCode::new("");
        assert!(matches!(result, Err(StorageBinCodeError::Empty)));
    }

    #[test]
    fn test_new_too_long() {
        let long_code = "A".repeat(20);
        let result = StorageBinCode::new(long_code);
        assert!(matches!(result, Err(StorageBinCodeError::TooLong { .. })));
    }

    #[test]
    fn test_is_receiving_bin() {
        let code = StorageBinCode::new("RECV-01").unwrap();
        assert!(code.is_receiving_bin());
    }

    #[test]
    fn test_is_shipping_bin() {
        let code = StorageBinCode::new("SHIP-01").unwrap();
        assert!(code.is_shipping_bin());
    }

    #[test]
    fn test_is_quality_bin() {
        let code = StorageBinCode::new("QI-01").unwrap();
        assert!(code.is_quality_bin());
    }

    #[test]
    fn test_serialization() {
        let code = StorageBinCode::new("A-01-01").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        let deserialized: StorageBinCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, deserialized);
    }
}
