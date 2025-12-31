//! 采购申请仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{PRStatus, PurchaseRequisition};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};

/// 采购申请查询过滤器
#[derive(Debug, Clone, Default)]
pub struct PurchaseRequisitionFilter {
    /// 按状态过滤
    pub status: Option<PRStatus>,
    /// 搜索关键词
    pub search_term: Option<String>,
}

/// 采购申请仓储接口
#[async_trait]
pub trait PurchaseRequisitionRepository: Send + Sync {
    /// 保存新的采购申请
    async fn save(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;

    /// 更新现有采购申请
    async fn update(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError>;

    /// 根据 ID 查找采购申请
    async fn find_by_id(&self, tenant_id: &str, id: Uuid) -> Result<Option<PurchaseRequisition>, RepositoryError>;

    /// 根据采购申请编号查找
    async fn find_by_pr_number(
        &self,
        tenant_id: &str,
        pr_number: &str,
    ) -> Result<Option<PurchaseRequisition>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        filter: &PurchaseRequisitionFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<PurchaseRequisition>, RepositoryError>;

    /// 删除采购申请
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
