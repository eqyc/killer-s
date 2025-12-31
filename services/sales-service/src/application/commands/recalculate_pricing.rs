//! 重新计算定价命令
//!
//! 本模块实现销售订单定价重新计算的命令和处理器。
//! 当定价日期变更或需要刷新价格时使用。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Command, CommandHandler};
use rust_decimal::Decimal;
use thiserror::Error;

use crate::domain::aggregates::SalesOrderError;
use crate::domain::repositories::{RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::{
    ConditionCategory, Money, PricingCondition, PricingSummary, SalesOrderId,
};

/// 重新计算定价命令
#[derive(Debug, Clone)]
pub struct RecalculatePricingCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单ID
    pub order_id: SalesOrderId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 新的定价日期（可选，不提供则使用当前日期）
    pub pricing_date: Option<NaiveDateTime>,
    /// 操作人
    pub updated_by: String,
}

impl Command for RecalculatePricingCommand {}

/// 重新计算定价错误类型
#[derive(Error, Debug)]
pub enum RecalculatePricingError {
    /// 订单未找到
    #[error("订单未找到: {0}")]
    OrderNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 定价服务错误
    #[error("定价服务错误: {0}")]
    PricingService(String),
    /// 领域规则错误
    #[error("领域错误: {0}")]
    Domain(#[from] SalesOrderError),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
}

/// 重新计算定价命令处理器
///
/// 注意：当前实现为模拟定价计算，实际生产环境需要集成
/// 定价引擎服务（如 SAP Pricing 或自定义定价服务）
pub struct RecalculatePricingHandler {
    repository: Arc<dyn SalesOrderRepository>,
}

impl RecalculatePricingHandler {
    /// 创建新的处理器实例
    pub fn new(repository: Arc<dyn SalesOrderRepository>) -> Self {
        Self { repository }
    }

    /// 模拟定价计算
    ///
    /// 实际生产环境应该：
    /// 1. 调用定价引擎服务
    /// 2. 根据客户、物料、数量等确定价格条件
    /// 3. 应用折扣、附加费、税等
    fn simulate_pricing(&self, currency: &str, item_count: usize) -> PricingSummary {
        // 模拟基础价格（每个行项目 1000）
        let base_price = Decimal::from(1000 * item_count as i64);
        // 模拟折扣 5%
        let discount_rate = Decimal::new(5, 2);
        let discount = base_price * discount_rate;
        // 净值
        let net_value = base_price - discount;
        // 税率 13%
        let tax_rate = Decimal::new(13, 2);
        let tax = net_value * tax_rate;
        // 毛值
        let gross_value = net_value + tax;

        let mut pricing = PricingSummary::new(currency);
        pricing.net_value = Money::new(net_value, currency);
        pricing.gross_value = Money::new(gross_value, currency);
        pricing.tax_amount = Money::new(tax, currency);
        pricing.discount_amount = Money::new(discount, currency);

        // 添加定价条件 - 基础价格
        pricing.add_condition(PricingCondition::new_amount(
            10,
            "PR00",
            "基础价格",
            ConditionCategory::Price,
            Money::new(base_price, currency),
        ));

        // 添加定价条件 - 客户折扣
        pricing.add_condition(PricingCondition::new_percentage(
            20,
            "K004",
            "客户折扣",
            ConditionCategory::Discount,
            discount_rate * Decimal::from(100), // 转换为百分比显示
            Money::new(discount, currency),
        ));

        // 添加定价条件 - 增值税
        pricing.add_condition(PricingCondition::new_percentage(
            100,
            "MWST",
            "增值税",
            ConditionCategory::Tax,
            tax_rate * Decimal::from(100), // 转换为百分比显示
            Money::new(tax, currency),
        ));

        pricing
    }
}

#[async_trait]
impl CommandHandler<RecalculatePricingCommand> for RecalculatePricingHandler {
    /// 执行重新计算定价命令
    ///
    /// # 业务规则
    /// - 订单必须存在
    /// - 订单状态必须允许修改
    /// - 如果提供了新的定价日期，会更新订单的定价日期
    async fn handle(&self, command: RecalculatePricingCommand) -> Result<()> {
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

        // 如果提供了新的定价日期，更新它
        if let Some(pricing_date) = command.pricing_date {
            order
                .set_pricing_date(pricing_date, &command.updated_by)
                .map_err(|e| anyhow::anyhow!("设置定价日期失败: {}", e))?;
        }

        // 检查订单类型是否需要定价
        if !order.order_type().requires_pricing() {
            // 免费订单不需要定价
            return Ok(());
        }

        // 执行定价计算
        let pricing = self.simulate_pricing(order.currency_code(), order.item_count());

        // 更新订单定价
        order.set_pricing(pricing);

        // 保存更新
        self.repository
            .update(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        Ok(())
    }
}
