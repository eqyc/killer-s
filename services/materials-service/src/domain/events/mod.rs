//! 物料管理领域事件
//!
//! 领域事件用于捕获物料管理业务过程中的重要事件。
//! 这些事件可用于：
//! - 事件溯源
//! - 跨服务通信
//! - 审计追踪
//! - 触发后续业务流程

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::aggregates::{MaterialType, MovementType, POStatus, PRStatus};
use crate::domain::value_objects::{MaterialId, MaterialNumber, Money, PlantCode, Quantity};

/// 物料管理领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum MaterialsEvent {
    // 物料事件
    /// 物料已创建
    MaterialCreated(MaterialCreatedEvent),
    /// 物料已更新
    MaterialUpdated(MaterialUpdatedEvent),
    /// 物料已停用
    MaterialDeactivated(MaterialDeactivatedEvent),

    // 供应商事件
    /// 供应商已创建
    VendorCreated(VendorCreatedEvent),
    /// 供应商已更新
    VendorUpdated(VendorUpdatedEvent),

    // 采购申请事件
    /// 采购申请已创建
    PurchaseRequisitionCreated(PurchaseRequisitionCreatedEvent),
    /// 采购申请已审批
    PurchaseRequisitionApproved(PurchaseRequisitionApprovedEvent),

    // 采购订单事件
    /// 采购订单已创建
    PurchaseOrderCreated(PurchaseOrderCreatedEvent),
    /// 采购订单已发布
    PurchaseOrderReleased(PurchaseOrderReleasedEvent),

    // 货物移动事件
    /// 收货已过账
    GoodsReceiptPosted(GoodsReceiptPostedEvent),
    /// 货物移动已过账
    GoodsMovementPosted(GoodsMovementPostedEvent),
}

impl MaterialsEvent {
    /// 获取事件ID
    pub fn event_id(&self) -> Uuid {
        match self {
            Self::MaterialCreated(e) => e.event_id,
            Self::MaterialUpdated(e) => e.event_id,
            Self::MaterialDeactivated(e) => e.event_id,
            Self::VendorCreated(e) => e.event_id,
            Self::VendorUpdated(e) => e.event_id,
            Self::PurchaseRequisitionCreated(e) => e.event_id,
            Self::PurchaseRequisitionApproved(e) => e.event_id,
            Self::PurchaseOrderCreated(e) => e.event_id,
            Self::PurchaseOrderReleased(e) => e.event_id,
            Self::GoodsReceiptPosted(e) => e.event_id,
            Self::GoodsMovementPosted(e) => e.event_id,
        }
    }

    /// 获取事件发生时间
    pub fn occurred_at(&self) -> NaiveDateTime {
        match self {
            Self::MaterialCreated(e) => e.occurred_at,
            Self::MaterialUpdated(e) => e.occurred_at,
            Self::MaterialDeactivated(e) => e.occurred_at,
            Self::VendorCreated(e) => e.occurred_at,
            Self::VendorUpdated(e) => e.occurred_at,
            Self::PurchaseRequisitionCreated(e) => e.occurred_at,
            Self::PurchaseRequisitionApproved(e) => e.occurred_at,
            Self::PurchaseOrderCreated(e) => e.occurred_at,
            Self::PurchaseOrderReleased(e) => e.occurred_at,
            Self::GoodsReceiptPosted(e) => e.occurred_at,
            Self::GoodsMovementPosted(e) => e.occurred_at,
        }
    }

    /// 获取租户ID
    pub fn tenant_id(&self) -> &str {
        match self {
            Self::MaterialCreated(e) => &e.tenant_id,
            Self::MaterialUpdated(e) => &e.tenant_id,
            Self::MaterialDeactivated(e) => &e.tenant_id,
            Self::VendorCreated(e) => &e.tenant_id,
            Self::VendorUpdated(e) => &e.tenant_id,
            Self::PurchaseRequisitionCreated(e) => &e.tenant_id,
            Self::PurchaseRequisitionApproved(e) => &e.tenant_id,
            Self::PurchaseOrderCreated(e) => &e.tenant_id,
            Self::PurchaseOrderReleased(e) => &e.tenant_id,
            Self::GoodsReceiptPosted(e) => &e.tenant_id,
            Self::GoodsMovementPosted(e) => &e.tenant_id,
        }
    }

    /// 获取事件类型名称（用于 Kafka 主题路由）
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::MaterialCreated(_) => "materials.material.created",
            Self::MaterialUpdated(_) => "materials.material.updated",
            Self::MaterialDeactivated(_) => "materials.material.deactivated",
            Self::VendorCreated(_) => "materials.vendor.created",
            Self::VendorUpdated(_) => "materials.vendor.updated",
            Self::PurchaseRequisitionCreated(_) => "materials.pr.created",
            Self::PurchaseRequisitionApproved(_) => "materials.pr.approved",
            Self::PurchaseOrderCreated(_) => "materials.po.created",
            Self::PurchaseOrderReleased(_) => "materials.po.released",
            Self::GoodsReceiptPosted(_) => "materials.goods_receipt.posted",
            Self::GoodsMovementPosted(_) => "materials.goods_movement.posted",
        }
    }
}

// ============================================================================
// 物料事件
// ============================================================================

/// 物料已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub material_id: MaterialId,
    pub material_number: MaterialNumber,
    pub description: String,
    pub material_type: MaterialType,
    pub created_by: String,
}

/// 物料已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialUpdatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub material_id: MaterialId,
    pub changed_fields: Vec<String>,
    pub updated_by: String,
}

/// 物料已停用事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialDeactivatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub material_id: MaterialId,
    pub material_number: MaterialNumber,
    pub deactivated_by: String,
}

// ============================================================================
// 供应商事件
// ============================================================================

/// 供应商已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub vendor_id: Uuid,
    pub vendor_number: String,
    pub name: String,
    pub created_by: String,
}

/// 供应商已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorUpdatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub vendor_id: Uuid,
    pub changed_fields: Vec<String>,
    pub updated_by: String,
}

// ============================================================================
// 采购申请事件
// ============================================================================

/// 采购申请已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseRequisitionCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub pr_id: Uuid,
    pub pr_number: String,
    pub pr_type: String,
    pub item_count: usize,
    pub created_by: String,
}

/// 采购申请已审批事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseRequisitionApprovedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub pr_id: Uuid,
    pub pr_number: String,
    pub approved_by: String,
}

// ============================================================================
// 采购订单事件
// ============================================================================

/// 采购订单已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrderCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub po_id: Uuid,
    pub po_number: String,
    pub po_type: String,
    pub vendor_id: Uuid,
    pub item_count: usize,
    pub created_by: String,
}

/// 采购订单已发布事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrderReleasedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub po_id: Uuid,
    pub po_number: String,
    pub released_by: String,
}

// ============================================================================
// 货物移动事件
// ============================================================================

/// 收货已过账事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsReceiptPostedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub movement_id: Uuid,
    pub po_id: Uuid,
    pub material_id: MaterialId,
    pub quantity: Quantity,
    pub plant_code: PlantCode,
    pub posted_by: String,
}

/// 货物移动已过账事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsMovementPostedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub movement_id: Uuid,
    pub material_id: MaterialId,
    pub movement_type: MovementType,
    pub quantity: Quantity,
    pub plant_code: PlantCode,
    pub document_number: String,
    pub fiscal_year: i32,
    pub posted_by: String,
}

