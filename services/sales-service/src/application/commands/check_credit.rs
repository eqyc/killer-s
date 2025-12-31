//! 信用检查命令
//!
//! 本模块实现销售订单信用检查的命令和处理器。
//! 信用检查会验证客户的信用额度是否足够支付订单金额。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use cqrs::{Command, CommandHandler};
use rust_decimal::Decimal;
use thiserror::Error;

use crate::domain::aggregates::{CreditCheckResult, CreditCheckStatus, SalesOrderError};
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::{Money, SalesOrderId};

/// 信用检查命令
#[derive(Debug, Clone)]
pub struct CheckCreditCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 操作人
    pub checked_by: String,
}

impl Command for CheckCreditCommand {}

/// 信用检查结果
#[derive(Debug, Clone)]
pub struct CheckCreditCommandResult {
    /// 检查状态
    pub status: CreditCheckStatus,
    /// 信用额度
    pub credit_limit: Option<Money>,
    /// 信用敞口
    pub credit_exposure: Option<Money>,
    /// 可用信用
    pub available_credit: Option<Money>,
    /// 是否通过
    pub passed: bool,
}

/// 信用检查错误类型
#[derive(Error, Debug)]
pub enum CheckCreditError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 客户未找到
    #[error("客户未找到")]
    CustomerNotFound,
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 信用检查命令处理器
///
/// 注意：当前实现为模拟信用检查，实际生产环境需要集成
/// 外部信用管理系统（如 SAP FI-AR 或专门的信用管理服务）
pub struct CheckCreditHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl CheckCreditHandler {
    /// 创建新的处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }

    /// 模拟信用检查逻辑
    ///
    /// 实际生产环境应该：
    /// 1. 调用信用管理服务获取客户信用额度
    /// 2. 计算客户当前信用敞口（未结订单 + 未结发票）
    /// 3. 比较订单金额与可用信用
    fn simulate_credit_check(
        &self,
        order_value: &Money,
        _customer_id: &str,
    ) -> CreditCheckResult {
        // 模拟信用额度（实际应从信用管理系统获取）
        let credit_limit = Money::new(Decimal::from(100000), order_value.currency_code());
        // 模拟当前敞口
        let credit_exposure = Money::new(Decimal::from(30000), order_value.currency_code());
        // 计算可用信用
        let available = credit_limit
            .subtract(&credit_exposure)
            .unwrap_or_else(|_| Money::zero(order_value.currency_code()));

        // 判断是否通过
        let status = if order_value.amount() <= available.amount() {
            CreditCheckStatus::Passed
        } else {
            CreditCheckStatus::Blocked
        };

        CreditCheckResult {
            status,
            credit_limit: Some(credit_limit),
            credit_exposure: Some(credit_exposure),
            available_credit: Some(available),
            checked_at: Some(Utc::now().naive_utc()),
            checked_by: None,
            release_reason: None,
        }
    }
}

#[async_trait]
impl CommandHandler<CheckCreditCommand> for CheckCreditHandler {
    /// 执行信用检查命令
    ///
    /// # 业务规则
    /// - 订单必须存在
    /// - 订单必须有售达方
    /// - 订单类型必须需要信用检查
    async fn handle(&self, command: CheckCreditCommand) -> Result<()> {
        // 加载订单
        let mut order = self
            .repository
            .find_by_id(&command.tenant_id, command.order_id)
            .await
            .map_err(|e| anyhow::anyhow!("加载订单失败: {}", e))?
            .ok_or_else(|| anyhow::anyhow!("订单未找到: {}", command.order_id))?;

        // 检查订单类型是否需要信用检查
        if !order.order_type().requires_credit_check() {
            // 不需要信用检查的订单类型，直接标记为通过
            let result = CreditCheckResult {
                status: CreditCheckStatus::Passed,
                credit_limit: None,
                credit_exposure: None,
                available_credit: None,
                checked_at: Some(Utc::now().naive_utc()),
                checked_by: Some(command.checked_by.clone()),
                release_reason: Some("订单类型不需要信用检查".to_string()),
            };
            order.record_credit_check(result, &command.checked_by);
            self.repository
                .update(&order)
                .await
                .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;
            return Ok(());
        }

        // 获取客户ID
        let customer_id = order
            .sold_to_party()
            .map(|p| p.business_partner_id().to_string())
            .ok_or_else(|| anyhow::anyhow!("订单缺少售达方信息"))?;

        // 执行信用检查
        let mut result = self.simulate_credit_check(order.net_value(), &customer_id);
        result.checked_by = Some(command.checked_by.clone());

        // 记录检查结果
        order.record_credit_check(result, &command.checked_by);

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
