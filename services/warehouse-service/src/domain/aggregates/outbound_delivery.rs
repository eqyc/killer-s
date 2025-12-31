//! 出库交货聚合根
//!
//! 出库交货管理的核心聚合。
//! 封装了出库流程的所有业务规则和不变式。
//!
//! # 主要功能
//! - 创建和管理出库交货单
//! - 管理交货项
//! - 拣货管理
//! - 打包管理
//! - 发货管理
//! - 状态流转

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{DeliveryNumber, Quantity};

// 重用 InboundDelivery 中的 DeliveryStatus 和 DeliveryItem
use super::inbound_delivery::{DeliveryItem, DeliveryStatus};

/// 出库交货错误
#[derive(Error, Debug)]
pub enum OutboundDeliveryError {
    /// 状态无效
    #[error("出库交货状态无效: {0}")]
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
    /// 未拣货
    #[error("交货单未拣货")]
    NotPicked,
    /// 未打包
    #[error("交货单未打包")]
    NotPacked,
    /// 已发货
    #[error("交货单已发货")]
    AlreadyShipped,
    /// 数量错误
    #[error("数量错误: {0}")]
    QuantityError(String),
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 出库交货聚合根
///
/// 管理从仓库到客户的出库流程。
///
/// # 不变式
/// - 交货单号必须唯一
/// - 必须至少有一个交货项
/// - 必须先拣货才能打包
/// - 必须先打包才能发货
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboundDelivery {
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
    /// 客户ID
    customer_id: Uuid,
    /// 关联销售订单号
    sales_order_number: Option<String>,

    // ========== 交货项 ==========
    /// 交货项列表
    items: Vec<DeliveryItem>,

    // ========== HU信息 ==========
    /// 打包的HU编号列表
    hu_numbers: Vec<String>,

    // ========== 日期 ==========
    /// 计划发货日期
    planned_ship: Option<NaiveDateTime>,
    /// 实际发货日期
    actual_ship: Option<NaiveDateTime>,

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

impl OutboundDelivery {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的出库交货单
    ///
    /// # 参数
    /// * `tenant_id` - 租户ID
    /// * `customer_id` - 客户ID
    /// * `sales_order_number` - 销售订单号
    /// * `items` - 交货项列表
    /// * `planned_ship` - 计划发货日期
    /// * `created_by` - 创建人
    pub fn new(
        tenant_id: impl Into<String>,
        customer_id: Uuid,
        sales_order_number: Option<String>,
        items: Vec<DeliveryItem>,
        planned_ship: Option<NaiveDateTime>,
        created_by: impl Into<String>,
    ) -> Result<Self, OutboundDeliveryError> {
        if items.is_empty() {
            return Err(OutboundDeliveryError::NoItems);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            delivery_number: DeliveryNumber::generate_outbound(
                now.year() as u16,
                (now.timestamp() % 1000000) as u32,
            ),
            tenant_id: tenant_id.into(),
            status: DeliveryStatus::Created,
            customer_id,
            sales_order_number,
            items,
            hu_numbers: Vec::new(),
            planned_ship,
            actual_ship: None,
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

    pub fn customer_id(&self) -> Uuid {
        self.customer_id
    }

    pub fn sales_order_number(&self) -> Option<&str> {
        self.sales_order_number.as_deref()
    }

    pub fn items(&self) -> &[DeliveryItem] {
        &self.items
    }

    pub fn hu_numbers(&self) -> &[String] {
        &self.hu_numbers
    }

    pub fn planned_ship(&self) -> Option<NaiveDateTime> {
        self.planned_ship
    }

    pub fn actual_ship(&self) -> Option<NaiveDateTime> {
        self.actual_ship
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

    /// 拣货
    pub fn pick(
        &mut self,
        item_number: i32,
        storage_bin: impl Into<String>,
        quantity: Quantity,
        picked_by: impl Into<String>,
    ) -> Result<(), OutboundDeliveryError> {
        if self.status != DeliveryStatus::Created {
            return Err(OutboundDeliveryError::InvalidStatusTransition {
                from: self.status,
                to: DeliveryStatus::Picked,
            });
        }

        let item = self
            .find_item_mut(item_number)
            .ok_or(OutboundDeliveryError::ItemNotFound(item_number))?;

        item.set_storage_bin(storage_bin);
        item.set_actual_quantity(quantity);

        // 检查是否所有项都已拣货
        if self
            .items
            .iter()
            .all(|i| i.actual_quantity().is_some())
        {
            self.status = DeliveryStatus::Picked;
        }

        self.touch(picked_by);
        Ok(())
    }

    /// 打包
    pub fn pack(
        &mut self,
        hu_numbers: Vec<String>,
        packed_by: impl Into<String>,
    ) -> Result<(), OutboundDeliveryError> {
        if self.status != DeliveryStatus::Picked {
            return Err(OutboundDeliveryError::NotPicked);
        }

        self.hu_numbers = hu_numbers;
        self.status = DeliveryStatus::Packed;
        self.touch(packed_by);
        Ok(())
    }

    /// 发货（过账发货）
    pub fn post_goods_issue(
        &mut self,
        actual_ship: NaiveDateTime,
        posted_by: impl Into<String>,
    ) -> Result<(), OutboundDeliveryError> {
        if self.status != DeliveryStatus::Packed {
            return Err(OutboundDeliveryError::NotPacked);
        }

        self.status = DeliveryStatus::Shipped;
        self.actual_ship = Some(actual_ship);
        self.touch(posted_by);
        Ok(())
    }

    /// 完成交货
    pub fn complete(&mut self, completed_by: impl Into<String>) -> Result<(), OutboundDeliveryError> {
        if self.status != DeliveryStatus::Shipped {
            return Err(OutboundDeliveryError::InvalidStatusTransition {
                from: self.status,
                to: DeliveryStatus::Completed,
            });
        }

        self.status = DeliveryStatus::Completed;
        self.touch(completed_by);
        Ok(())
    }

    // =========================================================================
    // 辅助方法
    // =========================================================================

    /// 确保可修改
    fn ensure_modifiable(&self) -> Result<(), OutboundDeliveryError> {
        if !self.status.is_modifiable() {
            return Err(OutboundDeliveryError::InvalidStatus(format!(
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
    pub fn check_version(&self, expected: i64) -> Result<(), OutboundDeliveryError> {
        if self.version != expected {
            return Err(OutboundDeliveryError::VersionConflict {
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

    fn create_test_delivery() -> OutboundDelivery {
        let items = vec![
            DeliveryItem::new(10, Uuid::new_v4(), Quantity::new(dec!(100), "EA")),
            DeliveryItem::new(20, Uuid::new_v4(), Quantity::new(dec!(50), "EA")),
        ];

        OutboundDelivery::new(
            "tenant-1",
            Uuid::new_v4(),
            Some("SO-001".to_string()),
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
        let result = OutboundDelivery::new(
            "tenant-1",
            Uuid::new_v4(),
            None,
            vec![],
            None,
            "user",
        );
        assert!(matches!(result, Err(OutboundDeliveryError::NoItems)));
    }

    #[test]
    fn test_pick_pack_ship_flow() {
        let mut delivery = create_test_delivery();

        // 拣货第一项
        delivery
            .pick(10, "A-01-01", Quantity::new(dec!(100), "EA"), "user")
            .unwrap();

        // 状态应该还是 Created，因为还有一项未拣货
        assert_eq!(delivery.status(), DeliveryStatus::Created);

        // 拣货第二项
        delivery
            .pick(20, "A-01-02", Quantity::new(dec!(50), "EA"), "user")
            .unwrap();

        // 现在应该是 Picked
        assert_eq!(delivery.status(), DeliveryStatus::Picked);

        // 打包
        delivery
            .pack(vec!["HU001".to_string(), "HU002".to_string()], "user")
            .unwrap();
        assert_eq!(delivery.status(), DeliveryStatus::Packed);
        assert_eq!(delivery.hu_numbers().len(), 2);

        // 发货
        let ship_date = Utc::now().naive_utc();
        delivery.post_goods_issue(ship_date, "user").unwrap();
        assert_eq!(delivery.status(), DeliveryStatus::Shipped);
        assert_eq!(delivery.actual_ship(), Some(ship_date));

        // 完成
        delivery.complete("user").unwrap();
        assert_eq!(delivery.status(), DeliveryStatus::Completed);
    }

    #[test]
    fn test_pack_before_pick_fails() {
        let mut delivery = create_test_delivery();

        let result = delivery.pack(vec!["HU001".to_string()], "user");
        assert!(matches!(result, Err(OutboundDeliveryError::NotPicked)));
    }

    #[test]
    fn test_ship_before_pack_fails() {
        let mut delivery = create_test_delivery();

        // 拣货所有项
        delivery
            .pick(10, "A-01-01", Quantity::new(dec!(100), "EA"), "user")
            .unwrap();
        delivery
            .pick(20, "A-01-02", Quantity::new(dec!(50), "EA"), "user")
            .unwrap();

        // 尝试直接发货（跳过打包）
        let result = delivery.post_goods_issue(Utc::now().naive_utc(), "user");
        assert!(matches!(result, Err(OutboundDeliveryError::NotPacked)));
    }

    #[test]
    fn test_version_check() {
        let delivery = create_test_delivery();
        assert!(delivery.check_version(1).is_ok());
        assert!(delivery.check_version(2).is_err());
    }
}
