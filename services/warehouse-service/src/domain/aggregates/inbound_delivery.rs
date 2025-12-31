//! 入库交货聚合根
//!
//! 入库交货管理的核心聚合。
//! 封装了入库流程的所有业务规则和不变式。
//!
//! # 主要功能
//! - 创建和管理入库交货单
//! - 管理交货项
//! - 确认收货
//! - 上架管理
//! - 状态流转

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{DeliveryNumber, Quantity};

/// 入库交货错误
#[derive(Error, Debug)]
pub enum InboundDeliveryError {
    /// 状态无效
    #[error("入库交货状态无效: {0}")]
    InvalidStatus(String),
    /// 无效的状态转换
    #[error("无效的状态转换: 从 {from:?} 到 {to:?}")]
    InvalidStatusTransition {
        from: DeliveryStatus,
        to: DeliveryStatus,
    },
    /// 交货项未找到
    #[error("交货项未找到: {0}")]
    ItemNotFound(i32),
    /// 无交货项
    #[error("交货单必须至少有一个交货项")]
    NoItems,
    /// 已确认
    #[error("交货单已确认")]
    AlreadyConfirmed,
    /// 未确认
    #[error("交货单未确认")]
    NotConfirmed,
    /// 数量错误
    #[error("数量错误: {0}")]
    QuantityError(String),
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 交货状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeliveryStatus {
    /// 未指定
    Unspecified,
    /// 已创建
    Created,
    /// 已确认
    Confirmed,
    /// 已拣货（仅出库）
    Picked,
    /// 已打包（仅出库）
    Packed,
    /// 已发货（仅出库）
    Shipped,
    /// 已完成
    Completed,
}

impl Default for DeliveryStatus {
    fn default() -> Self {
        Self::Created
    }
}

impl DeliveryStatus {
    /// 是否可修改
    pub fn is_modifiable(&self) -> bool {
        matches!(self, Self::Created)
    }

    /// 是否已完成
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Completed)
    }
}

/// 交货项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryItem {
    /// 行号
    item_number: i32,
    /// 物料ID
    material_id: Uuid,
    /// 计划数量
    planned_quantity: Quantity,
    /// 实际数量
    actual_quantity: Option<Quantity>,
    /// HU编号
    hu_number: Option<String>,
    /// 批次号
    batch_number: Option<String>,
    /// 仓位编码（上架后）
    storage_bin: Option<String>,
}

impl DeliveryItem {
    /// 创建新的交货项
    pub fn new(item_number: i32, material_id: Uuid, planned_quantity: Quantity) -> Self {
        Self {
            item_number,
            material_id,
            planned_quantity,
            actual_quantity: None,
            hu_number: None,
            batch_number: None,
            storage_bin: None,
        }
    }

    pub fn item_number(&self) -> i32 {
        self.item_number
    }

    pub fn material_id(&self) -> Uuid {
        self.material_id
    }

    pub fn planned_quantity(&self) -> &Quantity {
        &self.planned_quantity
    }

    pub fn actual_quantity(&self) -> Option<&Quantity> {
        self.actual_quantity.as_ref()
    }

    pub fn hu_number(&self) -> Option<&str> {
        self.hu_number.as_deref()
    }

    pub fn batch_number(&self) -> Option<&str> {
        self.batch_number.as_deref()
    }

    pub fn storage_bin(&self) -> Option<&str> {
        self.storage_bin.as_deref()
    }

    /// 设置实际数量
    pub fn set_actual_quantity(&mut self, quantity: Quantity) {
        self.actual_quantity = Some(quantity);
    }

    /// 设置HU编号
    pub fn set_hu_number(&mut self, hu_number: impl Into<String>) {
        self.hu_number = Some(hu_number.into());
    }

    /// 设置批次号
    pub fn set_batch_number(&mut self, batch_number: impl Into<String>) {
        self.batch_number = Some(batch_number.into());
    }

    /// 设置仓位
    pub fn set_storage_bin(&mut self, storage_bin: impl Into<String>) {
        self.storage_bin = Some(storage_bin.into());
    }

    /// 是否已上架
    pub fn is_putaway(&self) -> bool {
        self.storage_bin.is_some()
    }
}

/// 入库交货聚合根
///
/// 管理从供应商到仓库的入库流程。
///
/// # 不变式
/// - 交货单号必须唯一
/// - 必须至少有一个交货项
/// - 已完成的交货单不能修改
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundDelivery {
    // ========== 标识 ==========
    /// 交货单唯一ID
    id: Uuid,
    /// 交货单号
    delivery_number: DeliveryNumber,
    /// 租户ID
    tenant_id: String,

    // ========== 状态 ==========
    /// 交货状态
    status: DeliveryStatus,

    // ========== 业务信息 ==========
    /// 供应商ID
    vendor_id: Uuid,
    /// 关联采购订单号
    po_number: Option<String>,

    // ========== 交货项 ==========
    /// 交货项列表
    items: Vec<DeliveryItem>,

    // ========== 日期 ==========
    /// 计划到货日期
    planned_arrival: Option<NaiveDateTime>,
    /// 实际到货日期
    actual_arrival: Option<NaiveDateTime>,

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

impl InboundDelivery {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的入库交货单
    ///
    /// # 参数
    /// * `tenant_id` - 租户ID
    /// * `vendor_id` - 供应商ID
    /// * `po_number` - 采购订单号
    /// * `items` - 交货项列表
    /// * `planned_arrival` - 计划到货日期
    /// * `created_by` - 创建人
    pub fn new(
        tenant_id: impl Into<String>,
        vendor_id: Uuid,
        po_number: Option<String>,
        items: Vec<DeliveryItem>,
        planned_arrival: Option<NaiveDateTime>,
        created_by: impl Into<String>,
    ) -> Result<Self, InboundDeliveryError> {
        if items.is_empty() {
            return Err(InboundDeliveryError::NoItems);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            delivery_number: DeliveryNumber::generate_inbound(
                now.year() as u16,
                (now.timestamp() % 1000000) as u32,
            ),
            tenant_id: tenant_id.into(),
            status: DeliveryStatus::Created,
            vendor_id,
            po_number,
            items,
            planned_arrival,
            actual_arrival: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    // =========================================================================
    // 访问器方法
    // =========================================================================

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn delivery_number(&self) -> &DeliveryNumber {
        &self.delivery_number
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn status(&self) -> DeliveryStatus {
        self.status
    }

    pub fn vendor_id(&self) -> Uuid {
        self.vendor_id
    }

    pub fn po_number(&self) -> Option<&str> {
        self.po_number.as_deref()
    }

    pub fn items(&self) -> &[DeliveryItem] {
        &self.items
    }

    pub fn planned_arrival(&self) -> Option<NaiveDateTime> {
        self.planned_arrival
    }

    pub fn actual_arrival(&self) -> Option<NaiveDateTime> {
        self.actual_arrival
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
    // 交货项管理
    // =========================================================================

    /// 查找交货项
    pub fn find_item(&self, item_number: i32) -> Option<&DeliveryItem> {
        self.items.iter().find(|i| i.item_number() == item_number)
    }

    /// 查找交货项（可变）
    pub fn find_item_mut(&mut self, item_number: i32) -> Option<&mut DeliveryItem> {
        self.items
            .iter_mut()
            .find(|i| i.item_number() == item_number)
    }

    // =========================================================================
    // 状态流转
    // =========================================================================

    /// 确认收货
    pub fn confirm(
        &mut self,
        actual_arrival: NaiveDateTime,
        confirmed_by: impl Into<String>,
    ) -> Result<(), InboundDeliveryError> {
        if self.status != DeliveryStatus::Created {
            return Err(InboundDeliveryError::InvalidStatusTransition {
                from: self.status,
                to: DeliveryStatus::Confirmed,
            });
        }

        self.status = DeliveryStatus::Confirmed;
        self.actual_arrival = Some(actual_arrival);
        self.touch(confirmed_by);
        Ok(())
    }

    /// 上架
    pub fn putaway(
        &mut self,
        item_number: i32,
        storage_bin: impl Into<String>,
        quantity: Quantity,
        putaway_by: impl Into<String>,
    ) -> Result<(), InboundDeliveryError> {
        if self.status != DeliveryStatus::Confirmed {
            return Err(InboundDeliveryError::NotConfirmed);
        }

        let item = self
            .find_item_mut(item_number)
            .ok_or(InboundDeliveryError::ItemNotFound(item_number))?;

        item.set_storage_bin(storage_bin);
        item.set_actual_quantity(quantity);

        // 检查是否所有项都已上架
        if self.items.iter().all(|i| i.is_putaway()) {
            self.status = DeliveryStatus::Completed;
        }

        self.touch(putaway_by);
        Ok(())
    }

    // =========================================================================
    // 辅助方法
    // =========================================================================

    /// 确保可修改
    fn ensure_modifiable(&self) -> Result<(), InboundDeliveryError> {
        if !self.status.is_modifiable() {
            return Err(InboundDeliveryError::InvalidStatus(format!(
                "交货单状态 {:?} 不可修改",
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
    pub fn check_version(&self, expected: i64) -> Result<(), InboundDeliveryError> {
        if self.version != expected {
            return Err(InboundDeliveryError::VersionConflict {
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

    fn create_test_delivery() -> InboundDelivery {
        let items = vec![
            DeliveryItem::new(10, Uuid::new_v4(), Quantity::new(dec!(100), "EA")),
            DeliveryItem::new(20, Uuid::new_v4(), Quantity::new(dec!(50), "EA")),
        ];

        InboundDelivery::new(
            "tenant-1",
            Uuid::new_v4(),
            Some("PO-001".to_string()),
            items,
            None,
            "test-user",
        )
        .unwrap()
    }

    #[test]
    fn test_create_delivery() {
        let delivery = create_test_delivery();
        assert_eq!(delivery.status(), DeliveryStatus::Created);
        assert_eq!(delivery.items().len(), 2);
        assert_eq!(delivery.version(), 1);
    }

    #[test]
    fn test_create_without_items_fails() {
        let result = InboundDelivery::new(
            "tenant-1",
            Uuid::new_v4(),
            None,
            vec![],
            None,
            "user",
        );
        assert!(matches!(result, Err(InboundDeliveryError::NoItems)));
    }

    #[test]
    fn test_confirm_delivery() {
        let mut delivery = create_test_delivery();
        let arrival = Utc::now().naive_utc();

        delivery.confirm(arrival, "user").unwrap();
        assert_eq!(delivery.status(), DeliveryStatus::Confirmed);
        assert_eq!(delivery.actual_arrival(), Some(arrival));
    }

    #[test]
    fn test_putaway() {
        let mut delivery = create_test_delivery();
        delivery.confirm(Utc::now().naive_utc(), "user").unwrap();

        // 上架第一项
        delivery
            .putaway(10, "A-01-01", Quantity::new(dec!(100), "EA"), "user")
            .unwrap();

        let item = delivery.find_item(10).unwrap();
        assert!(item.is_putaway());
        assert_eq!(item.storage_bin(), Some("A-01-01"));

        // 状态应该还是 Confirmed，因为还有一项未上架
        assert_eq!(delivery.status(), DeliveryStatus::Confirmed);

        // 上架第二项
        delivery
            .putaway(20, "A-01-02", Quantity::new(dec!(50), "EA"), "user")
            .unwrap();

        // 现在应该完成了
        assert_eq!(delivery.status(), DeliveryStatus::Completed);
    }

    #[test]
    fn test_putaway_before_confirm_fails() {
        let mut delivery = create_test_delivery();

        let result = delivery.putaway(10, "A-01-01", Quantity::new(dec!(100), "EA"), "user");
        assert!(matches!(result, Err(InboundDeliveryError::NotConfirmed)));
    }

    #[test]
    fn test_version_check() {
        let delivery = create_test_delivery();
        assert!(delivery.check_version(1).is_ok());
        assert!(delivery.check_version(2).is_err());
    }
}
