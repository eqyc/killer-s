//! 业务伙伴ID值对象
//!
//! 业务伙伴实体的强类型标识符。
//! 使用 UUID v4 作为底层实现，确保全局唯一性。

use domain_primitives::impl_entity_id;

// 使用宏生成 BusinessPartnerId 类型
// 该宏会自动生成以下功能：
// - new() - 创建新的随机ID
// - from_uuid(uuid) - 从现有UUID创建
// - value() - 获取底层UUID值
// - Display, FromStr 等 trait 实现
impl_entity_id!(BusinessPartnerId);

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_create_new_id() {
        let id = BusinessPartnerId::new();
        assert!(!id.value().is_nil());
    }

    #[test]
    fn test_id_roundtrip() {
        let id = BusinessPartnerId::new();
        let s = id.to_string();
        let parsed = BusinessPartnerId::from_str(&s).unwrap();
        assert_eq!(id, parsed);
    }
}
