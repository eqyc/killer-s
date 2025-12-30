//! 获取业务伙伴查询
//!
//! 本模块实现单个业务伙伴的查询功能。
//! 支持按 ID 或 BP 编号查询。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::BusinessPartner;
use crate::domain::repositories::BusinessPartnerRepository;
use crate::domain::value_objects::{BpNumber, BusinessPartnerId};

/// 按 ID 查询业务伙伴
///
/// 使用内部 UUID 标识符查询业务伙伴。
#[derive(Debug, Clone)]
pub struct GetBusinessPartnerByIdQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub id: BusinessPartnerId,
}

impl Query for GetBusinessPartnerByIdQuery {}

/// 按编号查询业务伙伴
///
/// 使用人类可读的 BP 编号查询业务伙伴。
#[derive(Debug, Clone)]
pub struct GetBusinessPartnerByNumberQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴编号
    pub bp_number: BpNumber,
}

impl Query for GetBusinessPartnerByNumberQuery {}

/// 按 ID 查询处理器
pub struct GetBusinessPartnerByIdHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl GetBusinessPartnerByIdHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetBusinessPartnerByIdQuery, Option<BusinessPartner>>
    for GetBusinessPartnerByIdHandler
{
    /// 执行按 ID 查询
    ///
    /// # 返回
    /// - `Some(BusinessPartner)` - 找到业务伙伴
    /// - `None` - 未找到
    async fn handle(&self, query: GetBusinessPartnerByIdQuery) -> Result<Option<BusinessPartner>> {
        self.repository
            .find_by_id(&query.tenant_id, query.id)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 按编号查询处理器
pub struct GetBusinessPartnerByNumberHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl GetBusinessPartnerByNumberHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetBusinessPartnerByNumberQuery, Option<BusinessPartner>>
    for GetBusinessPartnerByNumberHandler
{
    /// 执行按编号查询
    ///
    /// # 返回
    /// - `Some(BusinessPartner)` - 找到业务伙伴
    /// - `None` - 未找到
    async fn handle(
        &self,
        query: GetBusinessPartnerByNumberQuery,
    ) -> Result<Option<BusinessPartner>> {
        self.repository
            .find_by_bp_number(&query.tenant_id, &query.bp_number)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
