//! 获取销售订单查询
//!
//! 本模块实现单个销售订单的查询功能。
//! 支持按 ID 或订单编号查询。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::SalesOrder;
use crate::domain::repositories::SalesOrderRepository;
use crate::domain::value_objects::{OrderNumber, SalesOrderId};

/// 按 ID 查询销售订单
///
/// 使用内部 UUID 标识符查询销售订单。
#[derive(Debug, Clone)]
pub struct GetSalesOrderByIdQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单 ID
    pub id: SalesOrderId,
}

impl Query for GetSalesOrderByIdQuery {}

/// 按订单编号查询销售订单
///
/// 使用人类可读的订单编号查询销售订单。
#[derive(Debug, Clone)]
pub struct GetSalesOrderByNumberQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单编号
    pub order_number: OrderNumber,
}

impl Query for GetSalesOrderByNumberQuery {}

/// 按 ID 查询处理器
pub struct GetSalesOrderByIdHandler {
    /// 销售订单仓储
    repository: Arc<dyn SalesOrderRepository>,
}

impl GetSalesOrderByIdHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetSalesOrderByIdQuery, Option<SalesOrder>> for GetSalesOrderByIdHandler {
    /// 执行按 ID 查询
    ///
    /// # 返回
    /// - `Some(SalesOrder)` - 找到销售订单
    /// - `None` - 未找到
    async fn handle(&self, query: GetSalesOrderByIdQuery) -> Result<Option<SalesOrder>> {
        self.repository
            .find_by_id(&query.tenant_id, query.id)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}

/// 按订单编号查询处理器
pub struct GetSalesOrderByNumberHandler {
    /// 销售订单仓储
    repository: Arc<dyn SalesOrderRepository>,
}

impl GetSalesOrderByNumberHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetSalesOrderByNumberQuery, Option<SalesOrder>>
    for GetSalesOrderByNumberHandler
{
    /// 执行按订单编号查询
    ///
    /// # 返回
    /// - `Some(SalesOrder)` - 找到销售订单
    /// - `None` - 未找到
    async fn handle(&self, query: GetSalesOrderByNumberQuery) -> Result<Option<SalesOrder>> {
        self.repository
            .find_by_order_number(&query.tenant_id, &query.order_number)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
