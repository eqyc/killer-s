//! 移除行项目命令
//!
//! 本模块实现从销售订单移除行项目的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::SalesOrderId;

/// 移除行项目命令
#[derive(Debug, Clone)]
pub struct RemoveItemCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 行项目ID
    pub item_id: Uuid,
    /// 操作人
    pub updated_by: String,
}

impl Command for RemoveItemCommand {}

/// 移除行项目错误类型
#[derive(Error, Debug)]
pub enum RemoveItemError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 行项目未找到
    #[error("行项目未找到: {0}")]
    ItemNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 订单不可修改
    #[error("订单状态不允许修改")]
    OrderNotModifiable,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 移除行项目命令处理器
pub struct RemoveItemHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl RemoveItemHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<RemoveItemCommand> for RemoveItemHandler {
    /// 执行移除行项目命令
    async fn handle(&self, command: RemoveItemCommand) -> Result<()> {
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

        // 移除行项目
        order
            .remove_item(command.item_id, &command.updated_by)
            .map_err(|e| anyhow::anyhow!("移除行项目失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
