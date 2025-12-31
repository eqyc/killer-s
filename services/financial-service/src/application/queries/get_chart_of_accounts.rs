//! 获取科目表查询
//!
//! 本模块实现单个科目表的查询功能。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::ChartOfAccounts;
use crate::domain::repositories::ChartOfAccountsRepository;
use crate::domain::value_objects::AccountId;

/// 按 ID 查询科目表
///
/// 使用内部 UUID 标识符查询科目表。
#[derive(Debug, Clone)]
pub struct GetChartOfAccountsByIdQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目表 ID
    pub id: AccountId,
}

impl Query for GetChartOfAccountsByIdQuery {}

/// 按代码查询科目表
///
/// 使用科目表代码查询科目表。
#[derive(Debug, Clone)]
pub struct GetChartOfAccountsByCodeQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目表代码
    pub code: String,
}

impl Query for GetChartOfAccountsByCodeQuery {}

/// 按 ID 查询处理器
pub struct GetChartOfAccountsByIdHandler {
    /// 科目表仓储
    repository: Arc<dyn ChartOfAccountsRepository>,
}

impl GetChartOfAccountsByIdHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn ChartOfAccountsRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetChartOfAccountsByIdQuery, Option<ChartOfAccounts>>
    for GetChartOfAccountsByIdHandler
{
    /// 执行按 ID 查询
    ///
    /// # 返回
    /// - `Some(ChartOfAccounts)` - 找到科目表
    /// - `None` - 未找到
    async fn handle(
        &self,
        query: GetChartOfAccountsByIdQuery,
    ) -> Result<Option<ChartOfAccounts>> {
        self.repository
            .find_by_id(&query.tenant_id, query.id)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 按代码查询处理器
pub struct GetChartOfAccountsByCodeHandler {
    /// 科目表仓储
    repository: Arc<dyn ChartOfAccountsRepository>,
}

impl GetChartOfAccountsByCodeHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn ChartOfAccountsRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetChartOfAccountsByCodeQuery, Option<ChartOfAccounts>>
    for GetChartOfAccountsByCodeHandler
{
    /// 执行按代码查询
    ///
    /// # 返回
    /// - `Some(ChartOfAccounts)` - 找到科目表
    /// - `None` - 未找到
    async fn handle(
        &self,
        query: GetChartOfAccountsByCodeQuery,
    ) -> Result<Option<ChartOfAccounts>> {
        self.repository
            .find_by_code(&query.tenant_id, &query.code)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
