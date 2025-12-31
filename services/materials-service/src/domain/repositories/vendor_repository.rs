//! 供应商仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::Vendor;
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};

/// 供应商查询过滤器
#[derive(Debug, Clone, Default)]
pub struct VendorFilter {
    /// 搜索关键词（供应商编号或名称）
    pub search_term: Option<String>,
    /// 只显示激活的供应商
    pub only_active: bool,
    /// 按国家过滤
    pub country: Option<String>,
}

impl VendorFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_search(mut self, term: impl Into<String>) -> Self {
        self.search_term = Some(term.into());
        self
    }

    pub fn only_active(mut self) -> Self {
        self.only_active = true;
        self
    }
}

/// 供应商仓储接口
#[async_trait]
pub trait VendorRepository: Send + Sync {
    /// 保存新的供应商
    async fn save(&self, vendor: &Vendor) -> Result<(), RepositoryError>;

    /// 更新现有供应商
    async fn update(&self, vendor: &Vendor) -> Result<(), RepositoryError>;

    /// 根据 ID 查找供应商
    async fn find_by_id(&self, tenant_id: &str, id: Uuid) -> Result<Option<Vendor>, RepositoryError>;

    /// 根据供应商编号查找供应商
    async fn find_by_vendor_number(
        &self,
        tenant_id: &str,
        vendor_number: &str,
    ) -> Result<Option<Vendor>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        filter: &VendorFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<Vendor>, RepositoryError>;

    /// 检查供应商编号是否已存在
    async fn exists_by_vendor_number(&self, tenant_id: &str, vendor_number: &str) -> Result<bool, RepositoryError>;

    /// 删除供应商
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
