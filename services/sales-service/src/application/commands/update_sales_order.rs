//! 更新销售订单命令
//!
//! 本模块实现销售订单更新的命令和处理器。
//! 支持部分更新，使用 FieldMask 指定要更新的字段。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::{Incoterms, SalesOrderId};

/// 更新销售订单命令
#[derive(Debug, Clone)]
pub struct UpdateSalesOrderCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 要更新的字段列表
    pub update_fields: Vec<String>,
    /// 更新数据
    pub update_data: UpdateSalesOrderData,
    /// 操作人
    pub updated_by: String,
}

/// 可更新的订单数据
#[derive(Debug, Clone, Default)]
pub struct UpdateSalesOrderData {
    /// 请求交货日期
    pub requested_delivery_date: Option<NaiveDateTime>,
    /// 定价日期
    pub pricing_date: Option<NaiveDateTime>,
    /// 付款条件
    pub payment_terms: Option<String>,
    /// 国际贸易条款
    pub incoterms: Option<Incoterms>,
    /// 客户参考号
    pub customer_reference: Option<String>,
    /// 装运条件
    pub shipping_condition: Option<String>,
    /// 备注
    pub notes: Option<String>,
}

impl Command for UpdateSalesOrderCommand {}

/// 更新销售订单错误类型
#[derive(Error, Debug)]
pub enum UpdateSalesOrderError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 无效的字段
    #[error("无效的更新字段: {0}")]
    InvalidField(String),
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 更新销售订单命令处理器
pub struct UpdateSalesOrderHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl UpdateSalesOrderHandler {
    /// 创建新的处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<UpdateSalesOrderCommand> for UpdateSalesOrderHandler {
    /// 执行更新销售订单命令
    ///
    /// # 业务规则
    /// - 订单必须存在
    /// - 订单状态必须允许修改（草稿、已提交、待审批）
    /// - 只更新 update_fields 中指定的字段
    async fn handle(&self, command: UpdateSalesOrderCommand) -> Result<()> {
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

        // 根据 update_fields 更新对应字段
        for field in &command.update_fields {
            match field.as_str() {
                "requested_delivery_date" => {
                    if let Some(date) = command.update_data.requested_delivery_date {
                        order
                            .set_requested_delivery_date(date, &command.updated_by)
                            .map_err(|e| anyhow::anyhow!("设置交货日期失败: {}", e))?;
                    }
                }
                "pricing_date" => {
                    if let Some(date) = command.update_data.pricing_date {
                        order
                            .set_pricing_date(date, &command.updated_by)
                            .map_err(|e| anyhow::anyhow!("设置定价日期失败: {}", e))?;
                    }
                }
                "payment_terms" => {
                    if let Some(ref terms) = command.update_data.payment_terms {
                        order
                            .set_payment_terms(terms, &command.updated_by)
                            .map_err(|e| anyhow::anyhow!("设置付款条件失败: {}", e))?;
                    }
                }
                "incoterms" => {
                    if let Some(ref incoterms) = command.update_data.incoterms {
                        order
                            .set_incoterms(incoterms.clone(), &command.updated_by)
                            .map_err(|e| anyhow::anyhow!("设置贸易条款失败: {}", e))?;
                    }
                }
                "customer_reference" => {
                    if let Some(ref reference) = command.update_data.customer_reference {
                        order
                            .set_customer_reference(reference, &command.updated_by)
                            .map_err(|e| anyhow::anyhow!("设置客户参考号失败: {}", e))?;
                    }
                }
                "notes" => {
                    if let Some(ref notes) = command.update_data.notes {
                        order
                            .set_notes(notes, &command.updated_by)
                            .map_err(|e| anyhow::anyhow!("设置备注失败: {}", e))?;
                    }
                }
                _ => {
                    // 忽略未知字段，或者可以返回错误
                    tracing::warn!("忽略未知的更新字段: {}", field);
                }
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
