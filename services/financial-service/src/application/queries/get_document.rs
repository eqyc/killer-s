//! 获取会计凭证查询
//!
//! 本模块实现单个会计凭证的查询功能。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};
use uuid::Uuid;

use crate::domain::aggregates::AccountingDocument;
use crate::domain::repositories::DocumentRepository;
use crate::domain::value_objects::{CompanyCode, DocumentNumber};

/// 按 ID 查询会计凭证
///
/// 使用内部 UUID 标识符查询会计凭证。
#[derive(Debug, Clone)]
pub struct GetDocumentByIdQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 凭证 ID
    pub id: Uuid,
}

impl Query for GetDocumentByIdQuery {}

/// 按凭证编号查询会计凭证
///
/// 使用凭证编号查询会计凭证。
#[derive(Debug, Clone)]
pub struct GetDocumentByNumberQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码
    pub company_code: String,
    /// 会计年度
    pub fiscal_year: i32,
    /// 凭证编号
    pub document_number: String,
}

impl Query for GetDocumentByNumberQuery {}

/// 按 ID 查询处理器
pub struct GetDocumentByIdHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl GetDocumentByIdHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetDocumentByIdQuery, Option<AccountingDocument>> for GetDocumentByIdHandler {
    /// 执行按 ID 查询
    ///
    /// # 返回
    /// - `Some(AccountingDocument)` - 找到会计凭证
    /// - `None` - 未找到
    async fn handle(&self, query: GetDocumentByIdQuery) -> Result<Option<AccountingDocument>> {
        self.repository
            .find_by_id(&query.tenant_id, query.id)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 按凭证编号查询处理器
pub struct GetDocumentByNumberHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl GetDocumentByNumberHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetDocumentByNumberQuery, Option<AccountingDocument>>
    for GetDocumentByNumberHandler
{
    /// 执行按凭证编号查询
    ///
    /// # 返回
    /// - `Some(AccountingDocument)` - 找到会计凭证
    /// - `None` - 未找到
    async fn handle(&self, query: GetDocumentByNumberQuery) -> Result<Option<AccountingDocument>> {
        let company_code = CompanyCode::new(&query.company_code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        let document_number = DocumentNumber::new(&query.document_number)
            .map_err(|e| anyhow::anyhow!("凭证编号格式无效: {}", e))?;

        self.repository
            .find_by_document_number(
                &query.tenant_id,
                &company_code,
                query.fiscal_year,
                &document_number,
            )
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
