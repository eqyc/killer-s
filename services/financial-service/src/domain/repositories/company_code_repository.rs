//! 公司代码仓储接口

use async_trait::async_trait;

use crate::domain::aggregates::CompanyCode;
use crate::domain::repositories::{Page, Pagination, RepositoryError};
use crate::domain::value_objects::AccountId;

/// 公司代码仓储接口
///
/// 定义公司代码聚合根的持久化操作契约。
#[async_trait]
pub trait CompanyCodeRepository: Send + Sync {
    /// 保存新的公司代码
    async fn save(&self, company: &CompanyCode) -> Result<(), RepositoryError>;

    /// 更新现有公司代码
    async fn update(&self, company: &CompanyCode) -> Result<(), RepositoryError>;

    /// 根据 ID 查找公司代码
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: AccountId,
    ) -> Result<Option<CompanyCode>, RepositoryError>;

    /// 根据代码查找公司代码
    async fn find_by_code(
        &self,
        tenant_id: &str,
        code: &str,
    ) -> Result<Option<CompanyCode>, RepositoryError>;

    /// 列表查询（支持分页）
    async fn list(
        &self,
        tenant_id: &str,
        pagination: &Pagination,
    ) -> Result<Page<CompanyCode>, RepositoryError>;

    /// 检查代码是否已存在
    async fn exists_by_code(&self, tenant_id: &str, code: &str) -> Result<bool, RepositoryError>;

    /// 删除公司代码
    async fn delete(&self, tenant_id: &str, id: AccountId) -> Result<(), RepositoryError>;
}
