//! SCM 领域事件
//!
//! 领域事件用于捕获供应链管理业务过程中的重要事件。
//! 这些事件可用于：
//! - 事件溯源
//! - 跨服务通信
//! - 审计追踪
//! - 触发后续业务流程

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::aggregates::{
    AlertSeverity, AlertType, ForecastModel, InventoryPolicyType, PlannedOrderStatus,
    PlannedOrderType, SOPPlanStatus,
};
use crate::domain::value_objects::{ForecastId, LocationId, PlanningHorizon, ProductId, Quantity};

/// SCM 领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum SCMEvent {
    // 需求预测事件
    /// 需求预测已创建
    DemandForecastCreated(DemandForecastCreatedEvent),
    /// 需求预测已更新
    DemandForecastUpdated(DemandForecastUpdatedEvent),
    /// 需求预测已停用
    DemandForecastDeactivated(DemandForecastDeactivatedEvent),

    // S&OP 计划事件
    /// S&OP 计划已创建
    SOPPlanCreated(SOPPlanCreatedEvent),
    /// S&OP 计划已审批
    SOPPlanApproved(SOPPlanApprovedEvent),
    /// S&OP 计划已发布
    SOPPlanReleased(SOPPlanReleasedEvent),

    // 库存策略事件
    /// 库存策略已创建
    InventoryPolicyCreated(InventoryPolicyCreatedEvent),
    /// 库存策略已更新
    InventoryPolicyUpdated(InventoryPolicyUpdatedEvent),

    // 计划订单事件
    /// 计划订单已创建
    PlannedOrderCreated(PlannedOrderCreatedEvent),
    /// 计划订单已确认
    PlannedOrderConfirmed(PlannedOrderConfirmedEvent),
    /// 计划订单已转换
    PlannedOrderConverted(PlannedOrderConvertedEvent),

    // 供应链预警事件
    /// 供应链预警已触发
    SupplyChainAlertRaised(SupplyChainAlertRaisedEvent),
    /// 供应链预警已解决
    SupplyChainAlertResolved(SupplyChainAlertResolvedEvent),
}

impl SCMEvent {
    /// 获取事件ID
    pub fn event_id(&self) -> Uuid {
        match self {
            Self::DemandForecastCreated(e) => e.event_id,
            Self::DemandForecastUpdated(e) => e.event_id,
            Self::DemandForecastDeactivated(e) => e.event_id,
            Self::SOPPlanCreated(e) => e.event_id,
            Self::SOPPlanApproved(e) => e.event_id,
            Self::SOPPlanReleased(e) => e.event_id,
            Self::InventoryPolicyCreated(e) => e.event_id,
            Self::InventoryPolicyUpdated(e) => e.event_id,
            Self::PlannedOrderCreated(e) => e.event_id,
            Self::PlannedOrderConfirmed(e) => e.event_id,
            Self::PlannedOrderConverted(e) => e.event_id,
            Self::SupplyChainAlertRaised(e) => e.event_id,
            Self::SupplyChainAlertResolved(e) => e.event_id,
        }
    }

    /// 获取事件发生时间
    pub fn occurred_at(&self) -> NaiveDateTime {
        match self {
            Self::DemandForecastCreated(e) => e.occurred_at,
            Self::DemandForecastUpdated(e) => e.occurred_at,
            Self::DemandForecastDeactivated(e) => e.occurred_at,
            Self::SOPPlanCreated(e) => e.occurred_at,
            Self::SOPPlanApproved(e) => e.occurred_at,
            Self::SOPPlanReleased(e) => e.occurred_at,
            Self::InventoryPolicyCreated(e) => e.occurred_at,
            Self::InventoryPolicyUpdated(e) => e.occurred_at,
            Self::PlannedOrderCreated(e) => e.occurred_at,
            Self::PlannedOrderConfirmed(e) => e.occurred_at,
            Self::PlannedOrderConverted(e) => e.occurred_at,
            Self::SupplyChainAlertRaised(e) => e.occurred_at,
            Self::SupplyChainAlertResolved(e) => e.occurred_at,
        }
    }

    /// 获取租户ID
    pub fn tenant_id(&self) -> &str {
        match self {
            Self::DemandForecastCreated(e) => &e.tenant_id,
            Self::DemandForecastUpdated(e) => &e.tenant_id,
            Self::DemandForecastDeactivated(e) => &e.tenant_id,
            Self::SOPPlanCreated(e) => &e.tenant_id,
            Self::SOPPlanApproved(e) => &e.tenant_id,
            Self::SOPPlanReleased(e) => &e.tenant_id,
            Self::InventoryPolicyCreated(e) => &e.tenant_id,
            Self::InventoryPolicyUpdated(e) => &e.tenant_id,
            Self::PlannedOrderCreated(e) => &e.tenant_id,
            Self::PlannedOrderConfirmed(e) => &e.tenant_id,
            Self::PlannedOrderConverted(e) => &e.tenant_id,
            Self::SupplyChainAlertRaised(e) => &e.tenant_id,
            Self::SupplyChainAlertResolved(e) => &e.tenant_id,
        }
    }

    /// 获取事件类型名称（用于 Kafka 主题路由）
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::DemandForecastCreated(_) => "scm.demand_forecast.created",
            Self::DemandForecastUpdated(_) => "scm.demand_forecast.updated",
            Self::DemandForecastDeactivated(_) => "scm.demand_forecast.deactivated",
            Self::SOPPlanCreated(_) => "scm.sop_plan.created",
            Self::SOPPlanApproved(_) => "scm.sop_plan.approved",
            Self::SOPPlanReleased(_) => "scm.sop_plan.released",
            Self::InventoryPolicyCreated(_) => "scm.inventory_policy.created",
            Self::InventoryPolicyUpdated(_) => "scm.inventory_policy.updated",
            Self::PlannedOrderCreated(_) => "scm.planned_order.created",
            Self::PlannedOrderConfirmed(_) => "scm.planned_order.confirmed",
            Self::PlannedOrderConverted(_) => "scm.planned_order.converted",
            Self::SupplyChainAlertRaised(_) => "scm.supply_chain_alert.raised",
            Self::SupplyChainAlertResolved(_) => "scm.supply_chain_alert.resolved",
        }
    }
}

// ============================================================================
// 需求预测事件
// ============================================================================

/// 需求预测已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemandForecastCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub forecast_id: ForecastId,
    pub product_id: ProductId,
    pub location_id: LocationId,
    pub forecast_model: ForecastModel,
    pub planning_horizon: PlanningHorizon,
    pub created_by: String,
}

/// 需求预测已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemandForecastUpdatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub forecast_id: ForecastId,
    pub product_id: ProductId,
    pub location_id: LocationId,
    pub updated_by: String,
}

/// 需求预测已停用事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemandForecastDeactivatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub forecast_id: ForecastId,
    pub product_id: ProductId,
    pub location_id: LocationId,
    pub deactivated_by: String,
}

// ============================================================================
// S&OP 计划事件
// ============================================================================

/// S&OP 计划已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SOPPlanCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub plan_id: Uuid,
    pub plan_version: String,
    pub planning_horizon: PlanningHorizon,
    pub created_by: String,
}

/// S&OP 计划已审批事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SOPPlanApprovedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub plan_id: Uuid,
    pub plan_version: String,
    pub approved_by: String,
}

/// S&OP 计划已发布事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SOPPlanReleasedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub plan_id: Uuid,
    pub plan_version: String,
    pub released_by: String,
}

// ============================================================================
// 库存策略事件
// ============================================================================

/// 库存策略已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryPolicyCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub policy_id: Uuid,
    pub product_id: ProductId,
    pub location_id: LocationId,
    pub policy_type: InventoryPolicyType,
    pub created_by: String,
}

/// 库存策略已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryPolicyUpdatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub policy_id: Uuid,
    pub product_id: ProductId,
    pub location_id: LocationId,
    pub updated_by: String,
}

// ============================================================================
// 计划订单事件
// ============================================================================

/// 计划订单已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedOrderCreatedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub order_id: Uuid,
    pub order_number: String,
    pub product_id: ProductId,
    pub plant_code: LocationId,
    pub quantity: Quantity,
    pub order_type: PlannedOrderType,
    pub created_by: String,
}

/// 计划订单已确认事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedOrderConfirmedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub order_id: Uuid,
    pub order_number: String,
    pub confirmed_by: String,
}

/// 计划订单已转换事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedOrderConvertedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub order_id: Uuid,
    pub order_number: String,
    pub order_type: PlannedOrderType,
    pub converted_by: String,
}

// ============================================================================
// 供应链预警事件
// ============================================================================

/// 供应链预警已触发事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyChainAlertRaisedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub alert_id: Uuid,
    pub severity: AlertSeverity,
    pub alert_type: AlertType,
    pub product_id: Option<ProductId>,
    pub location_id: Option<LocationId>,
    pub description: String,
    pub raised_by: String,
}

/// 供应链预警已解决事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyChainAlertResolvedEvent {
    pub event_id: Uuid,
    pub occurred_at: NaiveDateTime,
    pub tenant_id: String,
    pub alert_id: Uuid,
    pub alert_type: AlertType,
    pub resolution_notes: String,
    pub resolved_by: String,
}

