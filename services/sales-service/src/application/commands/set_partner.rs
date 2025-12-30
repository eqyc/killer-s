//! 设置合作伙伴命令
//!
//! 本模块实现设置销售订单合作伙伴的命令和处理器。
//! 支持设置售达方、送达方、票据方、付款方。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::{OrderPartner, PartnerFunction, SalesOrderId};

/// 设置合作伙伴命令
#[derive(Debug, Clone)]
pub struct SetPartnerCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 合作伙伴功能
    pub partner_function: PartnerFunction,
    /// 业务伙伴ID
    pub business_partner_id: Uuid,
    /// BP 编号
    pub bp_number: String,
    /// 名称
    pub name: String,
    /// 操作人
    pub updated_by: String,
}

impl Command for SetPartnerCommand {}

/// 设置合作伙伴错误类型
#[derive(Error, Debug)]
pub enum SetPartnerError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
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

/// 设置合作伙伴命令处理器
pub struct SetPartnerHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl SetPartnerHandler {
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<SetPartnerCommand> for SetPartnerHandler {
    /// 执行设置合作伙伴命令
    async fn handle(&self, command: SetPartnerCommand) -> Result<()> {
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

        // 创建合作伙伴
        let partner = OrderPartner::new(
            command.partner_function,
            command.business_partner_id,
            &command.bp_number,
            &command.name,
        );

        // 根据功能类型设置合作伙伴
        match command.partner_function {
            PartnerFunction::SoldTo => {
                order
                    .set_sold_to_party(partner, &command.updated_by)
                    .map_err(|e| anyhow::anyhow!("设置售达方失败: {}", e))?;
            }
            PartnerFunction::ShipTo => {
                order
                    .set_ship_to_party(partner, &command.updated_by)
                    .map_err(|e| anyhow::anyhow!("设置送达方失败: {}", e))?;
            }
            PartnerFunction::BillTo => {
                order
                    .set_bill_to_party(partner, &command.updated_by)
                    .map_err(|e| anyhow::anyhow!("设置票据方失败: {}", e))?;
            }
            PartnerFunction::Payer => {
                order
                    .set_payer(partner, &command.updated_by)
                    .map_err(|e| anyhow::anyhow!("设置付款方失败: {}", e))?;
            }
            _ => {
                return Err(anyhow::anyhow!("不支持的合作伙伴功能类型"));
            }
        }

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
