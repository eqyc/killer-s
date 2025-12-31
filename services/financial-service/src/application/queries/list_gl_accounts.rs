//! 列表总账科目查询
//!
//! 本模块实现总账科目列表查询功能，支持过滤、分页和排序。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::{AccountType, GLAccount};
use crate::domain::repositories::{GLAccountFilter, GLAccountRepository, Page, Pagination, Sort, SortDirection};
use crate::domain::value_objects::AccountId;

/// 列表总账科目查询
///
/// 查询科目表下的所有总账科目，支持过滤、分页和排序。
#[derive(Debug, Clone)]
pub struct ListGLAccountsQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目表 ID
    pub chart_of_accounts_id: AccountId,
    /// 科目类型过滤（可选）
    pub account_types: Option<Vec<AccountType>>,
    /// 科目组过滤（可选）
    pub account_group: Option<String>,
    /// 只显示允许过账的科目
    pub only_posting_allowed: bool,
    /// 只显示管理行项目的科目
    pub only_with_line_items: bool,
    /// 搜索关键词（可选）
    pub search_term: Option<String>,
    /// 父科目 ID（可选，查询子科目）
    pub parent_account_id: Option<AccountId>,
    /// 层次级别（可选）
    pub level: Option<i32>,
    /// 分页参数
    pub page: u32,
    /// 每页记录数
    pub page_size: u32,
    /// 排序字段（可选，默认按科目编号升序）
    pub sort_by: Option<String>,
    /// 排序方向（可选，默认升序）
    pub sort_direction: Option<String>,
}

impl Query for ListGLAccountsQuery {}

/// 列表总账科目查询处理器
pub struct ListGLAccountsHandler {
    /// 总账科目仓储
    repository: Arc<dyn GLAccountRepository>,
}

impl ListGLAccountsHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn GLAccountRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListGLAccountsQuery, Page<GLAccount>> for ListGLAccountsHandler {
    /// 执行列表查询
    ///
    /// # 返回
    /// 包含分页信息的总账科目列表
    async fn handle(&self, query: ListGLAccountsQuery) -> Result<Page<GLAccount>> {
        // 构建过滤器
        let mut filter = GLAccountFilter::new();

        if let Some(types) = query.account_types {
            filter = filter.with_account_types(types);
        }

        if let Some(group) = query.account_group {
            filter = filter.with_account_group(group);
        }

        if query.only_posting_allowed {
            filter = filter.only_posting_allowed();
        }

        filter.only_with_line_items = query.only_with_line_items;

        if let Some(term) = query.search_term {
            filter = filter.with_search(term);
        }

        if let Some(parent_id) = query.parent_account_id {
            filter = filter.with_parent(parent_id);
        }

        filter.level = query.level;

        // 构建分页参数
        let pagination = Pagination::new(query.page, query.page_size);

        // 构建排序规则
        let sort = if let Some(sort_field) = query.sort_by {
            let direction = match query.sort_direction.as_deref() {
                Some("desc") | Some("DESC") => SortDirection::Descending,
                _ => SortDirection::Ascending,
            };
            vec![Sort {
                field: sort_field,
                direction,
            }]
        } else {
            // 默认按科目编号升序
            vec![Sort::asc("account_number")]
        };

        self.repository
            .list(
                &query.tenant_id,
                query.chart_of_accounts_id,
                &filter,
                &pagination,
                Some(&sort),
            )
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
