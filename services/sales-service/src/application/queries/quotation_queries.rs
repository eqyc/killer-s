//! 报价单查询处理器
//!
//! 本模块实现报价单的查询功能。

use std::sync::Arc;
use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::{Quotation, QuotationId, QuotationNumber, QuotationStatus};
use crate::domain::repositories::{Page, Pagination, QuotationFilter, QuotationRepository, Sort};

// ============================================================================
// 按ID查询报价单
// ============================================================================

/// 按ID查询报价单
#[derive(Debug, Clone)]
pub struct GetQuotationByIdQuery {
    /// 租户ID
    pub tenant_id: String,
    /// 报价单ID
    pub id: QuotationId,
}

impl Query for GetQuotationByIdQuery {}

/// 按ID查询报价单处理器
pub struct GetQuotationByIdHandler {
    repository: Arc<dyn QuotationRepository>,
}

impl GetQuotationByIdHandler {
    pub fn new(repository: Arc<dyn QuotationRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetQuotationByIdQuery, Option<Quotation>> for GetQuotationByIdHandler {
    async fn handle(&self, query: GetQuotationByIdQuery) -> Result<Option<Quotation>> {
        Ok(self.repository.find_by_id(&query.tenant_id, query.id).await?)
    }
}

// ============================================================================
// 按编号查询报价单
// ============================================================================

/// 按编号查询报价单
#[derive(Debug, Clone)]
pub struct GetQuotationByNumberQuery {
    /// 租户ID
    pub tenant_id: String,
    /// 报价单编号
    pub quotation_number: QuotationNumber,
}

impl Query for GetQuotationByNumberQuery {}

/// 按编号查询报价单处理器
pub struct GetQuotationByNumberHandler {
    repository: Arc<dyn QuotationRepository>,
}

impl GetQuotationByNumberHandler {
    pub fn new(repository: Arc<dyn QuotationRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetQuotationByNumberQuery, Option<Quotation>> for GetQuotationByNumberHandler {
    async fn handle(&self, query: GetQuotationByNumberQuery) -> Result<Option<Quotation>> {
        Ok(self
            .repository
            .find_by_number(&query.tenant_id, &query.quotation_number)
            .await?)
    }
}

// ============================================================================
// 列表查询报价单
// ============================================================================

/// 报价单列表查询过滤器输入
#[derive(Debug, Clone, Default)]
pub struct ListQuotationsFilterInput {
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

impl From<ListQuotationsFilterInput> for QuotationFilter {
    fn from(input: ListQuotationsFilterInput) -> Self {
        QuotationFilter {
            statuses: input.statuses,
            sales_organization: input.sales_organization,
            sold_to_party_id: input.sold_to_party_id,
            valid_from: input.valid_from,
            valid_to: input.valid_to,
            customer_reference: input.customer_reference,
        }
    }
}

/// 分页输入
#[derive(Debug, Clone)]
pub struct QuotationPaginationInput {
    /// 页码
    pub page: u32,
    /// 每页大小
    pub page_size: u32,
}

impl Default for QuotationPaginationInput {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

/// 列表查询报价单
#[derive(Debug, Clone)]
pub struct ListQuotationsQuery {
    /// 租户ID
    pub tenant_id: String,
    /// 过滤条件
    pub filter: Option<ListQuotationsFilterInput>,
    /// 分页
    pub pagination: QuotationPaginationInput,
}

impl Query for ListQuotationsQuery {}

/// 列表查询报价单处理器
pub struct ListQuotationsHandler {
    repository: Arc<dyn QuotationRepository>,
}

impl ListQuotationsHandler {
    pub fn new(repository: Arc<dyn QuotationRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListQuotationsQuery, Page<Quotation>> for ListQuotationsHandler {
    async fn handle(&self, query: ListQuotationsQuery) -> Result<Page<Quotation>> {
        let filter: QuotationFilter = query.filter.unwrap_or_default().into();
        let pagination = Pagination::new(query.pagination.page, query.pagination.page_size);
        let sort = vec![Sort::desc("created_at")];

        Ok(self
            .repository
            .list(&query.tenant_id, &filter, &pagination, Some(&sort))
            .await?)
    }
}
