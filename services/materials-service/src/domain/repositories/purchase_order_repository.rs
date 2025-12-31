//! 采购订单仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{POStatus, PurchaseOrder};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};

/// 采购订单查询过滤器
#[derive(Debug, Clone, Default)]
pub struct PurchaseOrderFilter {
    /// 按供应商过滤
    pub vendor_id: Option<Uuid>,
    /// 按状态过滤
    pub status: Option<POStatus>,
    /// 搜索关键词
    pub search_term: Option<String>,
}

/// 采购订单仓储接口
#[async_trait]
pub trait PurchaseOrderRepository: Send + Sync {
    /// 保存新的采购订单
    async fn save(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;

    /// 更新现有采购订单
    async fn update(&self, po: &PurchaseOrder) -> Result<(), RepositoryError>;

    /// 根据 ID 查找采购订单
    async fn find_by_id(&self, tenant_id: &str, id: Uuid) -> Result<Option<PurchaseOrder>, RepositoryError>;

    /// 根据采购订单编号查找
    async fn find_by_po_number(
        &self,
        tenant_id: &str,
        po_number: &str,
    ) -> Result<Option<PurchaseOrder>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        filter: &PurchaseOrderFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<PurchaseOrder>, RepositoryError>;

    /// 删除采购订单
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
