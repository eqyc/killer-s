//! S&OP 计划仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{SOPPlan, SOPPlanStatus};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::PlanningHorizon;

/// S&OP 计划查询过滤器
#[derive(Debug, Clone, Default)]
pub struct SOPPlanFilter {
    /// 按计划版本过滤
    pub plan_version: Option<String>,
    /// 按计划期间过滤
    pub planning_horizon: Option<PlanningHorizon>,
    /// 按状态过滤
    pub status: Option<SOPPlanStatus>,
}

impl SOPPlanFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加计划版本过滤
    pub fn with_plan_version(mut self, plan_version: impl Into<String>) -> Self {
        self.plan_version = Some(plan_version.into());
        self
    }

    /// 添加状态过滤
    pub fn with_status(mut self, status: SOPPlanStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// S&OP 计划仓储接口
///
/// 定义 S&OP 计划聚合根的持久化操作契约。
#[async_trait]
pub trait SOPPlanRepository: Send + Sync {
    /// 保存新的 S&OP 计划
    async fn save(&self, plan: &SOPPlan) -> Result<(), RepositoryError>;

    /// 更新现有 S&OP 计划
    async fn update(&self, plan: &SOPPlan) -> Result<(), RepositoryError>;

    /// 根据 ID 查找 S&OP 计划
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<SOPPlan>, RepositoryError>;

    /// 根据计划版本查找 S&OP 计划
    async fn find_by_plan_version(
        &self,
        tenant_id: &str,
        plan_version: &str,
    ) -> Result<Option<SOPPlan>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &SOPPlanFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<SOPPlan>, RepositoryError>;

    /// 检查计划版本是否已存在
    async fn exists_by_plan_version(
        &self,
        tenant_id: &str,
        plan_version: &str,
    ) -> Result<bool, RepositoryError>;

    /// 删除 S&OP 计划
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
