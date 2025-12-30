//! 审批销售订单命令
//!
//! 本模块实现销售订单审批通过的命令和处理器。
//! 审批前会检查信用检查状态。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::SalesOrderId;

/// 审批销售订单命令
#[derive(Debug, Clone)]
pub struct ApproveSalesOrderCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 审批意见
    pub comment: Option<String>,
    /// 审批人
    pub approved_by: String,
}

impl Command for ApproveSalesOrderCommand {}

/// 审批销售订单错误类型
#[derive(Error, Debug)]
pub enum ApproveSalesOrderError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 信用冻结
    #[error("订单被信用冻结，无法审批")]
    CreditBlocked,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 审批销售订单命令处理器
pub struct ApproveSalesOrderHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl ApproveSalesOrderHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<ApproveSalesOrderCommand> for ApproveSalesOrderHandler {
    /// 执行审批销售订单命令
    ///
    /// # 处理流程
    /// 1. 加载订单
    /// 2. 检查乐观锁版本
    /// 3. 执行审批（检查信用状态）
    /// 4. 保存更新
    async fn handle(&self, command: ApproveSalesOrderCommand) -> Result<()> {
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

        // 审批订单
        order
            .approve(command.comment, &command.approved_by)
            .map_err(|e| anyhow::anyhow!("审批订单失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
