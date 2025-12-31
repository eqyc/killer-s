//! 地点 ID 值对象

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 地点 ID 错误
#[derive(Error, Debug)]
pub enum LocationIdError {
    /// 地点 ID 为空
    #[error("地点 ID 不能为空")]
    Empty,
    /// 地点 ID 格式无效
    #[error("地点 ID 格式无效: {0}")]
    InvalidFormat(String),
}

/// 地点 ID
///
/// 表示供应链网络中的地点标识（工厂、配送中心、客户等）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LocationId(String);

impl LocationId {
    /// 创建新的地点 ID
    ///
    /// # 参数
    /// * `id` - 地点标识字符串
    ///
    /// # 错误
    /// 如果 ID 为空或格式无效，返回错误
    pub fn new(id: impl Into<String>) -> Result<Self, LocationIdError> {
        let id = id.into().trim().to_uppercase();

        if id.is_empty() {
            return Err(LocationIdError::Empty);
        }

        // 验证格式：只允许字母、数字、下划线和连字符
        if !id.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            return Err(LocationIdError::InvalidFormat(id));
        }

        Ok(Self(id))
    }

    /// 获取地点 ID 字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 转换为 String
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for LocationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<String> for LocationId {
    type Error = LocationIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for LocationId {
    type Error = LocationIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let id = LocationId::new("PLANT_1000").unwrap();
        assert_eq!(id.as_str(), "PLANT_1000");
    }

    #[test]
    fn test_empty() {
        let result = LocationId::new("");
        assert!(matches!(result, Err(LocationIdError::Empty)));
    }

    #[test]
    fn test_invalid_format() {
        let result = LocationId::new("PLANT@1000");
        assert!(matches!(result, Err(LocationIdError::InvalidFormat(_))));
    }

    #[test]
    fn test_case_normalization() {
        let id = LocationId::new("plant_1000").unwrap();
        assert_eq!(id.as_str(), "PLANT_1000");
    }

    #[test]
    fn test_display() {
        let id = LocationId::new("DC_001").unwrap();
        assert_eq!(format!("{}", id), "DC_001");
    }
}
