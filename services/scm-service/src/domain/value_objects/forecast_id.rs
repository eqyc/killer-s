//! 预测 ID 值对象

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// 预测 ID
///
/// 需求预测的全局唯一标识符。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ForecastId(Uuid);

impl ForecastId {
    /// 生成新的预测 ID
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// 从 UUID 创建预测 ID
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// 从字符串解析预测 ID
    pub fn parse(s: &str) -> Result<Self, uuid::Error> {
        Ok(Self(Uuid::parse_str(s)?))
    }

    /// 获取内部 UUID
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// 转换为字符串
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }
}

impl Default for ForecastId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ForecastId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ForecastId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl From<ForecastId> for Uuid {
    fn from(id: ForecastId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let id1 = ForecastId::new();
        let id2 = ForecastId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_parse() {
        let uuid = Uuid::new_v4();
        let id = ForecastId::parse(&uuid.to_string()).unwrap();
        assert_eq!(id.as_uuid(), uuid);
    }

    #[test]
    fn test_display() {
        let uuid = Uuid::new_v4();
        let id = ForecastId::from_uuid(uuid);
        assert_eq!(format!("{}", id), uuid.to_string());
    }
}
