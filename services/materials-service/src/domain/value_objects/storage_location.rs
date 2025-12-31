//! 存储地点值对象

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 存储地点错误
#[derive(Error, Debug)]
pub enum StorageLocationError {
    /// 存储地点为空
    #[error("存储地点不能为空")]
    Empty,
    /// 存储地点格式无效
    #[error("存储地点格式无效: {0}")]
    InvalidFormat(String),
    /// 存储地点长度无效
    #[error("存储地点长度必须为 4 个字符，实际长度: {0}")]
    InvalidLength(usize),
}

/// 存储地点值对象
///
/// 存储地点规则：
/// - 固定长度：4 个字符
/// - 支持字母和数字
/// - 大小写不敏感（统一转为大写）
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StorageLocation(String);

impl StorageLocation {
    /// 固定长度
    pub const LENGTH: usize = 4;

    /// 创建新的存储地点
    ///
    /// # 参数
    /// * `location` - 存储地点字符串
    ///
    /// # 错误
    /// - 如果地点为空，返回 `Empty` 错误
    /// - 如果地点长度不为 4，返回 `InvalidLength` 错误
    /// - 如果地点包含非字母数字字符，返回 `InvalidFormat` 错误
    pub fn new(location: impl Into<String>) -> Result<Self, StorageLocationError> {
        let location = location.into().trim().to_uppercase();

        if location.is_empty() {
            return Err(StorageLocationError::Empty);
        }

        let len = location.len();
        if len != Self::LENGTH {
            return Err(StorageLocationError::InvalidLength(len));
        }

        // 验证字符：只允许字母和数字
        if !location.chars().all(|c| c.is_alphanumeric()) {
            return Err(StorageLocationError::InvalidFormat(
                "存储地点只能包含字母和数字".to_string(),
            ));
        }

        Ok(Self(location))
    }

    /// 获取存储地点字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 转换为字符串
    pub fn to_string(&self) -> String {
        self.0.clone()
    }
}

impl fmt::Display for StorageLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<String> for StorageLocation {
    type Error = StorageLocationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for StorageLocation {
    type Error = StorageLocationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_storage_location() {
        let location = StorageLocation::new("0001").unwrap();
        assert_eq!(location.as_str(), "0001");
    }

    #[test]
    fn test_case_insensitive() {
        let location = StorageLocation::new("s001").unwrap();
        assert_eq!(location.as_str(), "S001");
    }

    #[test]
    fn test_empty_location() {
        let result = StorageLocation::new("");
        assert!(matches!(result, Err(StorageLocationError::Empty)));
    }

    #[test]
    fn test_invalid_length() {
        let result = StorageLocation::new("001");
        assert!(matches!(result, Err(StorageLocationError::InvalidLength(3))));
    }

    #[test]
    fn test_invalid_characters() {
        let result = StorageLocation::new("S-01");
        assert!(matches!(result, Err(StorageLocationError::InvalidFormat(_))));
    }

    #[test]
    fn test_serialization() {
        let location = StorageLocation::new("0001").unwrap();
        let json = serde_json::to_string(&location).unwrap();
        let deserialized: StorageLocation = serde_json::from_str(&json).unwrap();
        assert_eq!(location, deserialized);
    }
}
