//! 销售订单领域事件
//!
//! 领域事件用于捕获销售订单生命周期中的重要业务事件。
//! 这些事件可用于：
//! - 事件溯源
//! - 跨服务通信
//! - 审计追踪
//! - 触发后续业务流程

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::aggregates::{CreditCheckStatus, SalesOrderStatus, SalesOrderType};
use crate::domain::value_objects::{Money, OrderNumber, Quantity, SalesOrderId};

/// 销售订单领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum SalesOrderEvent {
    /// 订单已创建
    Created(SalesOrderCreatedEvent),
    /// 订单已更新
    Updated(SalesOrderUpdatedEvent),
    /// 订单状态已变更
    StatusChanged(SalesOrderStatusChangedEvent),
    /// 订单已审批
    Approved(SalesOrderApprovedEvent),
    /// 订单已取消
    Cancelled(SalesOrderCancelledEvent),
    /// 行项目已添加
    ItemAdded(SalesOrderItemAddedEvent),
    /// 行项目已移除
    ItemRemoved(SalesOrderItemRemovedEvent),
    /// 行项目已拒绝
    ItemRejected(SalesOrderItemRejectedEvent),
    /// 信用检查已执行
    CreditChecked(CreditCheckPerformedEvent),
    /// 信用冻结已放行
    CreditReleased(CreditBlockReleasedEvent),
}

impl SalesOrderEvent {
    /// 获取事件ID
    pub fn event_id(&self) -> Uuid {
        match self {
            Self::Created(e) => e.event_id,
            Self::Updated(e) => e.event_id,
            Self::StatusChanged(e) => e.event_id,
            Self::Approved(e) => e.event_id,
            Self::Cancelled(e) => e.event_id,
            Self::ItemAdded(e) => e.event_id,
            Self::ItemRemoved(e) => e.event_id,
            Self::ItemRejected(e) => e.event_id,
            Self::CreditChecked(e) => e.event_id,
            Self::CreditReleased(e) => e.event_id,
        }
    }

    /// 获取事件发生时间
    pub fn occurred_at(&self) -> NaiveDateTime {
        match self {
            Self::Created(e) => e.occurred_at,
            Self::Updated(e) => e.occurred_at,
            Self::StatusChanged(e) => e.occurred_at,
            Self::Approved(e) => e.occurred_at,
            Self::Cancelled(e) => e.occurred_at,
            Self::ItemAdded(e) => e.occurred_at,
            Self::ItemRemoved(e) => e.occurred_at,
            Self::ItemRejected(e) => e.occurred_at,
            Self::CreditChecked(e) => e.occurred_at,
            Self::CreditReleased(e) => e.occurred_at,
        }
    }

    /// 获取租户ID
    pub fn tenant_id(&self) -> &str {
        match self {
            Self::Created(e) => &e.tenant_id,
            Self::Updated(e) => &e.tenant_id,
            Self::StatusChanged(e) => &e.tenant_id,
            Self::Approved(e) => &e.tenant_id,
            Self::Cancelled(e) => &e.tenant_id,
            Self::ItemAdded(e) => &e.tenant_id,
            Self::ItemRemoved(e) => &e.tenant_id,
            Self::ItemRejected(e) => &e.tenant_id,
            Self::CreditChecked(e) => &e.tenant_id,
            Self::CreditReleased(e) => &e.tenant_id,
        }
    }

    /// 获取订单ID
    pub fn order_id(&self) -> SalesOrderId {
        match self {
            Self::Created(e) => e.order_id,
            Self::Updated(e) => e.order_id,
            Self::StatusChanged(e) => e.order_id,
            Self::Approved(e) => e.order_id,
            Self::Cancelled(e) => e.order_id,
            Self::ItemAdded(e) => e.order_id,
            Self::ItemRemoved(e) => e.order_id,
            Self::ItemRejected(e) => e.order_id,
            Self::CreditChecked(e) => e.order_id,
            Self::CreditReleased(e) => e.order_id,
        }
    }

    /// 获取事件类型名称（用于 Kafka 主题路由）
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::Created(_) => "sales_order.created",
            Self::Updated(_) => "sales_order.updated",
            Self::StatusChanged(_) => "sales_order.status_changed",
            Self::Approved(_) => "sales_order.approved",
            Self::Cancelled(_) => "sales_order.cancelled",
            Self::ItemAdded(_) => "sales_order.item_added",
            Self::ItemRemoved(_) => "sales_order.item_removed",
            Self::ItemRejected(_) => "sales_order.item_rejected",
            Self::CreditChecked(_) => "sales_order.credit_checked",
            Self::CreditReleased(_) => "sales_order.credit_released",
        }
    }
}

/// 销售订单已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 订单编号
    pub order_number: OrderNumber,
    /// 订单类型
    pub order_type: SalesOrderType,
    /// 销售组织
    pub sales_organization: String,
    /// 货币代码
    pub currency_code: String,
    /// 创建人
    pub created_by: String,
}

/// 销售订单已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderUpdatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 变更的字段列表
    pub changed_fields: Vec<String>,
    /// 更新人
    pub updated_by: String,
}

/// 销售订单状态变更事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderStatusChangedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 订单编号
    pub order_number: OrderNumber,
    /// 原状态
    pub old_status: SalesOrderStatus,
    /// 新状态
    pub new_status: SalesOrderStatus,
    /// 变更原因
    pub reason: String,
    /// 操作人
    pub changed_by: String,
}

/// 销售订单已审批事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderApprovedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 订单编号
    pub order_number: OrderNumber,
    /// 审批人
    pub approved_by: String,
    /// 审批意见
    pub comment: Option<String>,
}

/// 销售订单已取消事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderCancelledEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 订单编号
    pub order_number: OrderNumber,
    /// 取消原因
    pub reason: String,
    /// 操作人
    pub cancelled_by: String,
}

/// 行项目已添加事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderItemAddedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 行项目ID
    pub item_id: Uuid,
    /// 行号
    pub item_number: i32,
    /// 物料ID
    pub material_id: Uuid,
    /// 数量
    pub quantity: Quantity,
}

/// 行项目已移除事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderItemRemovedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 行项目ID
    pub item_id: Uuid,
    /// 行号
    pub item_number: i32,
}

/// 行项目已拒绝事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderItemRejectedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 行项目ID
    pub item_id: Uuid,
    /// 拒绝原因
    pub rejection_reason: String,
}

/// 信用检查已执行事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditCheckPerformedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 检查状态
    pub status: CreditCheckStatus,
    /// 信用额度
    pub credit_limit: Option<Money>,
    /// 可用信用
    pub available_credit: Option<Money>,
}

/// 信用冻结已放行事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditBlockReleasedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 放行人
    pub released_by: String,
    /// 放行原因
    pub reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_event_type_name() {
        let event = SalesOrderEvent::Created(SalesOrderCreatedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            order_id: SalesOrderId::new(),
            order_number: OrderNumber::generate(2024, 1),
            order_type: SalesOrderType::Standard,
            sales_organization: "1000".to_string(),
            currency_code: "CNY".to_string(),
            created_by: "test".to_string(),
        });

        assert_eq!(event.event_type_name(), "sales_order.created");
    }

    #[test]
    fn test_event_serialization() {
        let event = SalesOrderEvent::StatusChanged(SalesOrderStatusChangedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            order_id: SalesOrderId::new(),
            order_number: OrderNumber::generate(2024, 1),
            old_status: SalesOrderStatus::Draft,
            new_status: SalesOrderStatus::Submitted,
            reason: "用户提交".to_string(),
            changed_by: "user".to_string(),
        });

        let json = serde_json::to_string(&event).unwrap();
        let deserialized: SalesOrderEvent = serde_json::from_str(&json).unwrap();

        assert_eq!(event.event_id(), deserialized.event_id());
    }
}
