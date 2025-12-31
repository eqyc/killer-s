//! 拒绝行项目命令
//!
//! 本模块实现销售订单行项目拒绝的命令和处理器。
//! 拒绝行项目会将其状态设置为已拒绝，并记录拒绝原因。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::SalesOrderId;

/// 拒绝行项目命令
#[derive(Debug, Clone)]
pub struct RejectItemCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 行项目ID
    pub item_id: Uuid,
    /// 拒绝原因代码
    pub rejection_reason: String,
    /// 拒绝原因文本（可选）
    pub rejection_reason_text: Option<String>,
    /// 操作人
    pub rejected_by: String,
}

impl Command for RejectItemCommand {}

/// 拒绝行项目错误类型
#[derive(Error, Debug)]
pub enum RejectItemError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 行项目未找到
    #[error("行项目未找到: {0}")]
    ItemNotFound(String),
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

/// 拒绝行项目命令处理器
pub struct RejectItemHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl RejectItemHandler {
    /// 创建新的处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<RejectItemCommand> for RejectItemHandler {
    /// 执行拒绝行项目命令
    ///
    /// # 业务规则
    /// - 订单必须存在
    /// - 行项目必须存在
    /// - 行项目状态必须允许拒绝（未完成、未已拒绝）
    /// - 必须提供拒绝原因
    async fn handle(&self, command: RejectItemCommand) -> Result<()> {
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

        // 拒绝行项目
        let reason_text = command
            .rejection_reason_text
            .unwrap_or_else(|| command.rejection_reason.clone());
        order
            .reject_item(
                command.item_id,
                &command.rejection_reason,
                &reason_text,
                &command.rejected_by,
            )
            .map_err(|e| anyhow::anyhow!("拒绝行项目失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
