//! 取消销售订单命令
//!
//! 本模块实现销售订单取消的命令和处理器。
//! 只有未完成发货或开票的订单才能取消。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::SalesOrderId;

/// 取消销售订单命令
#[derive(Debug, Clone)]
pub struct CancelSalesOrderCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 取消原因
    pub reason: String,
    /// 取消人
    pub cancelled_by: String,
}

impl Command for CancelSalesOrderCommand {}

/// 取消销售订单错误类型
#[derive(Error, Debug)]
pub enum CancelSalesOrderError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 订单不可取消
    #[error("订单状态不允许取消")]
    NotCancellable,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 取消销售订单命令处理器
pub struct CancelSalesOrderHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl CancelSalesOrderHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<CancelSalesOrderCommand> for CancelSalesOrderHandler {
    /// 执行取消销售订单命令
    async fn handle(&self, command: CancelSalesOrderCommand) -> Result<()> {
        // 加载订单
        let mut order = self
            .repository
            .find_by_id(&command.tenant_id, command.order_id)
            .await
            .map_err(|e| anyhow::anyhow!("加载订单失败: {}", e))?
            .ok_or_else(|| anyhow::anyhow!("订单未找到: {}", command.order_id))?;

        // 检查乐观锁版本
        order
            .check_version(command.expected_version)
            .map_err(|e| anyhow::anyhow!("版本冲突: {}", e))?;

        // 取消订单
        order
            .cancel(&command.reason, &command.cancelled_by)
            .map_err(|e| anyhow::anyhow!("取消订单失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
