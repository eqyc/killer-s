//! 物料编号值对象
//!
//! 物料编号是物料的业务标识符，支持内部编号和外部编号。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 物料编号错误
#[derive(Error, Debug)]
pub enum MaterialNumberError {
    /// 物料编号为空
    #[error("物料编号不能为空")]
    Empty,
    /// 物料编号格式无效
    #[error("物料编号格式无效: {0}")]
    InvalidFormat(String),
    /// 物料编号长度无效
    #[error("物料编号长度必须在 {min} 到 {max} 之间，实际长度: {actual}")]
    InvalidLength { min: usize, max: usize, actual: usize },
}

/// 物料编号值对象
///
/// 物料编号规则���
/// - 长度：1-40 个字符
/// - 支持字母、数字、连字符和下划线
/// - 大小写不敏感（统一转为大写）
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaterialNumber(String);

impl MaterialNumber {
    /// 最小长度
    pub const MIN_LENGTH: usize = 1;
    /// 最大长度
    pub const MAX_LENGTH: usize = 40;

    /// 创建新的物料编号
    ///
    /// # 参数
    /// * `number` - 物料编号字符串
    ///
    /// # 错误
    /// - 如果编号为空，返回 `Empty` 错误
    /// - 如果编号长度不符合要求，返回 `InvalidLength` 错误
    /// - 如果编号包含非法字符，返回 `InvalidFormat` 错误
    pub fn new(number: impl Into<String>) -> Result<Self, MaterialNumberError> {
        let number = number.into().trim().to_uppercase();

        if number.is_empty() {
            return Err(MaterialNumberError::Empty);
        }

        let len = number.len();
        if len < Self::MIN_LENGTH || len > Self::MAX_LENGTH {
            return Err(MaterialNumberError::InvalidLength {
                min: Self::MIN_LENGTH,
                max: Self::MAX_LENGTH,
                actual: len,
            });
        }

        // 验证字符：只允许字母、数字、连字符和下划线
        if !number.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(MaterialNumberError::InvalidFormat(
                "物料编号只能包含字母、数字、连字符和下划线".to_string(),
            ));
        }

        Ok(Self(number))
    }

    /// 获取物料编号字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 转换为字符串
    pub fn to_string(&self) -> String {
        self.0.clone()
    }
}

impl fmt::Display for MaterialNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<String> for MaterialNumber {
    type Error = MaterialNumberError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for MaterialNumber {
    type Error = MaterialNumberError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_material_number() {
        let number = MaterialNumber::new("MAT-001").unwrap();
        assert_eq!(number.as_str(), "MAT-001");
    }

    #[test]
    fn test_case_insensitive() {
        let number = MaterialNumber::new("mat-001").unwrap();
        assert_eq!(number.as_str(), "MAT-001");
    }

    #[test]
    fn test_empty_number() {
        let result = MaterialNumber::new("");
        assert!(matches!(result, Err(MaterialNumberError::Empty)));
    }

    #[test]
    fn test_too_long() {
        let long_number = "A".repeat(41);
        let result = MaterialNumber::new(long_number);
        assert!(matches!(result, Err(MaterialNumberError::InvalidLength { .. })));
    }

    #[test]
    fn test_invalid_characters() {
        let result = MaterialNumber::new("MAT@001");
        assert!(matches!(result, Err(MaterialNumberError::InvalidFormat(_))));
    }

    #[test]
    fn test_serialization() {
        let number = MaterialNumber::new("MAT-001").unwrap();
        let json = serde_json::to_string(&number).unwrap();
        let deserialized: MaterialNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(number, deserialized);
    }
}
