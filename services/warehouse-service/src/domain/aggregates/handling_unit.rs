//! 处理单元聚合根
//!
//! 处理单元（Handling Unit, HU）是物流管理的基本包装单位。
//! 封装了HU管理的所有业务规则和不变式。
//!
//! # 主要功能
//! - 创建和管理处理单元
//! - 打包和解包物料
//! - 重量管理
//! - 状态流转

use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{HUNumber, Quantity, WarehouseNumber};

/// 处理单元错误
#[derive(Error, Debug)]
pub enum HandlingUnitError {
    /// 状态无效
    #[error("处理单元状态无效: {0}")]
    InvalidStatus(String),
    /// 已打包
    #[error("处理单元已打包")]
    AlreadyPacked,
    /// 未打包
    #[error("处理单元未打包")]
    NotPacked,
    /// 已发货
    #[error("处理单元已发货")]
    AlreadyShipped,
    /// 物料项为空
    #[error("处理单元必须至少包含一项物料")]
    NoItems,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 处理单元类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HandlingUnitType {
    /// 未指定
    Unspecified,
    /// 托盘
    Pallet,
    /// 纸箱
    Carton,
    /// 容器
    Container,
}

impl Default for HandlingUnitType {
    fn default() -> Self {
        Self::Carton
    }
}

impl HandlingUnitType {
    /// 获取类型描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::Unspecified => "未指定",
            Self::Pallet => "托盘",
            Self::Carton => "纸箱",
            Self::Container => "容器",
        }
    }
}

/// 处理单元状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HandlingUnitStatus {
    /// 已创建
    Created,
    /// 已打包
    Packed,
    /// 已发货
    Shipped,
    /// 已接收
    Received,
    /// 已解包
    Unpacked,
}

impl Default for HandlingUnitStatus {
    fn default() -> Self {
        Self::Created
    }
}

impl HandlingUnitStatus {
    /// 是否可修改
    pub fn is_modifiable(&self) -> bool {
        matches!(self, Self::Created | Self::Packed)
    }

    /// 是否已完成
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Unpacked)
    }
}

/// 处理单元包装项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HUPackItem {
    /// 物料ID
    material_id: Uuid,
    /// 数量
    quantity: Quantity,
    /// 批次号
    batch_number: Option<String>,
    /// 序列号
    serial_number: Option<String>,
}

impl HUPackItem {
    /// 创建新的包装项
    pub fn new(
        material_id: Uuid,
        quantity: Quantity,
        batch_number: Option<String>,
        serial_number: Option<String>,
    ) -> Self {
        Self {
            material_id,
            quantity,
            batch_number,
            serial_number,
        }
    }

    pub fn material_id(&self) -> Uuid {
        self.material_id
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    pub fn batch_number(&self) -> Option<&str> {
        self.batch_number.as_deref()
    }

    pub fn serial_number(&self) -> Option<&str> {
        self.serial_number.as_deref()
    }
}

/// 处理单元聚合根
///
/// HU是仓库物料打包和移动的基本单位。
///
/// # 不变式
/// - HU编号必须唯一
/// - 已发货的HU不能修改
/// - 打包的HU必须包含至少一项物料
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandlingUnit {
    // ========== 标识 ==========
    /// HU唯一ID
    id: Uuid,
    /// HU编号
    hu_number: HUNumber,
    /// 租户ID
    tenant_id: String,

    // ========== 类型与状态 ==========
    /// HU类型
    hu_type: HandlingUnitType,
    /// HU状态
    status: HandlingUnitStatus,

    // ========== 仓库信息 ==========
    /// 仓库编号
    warehouse_number: WarehouseNumber,

    // ========== 打包信息 ==========
    /// 打包物料项
    packed_items: Vec<HUPackItem>,
    /// 毛重（公斤）
    gross_weight: Option<Decimal>,
    /// 净重（公斤）
    net_weight: Option<Decimal>,

    // ========== 嵌套HU（可选） ==========
    /// 父HU ID（如果这是一个子HU）
    parent_hu_id: Option<Uuid>,
    /// 子HU ID列表（如果这是一个父HU）
    child_hu_ids: Vec<Uuid>,

    // ========== 审计 ==========
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 更新时间
    updated_at: NaiveDateTime,
    /// 更新人
    updated_by: String,

    // ========== 版本控制 ==========
    /// 乐观锁版本号
    version: i64,
}

impl HandlingUnit {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的处理单元
    ///
    /// # 参数
    /// * `tenant_id` - 租户ID
    /// * `warehouse_number` - 仓库编号
    /// * `hu_type` - HU类型
    /// * `created_by` - 创建人
    pub fn new(
        tenant_id: impl Into<String>,
        warehouse_number: WarehouseNumber,
        hu_type: HandlingUnitType,
        created_by: impl Into<String>,
    ) -> Self {
        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Self {
            id: Uuid::new_v4(),
            hu_number: HUNumber::generate(),
            tenant_id: tenant_id.into(),
            hu_type,
            status: HandlingUnitStatus::Created,
            warehouse_number,
            packed_items: Vec::new(),
            gross_weight: None,
            net_weight: None,
            parent_hu_id: None,
            child_hu_ids: Vec::new(),
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        }
    }

    // =========================================================================
    // 访问器方法
    // =========================================================================

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn hu_number(&self) -> &HUNumber {
        &self.hu_number
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn hu_type(&self) -> HandlingUnitType {
        self.hu_type
    }

    pub fn status(&self) -> HandlingUnitStatus {
        self.status
    }

    pub fn warehouse_number(&self) -> &WarehouseNumber {
        &self.warehouse_number
    }

    pub fn packed_items(&self) -> &[HUPackItem] {
        &self.packed_items
    }

    pub fn gross_weight(&self) -> Option<Decimal> {
        self.gross_weight
    }

    pub fn net_weight(&self) -> Option<Decimal> {
        self.net_weight
    }

    pub fn parent_hu_id(&self) -> Option<Uuid> {
        self.parent_hu_id
    }

    pub fn child_hu_ids(&self) -> &[Uuid] {
        &self.child_hu_ids
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    // =========================================================================
    // 打包管理
    // =========================================================================

    /// 打包物料
    pub fn pack(
        &mut self,
        items: Vec<HUPackItem>,
        gross_weight: Option<Decimal>,
        net_weight: Option<Decimal>,
        packed_by: impl Into<String>,
    ) -> Result<(), HandlingUnitError> {
        // 检查状态
        if self.status != HandlingUnitStatus::Created {
            return Err(HandlingUnitError::AlreadyPacked);
        }

        // 验证至少有一项物料
        if items.is_empty() {
            return Err(HandlingUnitError::NoItems);
        }

        self.packed_items = items;
        self.gross_weight = gross_weight;
        self.net_weight = net_weight;
        self.status = HandlingUnitStatus::Packed;
        self.touch(packed_by);
        Ok(())
    }

    /// 解包
    pub fn unpack(&mut self, unpacked_by: impl Into<String>) -> Result<(), HandlingUnitError> {
        // 检查状态
        if self.status == HandlingUnitStatus::Created {
            return Err(HandlingUnitError::NotPacked);
        }
        if self.status == HandlingUnitStatus::Unpacked {
            return Ok(()); // 已经解包，忽略
        }

        self.packed_items.clear();
        self.gross_weight = None;
        self.net_weight = None;
        self.status = HandlingUnitStatus::Unpacked;
        self.touch(unpacked_by);
        Ok(())
    }

    // =========================================================================
    // 状态流转
    // =========================================================================

    /// 标记为已发货
    pub fn mark_as_shipped(&mut self, updated_by: impl Into<String>) -> Result<(), HandlingUnitError> {
        if self.status != HandlingUnitStatus::Packed {
            return Err(HandlingUnitError::InvalidStatus(format!(
                "只有已打包的HU可以发货，当前状态: {:?}",
                self.status
            )));
        }

        self.status = HandlingUnitStatus::Shipped;
        self.touch(updated_by);
        Ok(())
    }

    /// 标记为已接收
    pub fn mark_as_received(
        &mut self,
        updated_by: impl Into<String>,
    ) -> Result<(), HandlingUnitError> {
        if self.status != HandlingUnitStatus::Shipped {
            return Err(HandlingUnitError::InvalidStatus(format!(
                "只有已发货的HU可以接收，当前状态: {:?}",
                self.status
            )));
        }

        self.status = HandlingUnitStatus::Received;
        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 嵌套HU管理
    // =========================================================================

    /// 添加子HU
    pub fn add_child_hu(
        &mut self,
        child_hu_id: Uuid,
        updated_by: impl Into<String>,
    ) -> Result<(), HandlingUnitError> {
        if self.status == HandlingUnitStatus::Shipped {
            return Err(HandlingUnitError::AlreadyShipped);
        }

        if !self.child_hu_ids.contains(&child_hu_id) {
            self.child_hu_ids.push(child_hu_id);
            self.touch(updated_by);
        }
        Ok(())
    }

    /// 设置父HU
    pub fn set_parent_hu(
        &mut self,
        parent_hu_id: Uuid,
        updated_by: impl Into<String>,
    ) -> Result<(), HandlingUnitError> {
        if self.status == HandlingUnitStatus::Shipped {
            return Err(HandlingUnitError::AlreadyShipped);
        }

        self.parent_hu_id = Some(parent_hu_id);
        self.touch(updated_by);
        Ok(())
    }

    /// 是否为嵌套HU
    pub fn is_nested(&self) -> bool {
        self.parent_hu_id.is_some() || !self.child_hu_ids.is_empty()
    }

    // =========================================================================
    // 辅助方法
    // =========================================================================

    /// 确保可修改
    fn ensure_modifiable(&self) -> Result<(), HandlingUnitError> {
        if !self.status.is_modifiable() {
            return Err(HandlingUnitError::InvalidStatus(format!(
                "HU状态 {:?} 不可修改",
                self.status
            )));
        }
        Ok(())
    }

    /// 更新时间戳
    fn touch(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查乐观锁版本
    pub fn check_version(&self, expected: i64) -> Result<(), HandlingUnitError> {
        if self.version != expected {
            return Err(HandlingUnitError::VersionConflict {
                expected,
                actual: self.version,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_hu() -> HandlingUnit {
        HandlingUnit::new(
            "tenant-1",
            WarehouseNumber::new("0001").unwrap(),
            HandlingUnitType::Carton,
            "test-user",
        )
    }

    #[test]
    fn test_create_hu() {
        let hu = create_test_hu();
        assert_eq!(hu.status(), HandlingUnitStatus::Created);
        assert_eq!(hu.hu_type(), HandlingUnitType::Carton);
        assert_eq!(hu.version(), 1);
    }

    #[test]
    fn test_pack_hu() {
        let mut hu = create_test_hu();

        let items = vec![HUPackItem::new(
            Uuid::new_v4(),
            Quantity::new(dec!(10), "EA"),
            None,
            None,
        )];

        hu.pack(items, Some(dec!(50)), Some(dec!(45)), "user")
            .unwrap();

        assert_eq!(hu.status(), HandlingUnitStatus::Packed);
        assert_eq!(hu.packed_items().len(), 1);
        assert_eq!(hu.gross_weight(), Some(dec!(50)));
    }

    #[test]
    fn test_pack_empty_items_fails() {
        let mut hu = create_test_hu();
        let result = hu.pack(vec![], None, None, "user");
        assert!(matches!(result, Err(HandlingUnitError::NoItems)));
    }

    #[test]
    fn test_pack_twice_fails() {
        let mut hu = create_test_hu();

        let items = vec![HUPackItem::new(
            Uuid::new_v4(),
            Quantity::new(dec!(10), "EA"),
            None,
            None,
        )];

        hu.pack(items.clone(), None, None, "user").unwrap();

        let result = hu.pack(items, None, None, "user");
        assert!(matches!(result, Err(HandlingUnitError::AlreadyPacked)));
    }

    #[test]
    fn test_ship_and_receive() {
        let mut hu = create_test_hu();

        let items = vec![HUPackItem::new(
            Uuid::new_v4(),
            Quantity::new(dec!(10), "EA"),
            None,
            None,
        )];

        hu.pack(items, None, None, "user").unwrap();
        hu.mark_as_shipped("user").unwrap();
        assert_eq!(hu.status(), HandlingUnitStatus::Shipped);

        hu.mark_as_received("user").unwrap();
        assert_eq!(hu.status(), HandlingUnitStatus::Received);
    }

    #[test]
    fn test_unpack() {
        let mut hu = create_test_hu();

        let items = vec![HUPackItem::new(
            Uuid::new_v4(),
            Quantity::new(dec!(10), "EA"),
            None,
            None,
        )];

        hu.pack(items, None, None, "user").unwrap();
        hu.unpack("user").unwrap();

        assert_eq!(hu.status(), HandlingUnitStatus::Unpacked);
        assert_eq!(hu.packed_items().len(), 0);
    }

    #[test]
    fn test_nested_hu() {
        let mut parent_hu = create_test_hu();
        let child_id = Uuid::new_v4();

        parent_hu.add_child_hu(child_id, "user").unwrap();
        assert!(parent_hu.is_nested());
        assert_eq!(parent_hu.child_hu_ids().len(), 1);
    }

    #[test]
    fn test_version_check() {
        let hu = create_test_hu();
        assert!(hu.check_version(1).is_ok());
        assert!(hu.check_version(2).is_err());
    }
}
