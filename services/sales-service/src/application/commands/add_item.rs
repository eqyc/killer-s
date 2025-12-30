//! 添加行项目命令
//!
//! 本模块实现向销售订单添加行项目的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use rust_decimal::Decimal;
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::{Quantity, SalesOrderId};

/// 添加行项目命令
#[derive(Debug, Clone)]
pub struct AddItemCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 物料ID
    pub material_id: Uuid,
    /// 物料编号
    pub material_number: String,
    /// 物料描述
    pub material_description: String,
    /// 数量
    pub quantity: Decimal,
    /// 单位
    pub unit: String,
    /// 工厂
    pub plant: String,
    /// 操作人
    pub updated_by: String,
}

impl Command for AddItemCommand {}

/// 添加行项目的返回结果
#[derive(Debug, Clone)]
pub struct AddItemResult {
    /// 新增行项目ID
    pub item_id: Uuid,
    /// 行号
    pub item_number: i32,
}

/// 添加行项目错误类型
#[derive(Error, Debug)]
pub enum AddItemError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 订单不可修改
    #[error("订单状态不允许添加行项目")]
    OrderNotModifiable,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 添加行项目命令处理器
pub struct AddItemHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl AddItemHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<AddItemCommand> for AddItemHandler {
    /// 执行添加行项目命令
    async fn handle(&self, command: AddItemCommand) -> Result<()> {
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

        // 创建数量
        let quantity = Quantity::new(command.quantity, &command.unit);

        // 添加行项目
        order
            .add_item(
                command.material_id,
                &command.material_number,
                &command.material_description,
                quantity,
                &command.plant,
                &command.updated_by,
            )
            .map_err(|e| anyhow::anyhow!("添加行项目失败: {}", e))?;

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
