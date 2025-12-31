//! 总账科目仓储接口

use async_trait::async_trait;

use crate::domain::aggregates::{AccountType, GLAccount};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{AccountId, AccountNumber};

/// 总账科目查询过滤器
#[derive(Debug, Clone, Default)]
pub struct GLAccountFilter {
    /// 按科目类型过滤
    pub account_types: Option<Vec<AccountType>>,
    /// 按科目组过滤
    pub account_group: Option<String>,
    /// 只显示允许过账的科目
    pub only_posting_allowed: bool,
    /// 只显示管理行项目的科目
    pub only_with_line_items: bool,
    /// 搜索关键词（科目编号或名称）
    pub search_term: Option<String>,
    /// 父科目 ID（查询子科目）
    pub parent_account_id: Option<AccountId>,
    /// 层次级别
    pub level: Option<i32>,
}

impl GLAccountFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加科目类型过滤
    pub fn with_account_types(mut self, types: Vec<AccountType>) -> Self {
        self.account_types = Some(types);
        self
    }

    /// 添加科目组过滤
    pub fn with_account_group(mut self, group: impl Into<String>) -> Self {
        self.account_group = Some(group.into());
        self
    }

    /// 只显示允许过账的科目
    pub fn only_posting_allowed(mut self) -> Self {
        self.only_posting_allowed = true;
        self
    }

    /// 添加搜索关键词
    pub fn with_search(mut self, term: impl Into<String>) -> Self {
        self.search_term = Some(term.into());
        self
    }

    /// 按父科目过滤
    pub fn with_parent(mut self, parent_id: AccountId) -> Self {
        self.parent_account_id = Some(parent_id);
        self
    }
}

/// 总账科目仓储接口
///
/// 定义总账科目聚合根的持久化操作契约。
#[async_trait]
pub trait GLAccountRepository: Send + Sync {
    /// 保存新的总账科目
    async fn save(&self, account: &GLAccount) -> Result<(), RepositoryError>;

    /// 更新现有总账科目
    async fn update(&self, account: &GLAccount) -> Result<(), RepositoryError>;

    /// 根据 ID 查找总账科目
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: AccountId,
    ) -> Result<Option<GLAccount>, RepositoryError>;

    /// 根据科目编号查找总账科目
    async fn find_by_account_number(
        &self,
        tenant_id: &str,
        chart_of_accounts_id: AccountId,
        account_number: &AccountNumber,
    ) -> Result<Option<GLAccount>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        chart_of_accounts_id: AccountId,
        filter: &GLAccountFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<GLAccount>, RepositoryError>;

    /// 查询科目的所有子科目
    async fn find_children(
        &self,
        tenant_id: &str,
        parent_id: AccountId,
    ) -> Result<Vec<GLAccount>, RepositoryError>;

    /// 检查科目编号是否已存在
    async fn exists_by_account_number(
        &self,
        tenant_id: &str,
        chart_of_accounts_id: AccountId,
        account_number: &AccountNumber,
    ) -> Result<bool, RepositoryError>;

    /// 删除总账科目
    async fn delete(&self, tenant_id: &str, id: AccountId) -> Result<(), RepositoryError>;
}
