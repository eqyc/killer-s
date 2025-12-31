//! 仓库领域事件
//!
//! 领域事件用于捕获仓库管理生命周期中的重要业务事件。
//! 这些事件可用于：
//! - 事件溯源
//! - 跨服务通信
//! - 审计追踪
//! - 触发后续业务流程

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::value_objects::{DeliveryNumber, HUNumber, Quantity, WarehouseId, WarehouseNumber};

/// 仓库领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum WarehouseEvent {
    /// 仓库已创建
    WarehouseCreated(WarehouseCreatedEvent),
    /// 仓位已冻结
    StorageBinBlocked(StorageBinBlockedEvent),
    /// 仓位已解冻
    StorageBinUnblocked(StorageBinUnblockedEvent),
    /// 处理单元已打包
    HandlingUnitPacked(HandlingUnitPackedEvent),
    /// 处理单元已发货
    HandlingUnitShipped(HandlingUnitShippedEvent),
    /// 入库交货已创建
    InboundDeliveryCreated(InboundDeliveryCreatedEvent),
    /// 入库交货已确认
    InboundDeliveryConfirmed(InboundDeliveryConfirmedEvent),
    /// 库存已上架
    StockPutaway(StockPutawayEvent),
    /// 出库交货已创建
    OutboundDeliveryCreated(OutboundDeliveryCreatedEvent),
    /// 库存已拣货
    StockPicked(StockPickedEvent),
    /// 出库交货已打包
    OutboundDeliveryPacked(OutboundDeliveryPackedEvent),
    /// 发货已过账
    GoodsIssuePosted(GoodsIssuePostedEvent),
    /// 仓库订单已创建
    WarehouseOrderCreated(WarehouseOrderCreatedEvent),
    /// 仓库任务已确认
    WarehouseTaskConfirmed(WarehouseTaskConfirmedEvent),
    /// 物理库存已盘点
    PhysicalInventoryCounted(PhysicalInventoryCountedEvent),
    /// 库存已调整
    StockAdjusted(StockAdjustedEvent),
}

impl WarehouseEvent {
    /// 获取事件ID
    pub fn event_id(&self) -> Uuid {
        match self {
            Self::WarehouseCreated(e) => e.event_id,
            Self::StorageBinBlocked(e) => e.event_id,
            Self::StorageBinUnblocked(e) => e.event_id,
            Self::HandlingUnitPacked(e) => e.event_id,
            Self::HandlingUnitShipped(e) => e.event_id,
            Self::InboundDeliveryCreated(e) => e.event_id,
            Self::InboundDeliveryConfirmed(e) => e.event_id,
            Self::StockPutaway(e) => e.event_id,
            Self::OutboundDeliveryCreated(e) => e.event_id,
            Self::StockPicked(e) => e.event_id,
            Self::OutboundDeliveryPacked(e) => e.event_id,
            Self::GoodsIssuePosted(e) => e.event_id,
            Self::WarehouseOrderCreated(e) => e.event_id,
            Self::WarehouseTaskConfirmed(e) => e.event_id,
            Self::PhysicalInventoryCounted(e) => e.event_id,
            Self::StockAdjusted(e) => e.event_id,
        }
    }

    /// 获取事件发生时间
    pub fn occurred_at(&self) -> NaiveDateTime {
        match self {
            Self::WarehouseCreated(e) => e.occurred_at,
            Self::StorageBinBlocked(e) => e.occurred_at,
            Self::StorageBinUnblocked(e) => e.occurred_at,
            Self::HandlingUnitPacked(e) => e.occurred_at,
            Self::HandlingUnitShipped(e) => e.occurred_at,
            Self::InboundDeliveryCreated(e) => e.occurred_at,
            Self::InboundDeliveryConfirmed(e) => e.occurred_at,
            Self::StockPutaway(e) => e.occurred_at,
            Self::OutboundDeliveryCreated(e) => e.occurred_at,
            Self::StockPicked(e) => e.occurred_at,
            Self::OutboundDeliveryPacked(e) => e.occurred_at,
            Self::GoodsIssuePosted(e) => e.occurred_at,
            Self::WarehouseOrderCreated(e) => e.occurred_at,
            Self::WarehouseTaskConfirmed(e) => e.occurred_at,
            Self::PhysicalInventoryCounted(e) => e.occurred_at,
            Self::StockAdjusted(e) => e.occurred_at,
        }
    }

    /// 获取租户ID
    pub fn tenant_id(&self) -> &str {
        match self {
            Self::WarehouseCreated(e) => &e.tenant_id,
            Self::StorageBinBlocked(e) => &e.tenant_id,
            Self::StorageBinUnblocked(e) => &e.tenant_id,
            Self::HandlingUnitPacked(e) => &e.tenant_id,
            Self::HandlingUnitShipped(e) => &e.tenant_id,
            Self::InboundDeliveryCreated(e) => &e.tenant_id,
            Self::InboundDeliveryConfirmed(e) => &e.tenant_id,
            Self::StockPutaway(e) => &e.tenant_id,
            Self::OutboundDeliveryCreated(e) => &e.tenant_id,
            Self::StockPicked(e) => &e.tenant_id,
            Self::OutboundDeliveryPacked(e) => &e.tenant_id,
            Self::GoodsIssuePosted(e) => &e.tenant_id,
            Self::WarehouseOrderCreated(e) => &e.tenant_id,
            Self::WarehouseTaskConfirmed(e) => &e.tenant_id,
            Self::PhysicalInventoryCounted(e) => &e.tenant_id,
            Self::StockAdjusted(e) => &e.tenant_id,
        }
    }

    /// 获取事件类型名称（用于 Kafka 主题路由）
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::WarehouseCreated(_) => "warehouse.created",
            Self::StorageBinBlocked(_) => "warehouse.storage_bin.blocked",
            Self::StorageBinUnblocked(_) => "warehouse.storage_bin.unblocked",
            Self::HandlingUnitPacked(_) => "warehouse.handling_unit.packed",
            Self::HandlingUnitShipped(_) => "warehouse.handling_unit.shipped",
            Self::InboundDeliveryCreated(_) => "warehouse.inbound_delivery.created",
            Self::InboundDeliveryConfirmed(_) => "warehouse.inbound_delivery.confirmed",
            Self::StockPutaway(_) => "warehouse.stock.putaway",
            Self::OutboundDeliveryCreated(_) => "warehouse.outbound_delivery.created",
            Self::StockPicked(_) => "warehouse.stock.picked",
            Self::OutboundDeliveryPacked(_) => "warehouse.outbound_delivery.packed",
            Self::GoodsIssuePosted(_) => "warehouse.goods_issue.posted",
            Self::WarehouseOrderCreated(_) => "warehouse.warehouse_order.created",
            Self::WarehouseTaskConfirmed(_) => "warehouse.warehouse_task.confirmed",
            Self::PhysicalInventoryCounted(_) => "warehouse.physical_inventory.counted",
            Self::StockAdjusted(_) => "warehouse.stock.adjusted",
        }
    }
}

// ============================================================================
// 仓库事件
// ============================================================================

/// 仓库已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 仓库ID
    pub warehouse_id: WarehouseId,
    /// 仓库编号
    pub warehouse_number: WarehouseNumber,
    /// 仓库���称
    pub name: String,
    /// 创建人
    pub created_by: String,
}

/// 仓位已冻结事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageBinBlockedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 仓库ID
    pub warehouse_id: WarehouseId,
    /// 仓位编码
    pub bin_code: String,
    /// 冻结原因
    pub reason: String,
}

/// 仓位已解冻事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageBinUnblockedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 仓库ID
    pub warehouse_id: WarehouseId,
    /// 仓位编码
    pub bin_code: String,
}

// ============================================================================
// 处理单元事件
// ============================================================================

/// 处理单元已打包事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandlingUnitPackedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// HU ID
    pub hu_id: Uuid,
    /// HU编号
    pub hu_number: HUNumber,
    /// 仓库编号
    pub warehouse_number: WarehouseNumber,
    /// 毛重
    pub gross_weight: Option<Decimal>,
    /// 净重
    pub net_weight: Option<Decimal>,
    /// 打包人
    pub packed_by: String,
}

/// 处理单元已发货事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandlingUnitShippedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// HU ID
    pub hu_id: Uuid,
    /// HU编号
    pub hu_number: HUNumber,
}

// ============================================================================
// 入库交货事件
// ============================================================================

/// 入库交货已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundDeliveryCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 交货单号
    pub delivery_number: DeliveryNumber,
    /// 供应商ID
    pub vendor_id: Uuid,
    /// 采购订单号
    pub po_number: Option<String>,
    /// 创建人
    pub created_by: String,
}

/// 入库交货���确认事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundDeliveryConfirmedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 交货单号
    pub delivery_number: DeliveryNumber,
    /// 实际到货时间
    pub actual_arrival: NaiveDateTime,
    /// 确认人
    pub confirmed_by: String,
}

/// 库存已上架事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockPutawayEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 物料ID
    pub material_id: Uuid,
    /// 仓位编码
    pub storage_bin: String,
    /// 数量
    pub quantity: Quantity,
    /// 上架人
    pub putaway_by: String,
}

// ============================================================================
// 出库交货事件
// ============================================================================

/// 出库交货已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboundDeliveryCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 交货单号
    pub delivery_number: DeliveryNumber,
    /// 客户ID
    pub customer_id: Uuid,
    /// 销售订单号
    pub sales_order_number: Option<String>,
    /// 创建人
    pub created_by: String,
}

/// 库存已拣货事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockPickedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 物料ID
    pub material_id: Uuid,
    /// 仓位编码
    pub storage_bin: String,
    /// 数量
    pub quantity: Quantity,
    /// 拣货人
    pub picked_by: String,
}

/// 出库交货已打包事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboundDeliveryPackedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 交货单号
    pub delivery_number: DeliveryNumber,
    /// HU编号列表
    pub hu_numbers: Vec<String>,
    /// 打包人
    pub packed_by: String,
}

/// 发货已过账事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsIssuePostedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 交货单ID
    pub delivery_id: Uuid,
    /// 交货单号
    pub delivery_number: DeliveryNumber,
    /// 实际发货时间
    pub actual_ship: NaiveDateTime,
    /// 过账人
    pub posted_by: String,
}

// ============================================================================
// 仓库订单事件
// ============================================================================

/// 仓库订单已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseOrderCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: Uuid,
    /// 订单编号
    pub wo_number: String,
    /// 参考单据
    pub reference_document: Option<String>,
    /// 任务数量
    pub task_count: usize,
    /// 创建人
    pub created_by: String,
}

/// 仓库任务已确认事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseTaskConfirmedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: Uuid,
    /// 任务号
    pub task_number: i32,
    /// 物料ID
    pub material_id: Uuid,
    /// 源仓位
    pub source_bin: Option<String>,
    /// 目标仓位
    pub destination_bin: String,
    /// 数量
    pub quantity: Quantity,
    /// 确认人
    pub confirmed_by: String,
}

// ============================================================================
// 库存管理事件
// ============================================================================

/// 物理库存已盘点事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicalInventoryCountedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 盘点单ID
    pub pi_id: Uuid,
    /// 盘点单号
    pub pi_number: String,
    /// 仓库编号
    pub warehouse_number: WarehouseNumber,
    /// 盘点人
    pub counted_by: String,
}

/// 库存已调整事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockAdjustedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 物料ID
    pub material_id: Uuid,
    /// 仓库编号
    pub warehouse_number: WarehouseNumber,
    /// 仓位编码
    pub storage_bin: String,
    /// 调整数量
    pub adjustment_quantity: Quantity,
    /// 调整原因
    pub reason: String,
    /// 调整人
    pub adjusted_by: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_event_type_name() {
        let event = WarehouseEvent::WarehouseCreated(WarehouseCreatedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            warehouse_id: WarehouseId::new(),
            warehouse_number: WarehouseNumber::new("0001").unwrap(),
            name: "测试仓库".to_string(),
            created_by: "test".to_string(),
        });

        assert_eq!(event.event_type_name(), "warehouse.created");
    }

    #[test]
    fn test_event_serialization() {
        let event = WarehouseEvent::HandlingUnitPacked(HandlingUnitPackedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            hu_id: Uuid::new_v4(),
            hu_number: HUNumber::generate(),
            warehouse_number: WarehouseNumber::new("0001").unwrap(),
            gross_weight: None,
            net_weight: None,
            packed_by: "user".to_string(),
        });

        let json = serde_json::to_string(&event).unwrap();
        let deserialized: WarehouseEvent = serde_json::from_str(&json).unwrap();

        assert_eq!(event.event_id(), deserialized.event_id());
    }
}
