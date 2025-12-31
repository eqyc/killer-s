//! 搜索销售订单查询
//!
//! 本模块实现销售订单的全文搜索功能。
//! 支持按订单编号、客户名称、物料等进行模糊搜索。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};
use thiserror::Error;

use crate::domain::aggregates::SalesOrder;
use crate::domain::repositories::{Page, Pagination, SalesOrderFilter, SalesOrderRepository};

use super::{ListSalesOrdersFilter, PaginationInput};

/// 搜索销售订单查询
#[derive(Debug, Clone)]
pub struct SearchSalesOrdersQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 搜索关键词
    pub query: String,
    /// 过滤条件（可选）
    pub filter: Option<ListSalesOrdersFilter>,
    /// 分页参数
    pub pagination: PaginationInput,
}

impl Query for SearchSalesOrdersQuery {}

/// 搜索结果项
#[derive(Debug, Clone)]
pub struct SearchResultItem {
    /// 销售订单
    pub sales_order: SalesOrder,
    /// 相关性得分（0-1）
    pub relevance_score: f32,
    /// 匹配的字段列表
    pub matched_fields: Vec<String>,
}

/// 搜索结果
#[derive(Debug, Clone)]
pub struct SearchSalesOrdersResult {
    /// 搜索结果列表
    pub items: Vec<SearchResultItem>,
    /// 总数
    pub total_count: u64,
    /// 总页数
    pub total_pages: u32,
    /// 当前页
    pub current_page: u32,
    /// 每页大小
    pub page_size: u32,
}

/// 搜索销售订单错误类型
#[derive(Error, Debug)]
pub enum SearchSalesOrdersError {
    /// 搜索关键词无效
    #[error("搜索关键词无效: {0}")]
    InvalidQuery(String),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(String),
}

/// 搜索销售订单查询处理器
///
/// 注意：当前实现为简单的内存搜索，实际生产环境应该：
/// 1. 使用 Elasticsearch 或 PostgreSQL 全文搜索
/// 2. 支持更复杂的搜索语法
/// 3. 实现搜索结果高亮
pub struct SearchSalesOrdersHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl SearchSalesOrdersHandler {
    /// 创建新的处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }

    /// 计算相关性得分和匹配字段
    fn calculate_relevance(&self, order: &SalesOrder, query: &str) -> (f32, Vec<String>) {
        let query_lower = query.to_lowercase();
        let mut score = 0.0f32;
        let mut matched_fields = Vec::new();

        // 检查订单编号（最高权重）
        if order.order_number().as_str().to_lowercase().contains(&query_lower) {
            score += 1.0;
            matched_fields.push("order_number".to_string());
        }

        // 检查客户参考号
        if let Some(customer_ref) = order.customer_reference() {
            if customer_ref.to_lowercase().contains(&query_lower) {
                score += 0.8;
                matched_fields.push("customer_reference".to_string());
            }
        }

        // 检查售达方名称
        if let Some(sold_to) = order.sold_to_party() {
            if sold_to.name().to_lowercase().contains(&query_lower) {
                score += 0.9;
                matched_fields.push("sold_to_party.name".to_string());
            }
            if sold_to.bp_number().to_lowercase().contains(&query_lower) {
                score += 0.7;
                matched_fields.push("sold_to_party.bp_number".to_string());
            }
        }

        // 检查行项目物料
        for item in order.items() {
            if item.material_number().to_lowercase().contains(&query_lower) {
                score += 0.6;
                if !matched_fields.contains(&"items.material_number".to_string()) {
                    matched_fields.push("items.material_number".to_string());
                }
            }
            if item.material_description().to_lowercase().contains(&query_lower) {
                score += 0.5;
                if !matched_fields.contains(&"items.material_description".to_string()) {
                    matched_fields.push("items.material_description".to_string());
                }
            }
        }

        // 归一化得分到 0-1 范围
        let normalized_score = (score / 4.0).min(1.0);
        (normalized_score, matched_fields)
    }
}

#[async_trait]
impl QueryHandler<SearchSalesOrdersQuery, SearchSalesOrdersResult> for SearchSalesOrdersHandler {
    /// 执行搜索销售订单查询
    async fn handle(&self, query: SearchSalesOrdersQuery) -> Result<SearchSalesOrdersResult> {
        // 验证搜索关键词
        let search_query = query.query.trim();
        if search_query.is_empty() {
            return Err(anyhow::anyhow!("搜索关键词不能为空"));
        }

        // 构建过滤器，将搜索词添加到过滤条件中
        let mut filter = query.filter.unwrap_or_default();
        filter.search_term = Some(search_query.to_string());
        let repo_filter: SalesOrderFilter = filter.into();

        // 使用仓储层的 list 方法获取订单
        let pagination = Pagination::new(1, 1000); // 获取较多订单用于搜索
        let page: Page<SalesOrder> = self
            .repository
            .list(&query.tenant_id, &repo_filter, &pagination, None)
            .await
            .map_err(|e| anyhow::anyhow!("查询订单失败: {}", e))?;

        // 计算相关性并过滤
        let mut results: Vec<SearchResultItem> = page
            .items
            .into_iter()
            .filter_map(|order| {
                let (score, matched_fields) = self.calculate_relevance(&order, search_query);
                if score > 0.0 {
                    Some(SearchResultItem {
                        sales_order: order,
                        relevance_score: score,
                        matched_fields,
                    })
                } else {
                    None
                }
            })
            .collect();

        // 按相关性排序
        results.sort_by(|a, b| {
            b.relevance_score
                .partial_cmp(&a.relevance_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 分页
        let total_count = results.len() as u64;
        let page_size = query.pagination.page_size.max(1);
        let total_pages = ((total_count as f64) / (page_size as f64)).ceil() as u32;
        let current_page = query.pagination.page.min(total_pages.max(1));
        let offset = ((current_page - 1) * page_size) as usize;

        let paged_results: Vec<SearchResultItem> = results
            .into_iter()
            .skip(offset)
            .take(page_size as usize)
            .collect();

        Ok(SearchSalesOrdersResult {
            items: paged_results,
            total_count,
            total_pages,
            current_page,
            page_size,
        })
    }
}
