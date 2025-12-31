//! 会计凭证仓储接口

use async_trait::async_trait;
use chrono::NaiveDateTime;
use uuid::Uuid;

use crate::domain::aggregates::{AccountingDocument, DocumentStatus};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{CompanyCode, DocumentNumber};

/// 凭证查询过滤器
#[derive(Debug, Clone, Default)]
pub struct DocumentFilter {
    /// 按会计年度过滤
    pub fiscal_year: Option<i32>,
    /// 按凭证状态过滤
    pub statuses: Option<Vec<DocumentStatus>>,
    /// 按凭证类型过滤
    pub document_type: Option<String>,
    /// 过账日期起始
    pub posting_date_from: Option<NaiveDateTime>,
    /// 过账日期结束
    pub posting_date_to: Option<NaiveDateTime>,
    /// 按总账科目过滤
    pub gl_account: Option<String>,
    /// 按业务伙伴过滤
    pub business_partner_id: Option<Uuid>,
}

impl DocumentFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 按会计年度过滤
    pub fn with_fiscal_year(mut self, year: i32) -> Self {
        self.fiscal_year = Some(year);
        self
    }

    /// 按凭证状态过滤
    pub fn with_statuses(mut self, statuses: Vec<DocumentStatus>) -> Self {
        self.statuses = Some(statuses);
        self
    }

    /// 按凭证类型过滤
    pub fn with_document_type(mut self, doc_type: impl Into<String>) -> Self {
        self.document_type = Some(doc_type.into());
        self
    }

    /// 按过账日期范围过滤
    pub fn with_posting_date_range(
        mut self,
        from: Option<NaiveDateTime>,
        to: Option<NaiveDateTime>,
    ) -> Self {
        self.posting_date_from = from;
        self.posting_date_to = to;
        self
    }
}

/// 会计凭证仓储接口
///
/// 定义会计凭证聚合根的持久化操作契约。
#[async_trait]
pub trait DocumentRepository: Send + Sync {
    /// 保存新的会计凭证
    async fn save(&self, document: &AccountingDocument) -> Result<(), RepositoryError>;

    /// 更新现有会计凭证
    async fn update(&self, document: &AccountingDocument) -> Result<(), RepositoryError>;

    /// 根据 ID 查找会计凭证
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<AccountingDocument>, RepositoryError>;

    /// 根据凭证编号查找会计凭证
    async fn find_by_document_number(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        fiscal_year: i32,
        document_number: &DocumentNumber,
    ) -> Result<Option<AccountingDocument>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        filter: &DocumentFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<AccountingDocument>, RepositoryError>;

    /// 统计符合条件的凭证数量
    async fn count(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        filter: &DocumentFilter,
    ) -> Result<u64, RepositoryError>;

    /// 获取下一个凭证编号序列
    async fn next_document_number_sequence(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        fiscal_year: i32,
        document_type: &str,
    ) -> Result<u64, RepositoryError>;

    /// 删除会计凭证
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
