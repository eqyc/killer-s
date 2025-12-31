//! 工厂代码值对象

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 工厂代码错误
#[derive(Error, Debug)]
pub enum PlantCodeError {
    /// 工厂代码为空
    #[error("工厂代码不能为空")]
    Empty,
    /// 工厂代码格式无效
    #[error("工厂代码格式无效: {0}")]
    InvalidFormat(String),
    /// 工厂代码长度无效
    #[error("工厂代码长度必须为 4 个字符，实际长度: {0}")]
    InvalidLength(usize),
}

/// 工厂代码值对象
///
/// 工厂代码规则：
/// - 固定长度：4 个字符
/// - 支持字母和数字
/// - 大小写不敏感（统一转为大写）
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlantCode(String);

impl PlantCode {
    /// 固定长度
    pub const LENGTH: usize = 4;

    /// 创建新的工厂代码
    ///
    /// # 参数
    /// * `code` - 工厂代码字符串
    ///
    /// # 错误
    /// - 如果代码为空，返回 `Empty` 错误
    /// - 如果代码长度不为 4，返回 `InvalidLength` 错误
    /// - 如果代码包含非字母数字字符，返回 `InvalidFormat` 错误
    pub fn new(code: impl Into<String>) -> Result<Self, PlantCodeError> {
        let code = code.into().trim().to_uppercase();

        if code.is_empty() {
            return Err(PlantCodeError::Empty);
        }

        let len = code.len();
        if len != Self::LENGTH {
            return Err(PlantCodeError::InvalidLength(len));
        }

        // 验证字符：只允许字母和数字
        if !code.chars().all(|c| c.is_alphanumeric()) {
            return Err(PlantCodeError::InvalidFormat(
                "工厂代码只能包含字母和数字".to_string(),
            ));
        }

        Ok(Self(code))
    }

    /// 获取工厂代码字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 转换为字符串
    pub fn to_string(&self) -> String {
        self.0.clone()
    }
}

impl fmt::Display for PlantCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<String> for PlantCode {
    type Error = PlantCodeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for PlantCode {
    type Error = PlantCodeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_plant_code() {
        let code = PlantCode::new("1000").unwrap();
        assert_eq!(code.as_str(), "1000");
    }

    #[test]
    fn test_case_insensitive() {
        let code = PlantCode::new("p001").unwrap();
        assert_eq!(code.as_str(), "P001");
    }

    #[test]
    fn test_empty_code() {
        let result = PlantCode::new("");
        assert!(matches!(result, Err(PlantCodeError::Empty)));
    }

    #[test]
    fn test_invalid_length() {
        let result = PlantCode::new("100");
        assert!(matches!(result, Err(PlantCodeError::InvalidLength(3))));
    }

    #[test]
    fn test_invalid_characters() {
        let result = PlantCode::new("P-01");
        assert!(matches!(result, Err(PlantCodeError::InvalidFormat(_))));
    }

    #[test]
    fn test_serialization() {
        let code = PlantCode::new("1000").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        let deserialized: PlantCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, deserialized);
    }
}
