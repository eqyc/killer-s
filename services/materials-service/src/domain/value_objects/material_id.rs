//! 物料 ID 值对象
//!
//! 用于唯一标识物料实体。

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// 物料 ID 值对象
///
/// 物料的全局唯一标识符，基于 UUID 实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaterialId(Uuid);

impl MaterialId {
    /// 生成新的物料 ID
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// 从现有的 UUID 创建物料 ID
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// 从字符串解析物料 ID
    ///
    /// # 错误
    /// 如果字符串不是有效的 UUID 格式，返回错误
    pub fn parse(s: &str) -> Result<Self, uuid::Error> {
        Ok(Self(Uuid::parse_str(s)?))
    }

    /// 获取内部的 UUID
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// 转换为字符串
    pub fn to_string(&self) -> String {
        self.0.to_string()
    }
}

impl Default for MaterialId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for MaterialId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for MaterialId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl From<MaterialId> for Uuid {
    fn from(id: MaterialId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let id1 = MaterialId::new();
        let id2 = MaterialId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_parse() {
        let uuid = Uuid::new_v4();
        let id = MaterialId::parse(&uuid.to_string()).unwrap();
        assert_eq!(id.as_uuid(), uuid);
    }

    #[test]
    fn test_serialization() {
        let id = MaterialId::new();
        let json = serde_json::to_string(&id).unwrap();
        let deserialized: MaterialId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }

    #[test]
    fn test_display() {
        let uuid = Uuid::new_v4();
        let id = MaterialId::from_uuid(uuid);
        assert_eq!(format!("{}", id), uuid.to_string());
    }
}
