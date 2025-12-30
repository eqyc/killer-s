//! 放行信用冻结命令
//!
//! 本模块实现手动放行信用冻结的命令和处理器。
//! 用于在订单被信用检查冻结后，经过审批手动放行。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::SalesOrderId;

/// 放行信用冻结命令
#[derive(Debug, Clone)]
pub struct ReleaseCreditBlockCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 放行原因
    pub reason: String,
    /// 放行人
    pub released_by: String,
}

impl Command for ReleaseCreditBlockCommand {}

/// 放行信用冻结错误类型
#[derive(Error, Debug)]
pub enum ReleaseCreditBlockError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 订单未被信用冻结
    #[error("订单未被信用冻结")]
    NotCreditBlocked,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 放行信用冻结命令处理器
pub struct ReleaseCreditBlockHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl ReleaseCreditBlockHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<ReleaseCreditBlockCommand> for ReleaseCreditBlockHandler {
    /// 执行放行信用冻结命令
    async fn handle(&self, command: ReleaseCreditBlockCommand) -> Result<()> {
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

        // 放行信用冻结
        order
            .release_credit_block(&command.reason, &command.released_by)
            .map_err(|e| anyhow::anyhow!("放行信用冻结失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
