//! 获取总账科目查询
//!
//! 本模块实现单个总账科目的查询功能。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::GLAccount;
use crate::domain::repositories::GLAccountRepository;
use crate::domain::value_objects::{AccountId, AccountNumber};

/// 按 ID 查询总账科目
///
/// 使用内部 UUID 标识符查询总账科目。
#[derive(Debug, Clone)]
pub struct GetGLAccountByIdQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目 ID
    pub id: AccountId,
}

impl Query for GetGLAccountByIdQuery {}

/// 按科目编号查询总账科目
///
/// 使用科目编号查询总账科目。
#[derive(Debug, Clone)]
pub struct GetGLAccountByNumberQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目表 ID
    pub chart_of_accounts_id: AccountId,
    /// 科目编号
    pub account_number: String,
}

impl Query for GetGLAccountByNumberQuery {}

/// 按 ID 查询处理器
pub struct GetGLAccountByIdHandler {
    /// 总账科目仓储
    repository: Arc<dyn GLAccountRepository>,
}

impl GetGLAccountByIdHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn GLAccountRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetGLAccountByIdQuery, Option<GLAccount>> for GetGLAccountByIdHandler {
    /// 执行按 ID 查询
    ///
    /// # 返回
    /// - `Some(GLAccount)` - 找到总账科目
    /// - `None` - 未找到
    async fn handle(&self, query: GetGLAccountByIdQuery) -> Result<Option<GLAccount>> {
        self.repository
            .find_by_id(&query.tenant_id, query.id)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 按科目编号查询处理器
pub struct GetGLAccountByNumberHandler {
    /// 总账科目仓储
    repository: Arc<dyn GLAccountRepository>,
}

impl GetGLAccountByNumberHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn GLAccountRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetGLAccountByNumberQuery, Option<GLAccount>> for GetGLAccountByNumberHandler {
    /// 执行按科目编号查询
    ///
    /// # 返回
    /// - `Some(GLAccount)` - 找到总账科目
    /// - `None` - 未找到
    async fn handle(&self, query: GetGLAccountByNumberQuery) -> Result<Option<GLAccount>> {
        let account_number = AccountNumber::new(&query.account_number)
            .map_err(|e| anyhow::anyhow!("科目编号格式无效: {}", e))?;

        self.repository
            .find_by_account_number(&query.tenant_id, query.chart_of_accounts_id, &account_number)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
