//! 产品 ID 值对象

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 产品 ID 错误
#[derive(Error, Debug)]
pub enum ProductIdError {
    /// 产品 ID 为空
    #[error("产品 ID 不能为空")]
    Empty,
    /// 产品 ID 格式无效
    #[error("产品 ID 格式无效: {0}")]
    InvalidFormat(String),
}

/// 产品 ID
///
/// 表示供应链中的产品/物料标识。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProductId(String);

impl ProductId {
    /// 创建新的产品 ID
    ///
    /// # 参数
    /// * `id` - 产品标识字符串
    ///
    /// # 错误
    /// 如果 ID 为空或格式无效，返回错误
    pub fn new(id: impl Into<String>) -> Result<Self, ProductIdError> {
        let id = id.into().trim().to_uppercase();

        if id.is_empty() {
            return Err(ProductIdError::Empty);
        }

        // 验证格式：只允许字母、数字、下划线和连字符
        if !id.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            return Err(ProductIdError::InvalidFormat(id));
        }

        Ok(Self(id))
    }

    /// 获取产品 ID 字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 转换为 String
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for ProductId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<String> for ProductId {
    type Error = ProductIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for ProductId {
    type Error = ProductIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let id = ProductId::new("MAT-001").unwrap();
        assert_eq!(id.as_str(), "MAT-001");
    }

    #[test]
    fn test_empty() {
        let result = ProductId::new("");
        assert!(matches!(result, Err(ProductIdError::Empty)));
    }

    #[test]
    fn test_invalid_format() {
        let result = ProductId::new("MAT@001");
        assert!(matches!(result, Err(ProductIdError::InvalidFormat(_))));
    }

    #[test]
    fn test_case_normalization() {
        let id = ProductId::new("mat-001").unwrap();
        assert_eq!(id.as_str(), "MAT-001");
    }

    #[test]
    fn test_display() {
        let id = ProductId::new("PROD_123").unwrap();
        assert_eq!(format!("{}", id), "PROD_123");
    }
}
