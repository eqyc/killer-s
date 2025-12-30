//! 业务伙伴列表查询
//!
//! 本模块实现业务伙伴的列表查询、搜索和统计功能。
//! 支持多条件过滤、分页和排序。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::BusinessPartner;
use crate::domain::repositories::{
    BusinessPartnerFilter, BusinessPartnerRepository, Page, Pagination, Sort,
};

/// 列表查询
///
/// 支持过滤、分页和排序的业务伙伴列表查询。
#[derive(Debug, Clone)]
pub struct ListBusinessPartnersQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 过滤条件
    pub filter: BusinessPartnerFilter,
    /// 分页参数
    pub pagination: Pagination,
    /// 排序规则
    pub sort: Vec<Sort>,
}

impl Query for ListBusinessPartnersQuery {}

/// 列表查询结果类型
pub type ListBusinessPartnersResult = Page<BusinessPartner>;

/// 列表查询处理器
pub struct ListBusinessPartnersHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl ListBusinessPartnersHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListBusinessPartnersQuery, ListBusinessPartnersResult>
    for ListBusinessPartnersHandler
{
    /// 执行列表查询
    ///
    /// # 返回
    /// 分页的业务伙伴列表
    async fn handle(&self, query: ListBusinessPartnersQuery) -> Result<ListBusinessPartnersResult> {
        let sort_refs: Vec<Sort> = query.sort;
        let sort_slice = if sort_refs.is_empty() {
            None
        } else {
            Some(sort_refs.as_slice())
        };

        self.repository
            .list(&query.tenant_id, &query.filter, &query.pagination, sort_slice)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 全文搜索查询
///
/// 基于关键词搜索业务伙伴，支持相关度排序。
#[derive(Debug, Clone)]
pub struct SearchBusinessPartnersQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 搜索关键词
    pub search_term: String,
    /// 附加过滤条件
    pub filter: BusinessPartnerFilter,
    /// 分页参数
    pub pagination: Pagination,
}

impl Query for SearchBusinessPartnersQuery {}

/// 搜索结果
///
/// 包含业务伙伴数据和搜索相关度信息
#[derive(Debug, Clone)]
pub struct BusinessPartnerSearchResult {
    /// 业务伙伴数据
    pub business_partner: BusinessPartner,
    /// 相关度得分（0.0 - 1.0）
    pub relevance_score: f32,
    /// 匹配的字段列表
    pub matched_fields: Vec<String>,
}

/// 搜索查询处理器
pub struct SearchBusinessPartnersHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl SearchBusinessPartnersHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<SearchBusinessPartnersQuery, Page<BusinessPartnerSearchResult>>
    for SearchBusinessPartnersHandler
{
    /// 执行全文搜索
    ///
    /// # 说明
    /// 当前实现使用简单的数据库过滤。
    /// 生产环境建议集成 OpenSearch/Elasticsearch。
    async fn handle(
        &self,
        query: SearchBusinessPartnersQuery,
    ) -> Result<Page<BusinessPartnerSearchResult>> {
        // 当前使用列表查询实现，后续可集成专业搜索引擎
        let filter = BusinessPartnerFilter {
            search_term: Some(query.search_term),
            ..query.filter
        };

        let page = self
            .repository
            .list(&query.tenant_id, &filter, &query.pagination, None)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))?;

        // 转换为搜索结果（基础实现）
        let results: Vec<BusinessPartnerSearchResult> = page
            .items
            .into_iter()
            .map(|bp| BusinessPartnerSearchResult {
                business_partner: bp,
                relevance_score: 1.0, // 占位得分
                matched_fields: vec!["name".to_string()], // 占位字段
            })
            .collect();

        Ok(Page {
            items: results,
            total_count: page.total_count,
            total_pages: page.total_pages,
            current_page: page.current_page,
            page_size: page.page_size,
        })
    }
}

/// 统计查询
///
/// 统计符合条件的业务伙伴数量。
#[derive(Debug, Clone)]
pub struct CountBusinessPartnersQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 过滤条件
    pub filter: BusinessPartnerFilter,
}

impl Query for CountBusinessPartnersQuery {}

/// 统计查询处理器
pub struct CountBusinessPartnersHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl CountBusinessPartnersHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<CountBusinessPartnersQuery, u64> for CountBusinessPartnersHandler {
    /// 执行统计查询
    ///
    /// # 返回
    /// 符合条件的业务伙伴数量
    async fn handle(&self, query: CountBusinessPartnersQuery) -> Result<u64> {
        self.repository
            .count(&query.tenant_id, &query.filter)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
