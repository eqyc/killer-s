//! 提交销售订单命令
//!
//! 本模块实现提交销售订单进行审批的命令和处理器。
//! 提交前会验证订单的完整性（售达方、行项目等）。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::SalesOrderId;

/// 提交销售订单命令
#[derive(Debug, Clone)]
pub struct SubmitSalesOrderCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 提交人
    pub submitted_by: String,
}

impl Command for SubmitSalesOrderCommand {}

/// 提交销售订单错误类型
#[derive(Error, Debug)]
pub enum SubmitSalesOrderError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 提交销售订单命令处理器
pub struct SubmitSalesOrderHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl SubmitSalesOrderHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<SubmitSalesOrderCommand> for SubmitSalesOrderHandler {
    /// 执行提交销售订单命令
    ///
    /// # 处理流程
    /// 1. 加载订单
    /// 2. 检查乐观锁版本
    /// 3. 执行提交操作（验证完整性）
    /// 4. 保存更新
    async fn handle(&self, command: SubmitSalesOrderCommand) -> Result<()> {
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

        // 提交订单
        order
            .submit(&command.submitted_by)
            .map_err(|e| anyhow::anyhow!("提交订单失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        // TODO: 发布领域事件
        // let events = order.take_uncommitted_events();
        // self.event_publisher.publish_all(events).await?;

        Ok(())
    }
}
