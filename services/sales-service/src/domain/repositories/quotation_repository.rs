//! 报价单仓储接口

use async_trait::async_trait;

use crate::domain::aggregates::{Quotation, QuotationId, QuotationNumber, QuotationStatus};
use super::{Page, Pagination, RepositoryError, Sort};

/// 报价单查询过滤器
#[derive(Debug, Clone, Default)]
pub struct QuotationFilter {
    /// 按状态过滤
    pub statuses: Option<Vec<QuotationStatus>>,
    /// 按销售组织过滤
    pub sales_organization: Option<String>,
    /// 按售达方ID过滤
    pub sold_to_party_id: Option<uuid::Uuid>,
    /// 有效期开始
    pub valid_from: Option<chrono::NaiveDateTime>,
    /// 有效期结束
    pub valid_to: Option<chrono::NaiveDateTime>,
    /// 客户参考号
    pub customer_reference: Option<String>,
}

impl QuotationFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加状态过滤
    pub fn with_statuses(mut self, statuses: Vec<QuotationStatus>) -> Self {
        self.statuses = Some(statuses);
        self
    }

    /// 添加销售组织过滤
    pub fn with_sales_organization(mut self, org: impl Into<String>) -> Self {
        self.sales_organization = Some(org.into());
        self
    }

    /// 添加售达方过滤
    pub fn with_sold_to_party(mut self, party_id: uuid::Uuid) -> Self {
        self.sold_to_party_id = Some(party_id);
        self
    }
}

/// 报价单仓储接口
#[async_trait]
pub trait QuotationRepository: Send + Sync {
    /// 保存新的报价单
    async fn save(&self, quotation: &Quotation) -> Result<(), RepositoryError>;

    /// 更新现有报价单
    async fn update(&self, quotation: &Quotation) -> Result<(), RepositoryError>;

    /// 根据ID查找报价单
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: QuotationId,
    ) -> Result<Option<Quotation>, RepositoryError>;

    /// 根据报价单编号查找
    async fn find_by_number(
        &self,
        tenant_id: &str,
        number: &QuotationNumber,
    ) -> Result<Option<Quotation>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        filter: &QuotationFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<Quotation>, RepositoryError>;

    /// 统计符合条件的记录数
    async fn count(
        &self,
        tenant_id: &str,
        filter: &QuotationFilter,
    ) -> Result<u64, RepositoryError>;

    /// 获取下一个序列号
    async fn next_sequence(&self, tenant_id: &str, year: u16) -> Result<u32, RepositoryError>;
}

/// 报价单编号生成器接口
#[async_trait]
pub trait QuotationNumberGenerator: Send + Sync {
    /// 为指定租户生成下一个报价单编号
    async fn generate(&self, tenant_id: &str) -> Result<QuotationNumber, RepositoryError>;
}
