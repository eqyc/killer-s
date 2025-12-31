//! 获取公司代码查询
//!
//! 本模块实现单个公司代码的查询功能。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::CompanyCode;
use crate::domain::repositories::CompanyCodeRepository;
use crate::domain::value_objects::{AccountId, CompanyCode as CompanyCodeValue};

/// 按 ID 查询公司代码
///
/// 使用内部 UUID 标识符查询公司代码。
#[derive(Debug, Clone)]
pub struct GetCompanyCodeByIdQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码 ID
    pub id: AccountId,
}

impl Query for GetCompanyCodeByIdQuery {}

/// 按代码值查询公司代码
///
/// 使用公司代码值查询公司代码。
#[derive(Debug, Clone)]
pub struct GetCompanyCodeByCodeQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码值
    pub code: String,
}

impl Query for GetCompanyCodeByCodeQuery {}

/// 按 ID 查询处理器
pub struct GetCompanyCodeByIdHandler {
    /// 公司代码仓储
    repository: Arc<dyn CompanyCodeRepository>,
}

impl GetCompanyCodeByIdHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn CompanyCodeRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetCompanyCodeByIdQuery, Option<CompanyCode>> for GetCompanyCodeByIdHandler {
    /// 执行按 ID 查询
    ///
    /// # 返回
    /// - `Some(CompanyCode)` - 找到公司代码
    /// - `None` - 未找到
    async fn handle(&self, query: GetCompanyCodeByIdQuery) -> Result<Option<CompanyCode>> {
        self.repository
            .find_by_id(&query.tenant_id, query.id)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 按代码值查询处理器
pub struct GetCompanyCodeByCodeHandler {
    /// 公司代码仓储
    repository: Arc<dyn CompanyCodeRepository>,
}

impl GetCompanyCodeByCodeHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn CompanyCodeRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetCompanyCodeByCodeQuery, Option<CompanyCode>>
    for GetCompanyCodeByCodeHandler
{
    /// 执行按代码值查询
    ///
    /// # 返回
    /// - `Some(CompanyCode)` - 找到公司代码
    /// - `None` - 未找到
    async fn handle(&self, query: GetCompanyCodeByCodeQuery) -> Result<Option<CompanyCode>> {
        // 验证公司代码格式
        let _ = CompanyCodeValue::new(&query.code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        self.repository
            .find_by_code(&query.tenant_id, &query.code)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
