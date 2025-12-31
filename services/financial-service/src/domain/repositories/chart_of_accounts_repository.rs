//! 科目表仓储接口

use async_trait::async_trait;

use crate::domain::aggregates::ChartOfAccounts;
use crate::domain::repositories::{Page, Pagination, RepositoryError};
use crate::domain::value_objects::AccountId;

/// 科目表仓储接口
///
/// 定义科目表聚合根的持久化操作契约。
#[async_trait]
pub trait ChartOfAccountsRepository: Send + Sync {
    /// 保存新的科目表
    async fn save(&self, chart: &ChartOfAccounts) -> Result<(), RepositoryError>;

    /// 更新现有科目表
    async fn update(&self, chart: &ChartOfAccounts) -> Result<(), RepositoryError>;

    /// 根据 ID 查找科目表
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: AccountId,
    ) -> Result<Option<ChartOfAccounts>, RepositoryError>;

    /// 根据代码查找科目表
    async fn find_by_code(
        &self,
        tenant_id: &str,
        code: &str,
    ) -> Result<Option<ChartOfAccounts>, RepositoryError>;

    /// 列表查询（支持分页）
    async fn list(
        &self,
        tenant_id: &str,
        pagination: &Pagination,
    ) -> Result<Page<ChartOfAccounts>, RepositoryError>;

    /// 检查代码是否已存在
    async fn exists_by_code(&self, tenant_id: &str, code: &str) -> Result<bool, RepositoryError>;

    /// 删除科目表
    async fn delete(&self, tenant_id: &str, id: AccountId) -> Result<(), RepositoryError>;
}
