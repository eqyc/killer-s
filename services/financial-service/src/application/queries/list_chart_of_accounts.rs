//! 列表科目表查询
//!
//! 本模块实现科目表列表查询功能，支持分页。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::ChartOfAccounts;
use crate::domain::repositories::{ChartOfAccountsRepository, Page, Pagination};

/// 列表科目表查询
///
/// 查询租户下的所有科目表，支持分页。
#[derive(Debug, Clone)]
pub struct ListChartOfAccountsQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 分页参数
    pub page: u32,
    /// 每页记录数
    pub page_size: u32,
}

impl Query for ListChartOfAccountsQuery {}

/// 列表科目表查询处理器
pub struct ListChartOfAccountsHandler {
    /// 科目表仓储
    repository: Arc<dyn ChartOfAccountsRepository>,
}

impl ListChartOfAccountsHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn ChartOfAccountsRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListChartOfAccountsQuery, Page<ChartOfAccounts>>
    for ListChartOfAccountsHandler
{
    /// 执行列表查询
    ///
    /// # 返回
    /// 包含分页信息的科目表列表
    async fn handle(&self, query: ListChartOfAccountsQuery) -> Result<Page<ChartOfAccounts>> {
        let pagination = Pagination::new(query.page, query.page_size);

        self.repository
            .list(&query.tenant_id, &pagination)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
