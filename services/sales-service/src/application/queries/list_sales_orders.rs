//! 列表查询销售订单
//!
//! 本模块实现销售订单的列表查询功能。
//! 支持过滤、分页和排序。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Query, QueryHandler};
use uuid::Uuid;

use crate::domain::aggregates::{SalesOrder, SalesOrderStatus, SalesOrderType};
use crate::domain::repositories::{Page, Pagination, SalesOrderFilter, SalesOrderRepository, Sort};

/// 列表查询销售订单
///
/// 支持多种过滤条件、分页和排序。
#[derive(Debug, Clone)]
pub struct ListSalesOrdersQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 过滤条件
    pub filter: ListSalesOrdersFilter,
    /// 分页参数
    pub pagination: PaginationInput,
    /// 排序规则
    pub sort: Option<Vec<SortInput>>,
}

impl Query for ListSalesOrdersQuery {}

/// 列表查询过滤条件
#[derive(Debug, Clone, Default)]
pub struct ListSalesOrdersFilter {
    /// 按订单类型过滤
    pub order_types: Option<Vec<SalesOrderType>>,
    /// 按订单状态过滤
    pub statuses: Option<Vec<SalesOrderStatus>>,
    /// 按销售组织过滤
    pub sales_organization: Option<String>,
    /// 按售达方ID过滤
    pub sold_to_party_id: Option<Uuid>,
    /// 按物料ID过滤
    pub material_id: Option<Uuid>,
    /// 订单日期起始
    pub order_date_from: Option<NaiveDateTime>,
    /// 订单日期结束
    pub order_date_to: Option<NaiveDateTime>,
    /// 交货日期起始
    pub delivery_date_from: Option<NaiveDateTime>,
    /// 交货日期结束
    pub delivery_date_to: Option<NaiveDateTime>,
    /// 客户参考号
    pub customer_reference: Option<String>,
    /// 全文搜索关键词
    pub search_term: Option<String>,
}

impl From<ListSalesOrdersFilter> for SalesOrderFilter {
    fn from(f: ListSalesOrdersFilter) -> Self {
        SalesOrderFilter {
            order_types: f.order_types,
            statuses: f.statuses,
            sales_organization: f.sales_organization,
            sold_to_party_id: f.sold_to_party_id,
            material_id: f.material_id,
            order_date_from: f.order_date_from,
            order_date_to: f.order_date_to,
            delivery_date_from: f.delivery_date_from,
            delivery_date_to: f.delivery_date_to,
            customer_reference: f.customer_reference,
            search_term: f.search_term,
        }
    }
}

/// 分页输入
#[derive(Debug, Clone)]
pub struct PaginationInput {
    /// 当前页码（从 1 开始）
    pub page: u32,
    /// 每页记录数
    pub page_size: u32,
}

impl Default for PaginationInput {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

impl From<PaginationInput> for Pagination {
    fn from(p: PaginationInput) -> Self {
        Pagination::new(p.page, p.page_size)
    }
}

/// 排序输入
#[derive(Debug, Clone)]
pub struct SortInput {
    /// 排序字段名
    pub field: String,
    /// 是否降序
    pub descending: bool,
}

impl From<SortInput> for Sort {
    fn from(s: SortInput) -> Self {
        if s.descending {
            Sort::desc(s.field)
        } else {
            Sort::asc(s.field)
        }
    }
}

/// 列表查询结果
#[derive(Debug, Clone)]
pub struct ListSalesOrdersResult {
    /// 订单列表
    pub items: Vec<SalesOrder>,
    /// 总记录数
    pub total_count: u64,
    /// 总页数
    pub total_pages: u32,
    /// 当前页码
    pub current_page: u32,
    /// 每页大小
    pub page_size: u32,
}

impl<T> From<Page<T>> for ListSalesOrdersResult
where
    T: Into<SalesOrder>,
    Vec<T>: IntoIterator<Item = T>,
{
    fn from(page: Page<T>) -> Self {
        Self {
            items: page.items.into_iter().map(Into::into).collect(),
            total_count: page.total_count,
            total_pages: page.total_pages,
            current_page: page.current_page,
            page_size: page.page_size,
        }
    }
}

/// 列表查询处理器
pub struct ListSalesOrdersHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl ListSalesOrdersHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListSalesOrdersQuery, Page<SalesOrder>> for ListSalesOrdersHandler {
    /// 执行列表查询
    ///
    /// # 返回
    /// 分页结果，包含符合条件的订单列表
    async fn handle(&self, query: ListSalesOrdersQuery) -> Result<Page<SalesOrder>> {
        let filter: SalesOrderFilter = query.filter.into();
        let pagination: Pagination = query.pagination.into();

        let sort: Option<Vec<Sort>> = query.sort.map(|s| s.into_iter().map(Into::into).collect());
        let sort_slice: Option<&[Sort]> = sort.as_deref();

        self.repository
            .list(&query.tenant_id, &filter, &pagination, sort_slice)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 统计查询
#[derive(Debug, Clone)]
pub struct CountSalesOrdersQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 过滤条件
    pub filter: ListSalesOrdersFilter,
}

impl Query for CountSalesOrdersQuery {}

/// 统计查询处理器
pub struct CountSalesOrdersHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl CountSalesOrdersHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<CountSalesOrdersQuery, u64> for CountSalesOrdersHandler {
    /// 执行统计查询
    async fn handle(&self, query: CountSalesOrdersQuery) -> Result<u64> {
        let filter: SalesOrderFilter = query.filter.into();

        self.repository
            .count(&query.tenant_id, &filter)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
