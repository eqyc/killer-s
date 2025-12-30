//! 销售订单唯一标识符
//!
//! 封装销售订单的 UUID 标识，提供类型安全的标识符。

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// 销售订单唯一标识符
///
/// 使用 UUID v4 作为底层实现，确保全局唯一性。
/// 通过新类型模式（Newtype Pattern）提供类型安全。
///
/// # 示例
/// ```
/// use sales_service::domain::value_objects::SalesOrderId;
///
/// let id = SalesOrderId::new();
/// println!("订单ID: {}", id);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SalesOrderId(Uuid);

impl SalesOrderId {
    /// 生成新的销售订单ID
    ///
    /// 使用 UUID v4 随机生成唯一标识符
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// 从已有的 UUID 创建销售订单ID
    ///
    /// # 参数
    /// * `uuid` - 已有的 UUID
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// 从字符串解析销售订单ID
    ///
    /// # 参数
    /// * `s` - UUID 格式的字符串
    ///
    /// # 错误
    /// 如果字符串格式不正确，返回解析错误
    pub fn parse(s: &str) -> Result<Self, uuid::Error> {
        Ok(Self(Uuid::parse_str(s)?))
    }

    /// 获取底层 UUID
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// 获取底层 UUID（别名方法，与其他 ID 类型保持一致）
    pub fn value(&self) -> Uuid {
        self.0
    }

    /// 转换为字符串
    pub fn to_string(&self) -> String {
        self.0.to_string()
    }
}

impl Default for SalesOrderId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for SalesOrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for SalesOrderId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl From<Uuid> for SalesOrderId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl From<SalesOrderId> for Uuid {
    fn from(id: SalesOrderId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_generates_unique_ids() {
        let id1 = SalesOrderId::new();
        let id2 = SalesOrderId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_parse_valid_uuid() {
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
        let id = SalesOrderId::parse(uuid_str).unwrap();
        assert_eq!(id.to_string(), uuid_str);
    }

    #[test]
    fn test_parse_invalid_uuid() {
        let result = SalesOrderId::parse("invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_serialization() {
        let id = SalesOrderId::new();
        let json = serde_json::to_string(&id).unwrap();
        let deserialized: SalesOrderId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }
}
