//! S&OP 计划聚合根
//!
//! S&OP (Sales & Operations Planning) 是销售与运营计划的核心聚合。

use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{LocationId, PlanningHorizon, ProductId};

/// S&OP 计划错误
#[derive(Error, Debug)]
pub enum SOPPlanError {
    /// 计划版本为空
    #[error("计划版本不能为空")]
    EmptyPlanVersion,
    /// 关键指标为空
    #[error("关键指标不能为空")]
    EmptyKeyFigures,
    /// 状态转换无效
    #[error("状态转换无效: 从 {from} 到 {to}")]
    InvalidStateTransition { from: String, to: String },
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 计划未批准
    #[error("计划未批准")]
    NotApproved,
}

/// S&OP 计划状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SOPPlanStatus {
    /// 草稿
    Draft,
    /// 已模拟
    Simulated,
    /// 已审批
    Approved,
    /// 已发布
    Released,
}

impl SOPPlanStatus {
    /// 检查是否可以转换到目标状态
    pub fn can_transition_to(&self, target: SOPPlanStatus) -> bool {
        match (self, target) {
            (Self::Draft, Self::Simulated) => true,
            (Self::Draft, Self::Approved) => true,
            (Self::Simulated, Self::Approved) => true,
            (Self::Approved, Self::Released) => true,
            _ => false,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Simulated => "SIMULATED",
            Self::Approved => "APPROVED",
            Self::Released => "RELEASED",
        }
    }
}

/// S&OP 关键指标
///
/// 表示特定产品、地点和期间的 S&OP 关键指标。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SOPKeyFigure {
    /// 产品 ID
    product_id: ProductId,
    /// 地点 ID
    location_id: LocationId,
    /// 期间
    period: NaiveDateTime,
    /// 需求
    demand: Decimal,
    /// 供应
    supply: Decimal,
    /// 库存
    inventory: Decimal,
    /// 收入
    revenue: Option<Decimal>,
    /// 成本
    cost: Option<Decimal>,
}

impl SOPKeyFigure {
    /// 创建新的关键指标
    pub fn new(
        product_id: ProductId,
        location_id: LocationId,
        period: NaiveDateTime,
        demand: Decimal,
        supply: Decimal,
        inventory: Decimal,
    ) -> Self {
        Self {
            product_id,
            location_id,
            period,
            demand,
            supply,
            inventory,
            revenue: None,
            cost: None,
        }
    }

    /// 设置财务信息
    pub fn with_financials(mut self, revenue: Decimal, cost: Decimal) -> Self {
        self.revenue = Some(revenue);
        self.cost = Some(cost);
        self
    }

    /// 计算缺口（需求 - 供应）
    pub fn calculate_gap(&self) -> Decimal {
        self.demand - self.supply
    }

    /// 检查是否平衡
    pub fn is_balanced(&self, tolerance: Decimal) -> bool {
        self.calculate_gap().abs() <= tolerance
    }

    // Getters
    pub fn product_id(&self) -> &ProductId {
        &self.product_id
    }

    pub fn location_id(&self) -> &LocationId {
        &self.location_id
    }

    pub fn period(&self) -> NaiveDateTime {
        self.period
    }

    pub fn demand(&self) -> Decimal {
        self.demand
    }

    pub fn supply(&self) -> Decimal {
        self.supply
    }

    pub fn inventory(&self) -> Decimal {
        self.inventory
    }

    pub fn revenue(&self) -> Option<Decimal> {
        self.revenue
    }

    pub fn cost(&self) -> Option<Decimal> {
        self.cost
    }
}

/// S&OP 约束条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SOPConstraint {
    /// 约束类型
    constraint_type: String,
    /// 约束对象 ID
    constrained_object_id: String,
    /// 最大值
    max_value: Decimal,
}

impl SOPConstraint {
    /// 创建新的约束条件
    pub fn new(
        constraint_type: impl Into<String>,
        constrained_object_id: impl Into<String>,
        max_value: Decimal,
    ) -> Self {
        Self {
            constraint_type: constraint_type.into(),
            constrained_object_id: constrained_object_id.into(),
            max_value,
        }
    }

    // Getters
    pub fn constraint_type(&self) -> &str {
        &self.constraint_type
    }

    pub fn constrained_object_id(&self) -> &str {
        &self.constrained_object_id
    }

    pub fn max_value(&self) -> Decimal {
        self.max_value
    }
}

/// S&OP 计划聚合根
///
/// 表示销售与运营计划，协调需求、供应和库存。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SOPPlan {
    /// 计划 ID
    id: uuid::Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 计划版本（如 "2025_V1"）
    plan_version: String,
    /// 计划期间
    planning_horizon: PlanningHorizon,
    /// 关键指标列表
    key_figures: Vec<SOPKeyFigure>,
    /// 约束条件
    constraints: Vec<SOPConstraint>,
    /// 状态
    status: SOPPlanStatus,

    // 元数据
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 最后更新时间
    updated_at: NaiveDateTime,
    /// 最后更新人
    updated_by: String,
    /// 审批时间
    approved_at: Option<NaiveDateTime>,
    /// 审批人
    approved_by: Option<String>,
    /// 乐观锁版本号
    version: i64,
}

impl SOPPlan {
    /// 创建新的 S&OP 计划
    pub fn new(
        tenant_id: impl Into<String>,
        plan_version: impl Into<String>,
        planning_horizon: PlanningHorizon,
        created_by: impl Into<String>,
    ) -> Result<Self, SOPPlanError> {
        let plan_version = plan_version.into().trim().to_string();

        if plan_version.is_empty() {
            return Err(SOPPlanError::EmptyPlanVersion);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: uuid::Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            plan_version,
            planning_horizon,
            key_figures: Vec::new(),
            constraints: Vec::new(),
            status: SOPPlanStatus::Draft,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            approved_at: None,
            approved_by: None,
            version: 1,
        })
    }

    /// 从持久化数据重建 S&OP 计划（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: uuid::Uuid,
        tenant_id: String,
        plan_version: String,
        planning_horizon: PlanningHorizon,
        key_figures: Vec<SOPKeyFigure>,
        constraints: Vec<SOPConstraint>,
        status: SOPPlanStatus,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        approved_at: Option<NaiveDateTime>,
        approved_by: Option<String>,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            plan_version,
            planning_horizon,
            key_figures,
            constraints,
            status,
            created_at,
            created_by,
            updated_at,
            updated_by,
            approved_at,
            approved_by,
            version,
        }
    }

    /// 添加关键指标
    pub fn add_key_figure(&mut self, key_figure: SOPKeyFigure, updated_by: impl Into<String>) {
        self.key_figures.push(key_figure);
        self.mark_updated(updated_by);
    }

    /// 批量设置关键指标
    pub fn set_key_figures(
        &mut self,
        key_figures: Vec<SOPKeyFigure>,
        updated_by: impl Into<String>,
    ) -> Result<(), SOPPlanError> {
        if key_figures.is_empty() {
            return Err(SOPPlanError::EmptyKeyFigures);
        }

        self.key_figures = key_figures;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 添加约束条件
    pub fn add_constraint(&mut self, constraint: SOPConstraint, updated_by: impl Into<String>) {
        self.constraints.push(constraint);
        self.mark_updated(updated_by);
    }

    /// 标记为已模拟
    pub fn mark_simulated(&mut self, updated_by: impl Into<String>) -> Result<(), SOPPlanError> {
        self.transition_to_status(SOPPlanStatus::Simulated, updated_by)
    }

    /// 审批计划
    pub fn approve(&mut self, approved_by: impl Into<String>) -> Result<(), SOPPlanError> {
        let approved_by = approved_by.into();
        self.transition_to_status(SOPPlanStatus::Approved, approved_by.clone())?;

        self.approved_at = Some(Utc::now().naive_utc());
        self.approved_by = Some(approved_by);
        Ok(())
    }

    /// 发布计划
    pub fn release(&mut self, updated_by: impl Into<String>) -> Result<(), SOPPlanError> {
        if self.status != SOPPlanStatus::Approved {
            return Err(SOPPlanError::NotApproved);
        }

        self.transition_to_status(SOPPlanStatus::Released, updated_by)
    }

    /// 状态转换
    fn transition_to_status(
        &mut self,
        target_status: SOPPlanStatus,
        updated_by: impl Into<String>,
    ) -> Result<(), SOPPlanError> {
        if !self.status.can_transition_to(target_status) {
            return Err(SOPPlanError::InvalidStateTransition {
                from: self.status.as_str().to_string(),
                to: target_status.as_str().to_string(),
            });
        }

        self.status = target_status;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), SOPPlanError> {
        if self.version != expected_version {
            return Err(SOPPlanError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> uuid::Uuid {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn plan_version(&self) -> &str {
        &self.plan_version
    }

    pub fn planning_horizon(&self) -> PlanningHorizon {
        self.planning_horizon
    }

    pub fn key_figures(&self) -> &[SOPKeyFigure] {
        &self.key_figures
    }

    pub fn constraints(&self) -> &[SOPConstraint] {
        &self.constraints
    }

    pub fn status(&self) -> SOPPlanStatus {
        self.status
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn created_by(&self) -> &str {
        &self.created_by
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    pub fn updated_by(&self) -> &str {
        &self.updated_by
    }

    pub fn approved_at(&self) -> Option<NaiveDateTime> {
        self.approved_at
    }

    pub fn approved_by(&self) -> Option<&str> {
        self.approved_by.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new_sop_plan() {
        let plan = SOPPlan::new(
            "tenant-1",
            "2025_V1",
            PlanningHorizon::MediumTerm,
            "admin",
        )
        .unwrap();

        assert_eq!(plan.status(), SOPPlanStatus::Draft);
        assert_eq!(plan.plan_version(), "2025_V1");
    }

    #[test]
    fn test_approve_sop_plan() {
        let mut plan = SOPPlan::new(
            "tenant-1",
            "2025_V1",
            PlanningHorizon::MediumTerm,
            "admin",
        )
        .unwrap();

        plan.approve("manager").unwrap();
        assert_eq!(plan.status(), SOPPlanStatus::Approved);
        assert!(plan.approved_by().is_some());
    }
}
