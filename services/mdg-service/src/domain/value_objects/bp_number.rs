//! 业务伙伴编号值对象
//!
//! 人类可读的业务伙伴唯一标识符。
//!
//! # 格式
//! `BP-{租户前缀}-{序列号}`
//!
//! # 示例
//! - `BP-001-00000001` - 租户001的第1个业务伙伴
//! - `BP-ABC-00000042` - 租户ABC的第42个业务伙伴

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 业务伙伴编号
///
/// 不可变值对象，保证编号格式的一致性和有效性。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BpNumber(String);

/// BP编号验证错误
#[derive(Error, Debug, PartialEq, Eq)]
pub enum BpNumberError {
    #[error("无效的BP编号格式: {0}")]
    InvalidFormat(String),
    #[error("BP编号不能为空")]
    Empty,
}

impl BpNumber {
    /// 创建新的BP编号（带验证）
    ///
    /// # 参数
    /// * `value` - BP编号字符串，必须以 "BP-" 开头
    ///
    /// # 返回
    /// 成功返回 `BpNumber`，格式无效返回 `BpNumberError`
    ///
    /// # 示例
    /// ```ignore
    /// let bp = BpNumber::new("BP-001-00000001")?;
    /// ```
    pub fn new(value: impl Into<String>) -> Result<Self, BpNumberError> {
        let value = value.into();
        if value.is_empty() {
            return Err(BpNumberError::Empty);
        }
        // 基本验证：必须以 BP- 开头
        if !value.starts_with("BP-") {
            return Err(BpNumberError::InvalidFormat(value));
        }
        Ok(Self(value))
    }

    /// 为租户生成新的BP编号
    ///
    /// # 参数
    /// * `tenant_prefix` - 租户前缀（通常是3位数字或字母）
    /// * `sequence` - 序列号
    ///
    /// # 返回
    /// 格式化的BP编号
    ///
    /// # 示例
    /// ```ignore
    /// let bp = BpNumber::generate("001", 1);
    /// assert_eq!(bp.value(), "BP-001-00000001");
    /// ```
    pub fn generate(tenant_prefix: &str, sequence: u64) -> Self {
        Self(format!("BP-{}-{:08}", tenant_prefix, sequence))
    }

    /// 获取编号原始值
    pub fn value(&self) -> &str {
        &self.0
    }

    /// 从原始值创建（不验证，用于数据库加载）
    ///
    /// # 警告
    /// 此方法跳过验证，仅用于从可信数据源（如数据库）加载数据
    pub fn from_raw(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for BpNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for BpNumber {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_bp_number() {
        let bp = BpNumber::generate("001", 1);
        assert_eq!(bp.value(), "BP-001-00000001");
    }

    #[test]
    fn test_valid_bp_number() {
        let bp = BpNumber::new("BP-001-00000001").unwrap();
        assert_eq!(bp.value(), "BP-001-00000001");
    }

    #[test]
    fn test_invalid_format() {
        let result = BpNumber::new("INVALID");
        assert!(matches!(result, Err(BpNumberError::InvalidFormat(_))));
    }

    #[test]
    fn test_empty_bp_number() {
        let result = BpNumber::new("");
        assert!(matches!(result, Err(BpNumberError::Empty)));
    }
}
