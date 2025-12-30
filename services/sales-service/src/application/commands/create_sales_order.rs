//! 创建销售订单命令
//!
//! 本模块实现创建新销售订单的命令和处理器。
//! 支持创建各种类型的销售订单（标准订单、紧急订单、退货订单等）。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Command, CommandHandler};
use rust_decimal::Decimal;
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::{SalesOrder, SalesOrderType};
use crate::domain::repositories::{OrderNumberGenerator, RepositoryError, SalesOrderRepository};
use crate::domain::value_objects::{
    Incoterms, IncotermsCode, OrderPartner, PartnerFunction, Quantity, SalesOrderId,
};

/// 创建销售订单命令
///
/// 包含创建新销售订单所需的所有信息。
#[derive(Debug, Clone)]
pub struct CreateSalesOrderCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 订单类型
    pub order_type: SalesOrderType,
    /// 销售组织
    pub sales_organization: String,
    /// 分销渠道
    pub distribution_channel: String,
    /// 产品组
    pub division: String,
    /// 货币代码
    pub currency_code: String,
    /// 售达方信息
    pub sold_to_party: Option<PartnerInput>,
    /// 送达方信息（可选，默认使用售达方）
    pub ship_to_party: Option<PartnerInput>,
    /// 请求交货日期
    pub requested_delivery_date: Option<NaiveDateTime>,
    /// 付款条件
    pub payment_terms: Option<String>,
    /// 国际贸易条款
    pub incoterms: Option<IncotermsInput>,
    /// 客户参考号
    pub customer_reference: Option<String>,
    /// 初始行项目
    pub items: Vec<ItemInput>,
    /// 备注
    pub notes: Option<String>,
    /// 创建人标识
    pub created_by: String,
}

/// 合作伙伴输入
#[derive(Debug, Clone)]
pub struct PartnerInput {
    /// 业务伙伴ID
    pub business_partner_id: Uuid,
    /// BP 编号
    pub bp_number: String,
    /// 名称
    pub name: String,
}

/// 国际贸易条款输入
#[derive(Debug, Clone)]
pub struct IncotermsInput {
    /// 条款代码（如 FOB、CIF）
    pub code: String,
    /// 地点
    pub location: String,
}

/// 行项目输入
#[derive(Debug, Clone)]
pub struct ItemInput {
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
}

impl Command for CreateSalesOrderCommand {}

/// 创建销售订单的返回结果
#[derive(Debug, Clone)]
pub struct CreateSalesOrderResult {
    /// 新创建的订单 ID
    pub id: SalesOrderId,
    /// 新生成的订单编号
    pub order_number: String,
}

/// 创建销售订单错误类型
#[derive(Error, Debug)]
pub enum CreateSalesOrderError {
    /// 缺少售达方
    #[error("创建订单需要售达方信息")]
    SoldToPartyRequired,
    /// 缺少行项目
    #[error("订单必须至少包含一个行项目")]
    ItemsRequired,
    /// 无效的国际贸易条款
    #[error("无效的国际贸易条款代码: {0}")]
    InvalidIncoterms(String),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 创建销售订单命令处理器
///
/// 负责协调销售订单的创建流程：
/// 1. 生成唯一的订单编号
/// 2. 创建销售订单聚合根
/// 3. 设置合作伙伴
/// 4. 添加行项目
/// 5. 持久化到仓储
pub struct CreateSalesOrderHandler {
    /// 销售订单仓储
    repository: Arc<dyn SalesOrderRepository>,
    /// 订单编号生成器
    order_number_generator: Arc<dyn OrderNumberGenerator>,
}

impl CreateSalesOrderHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 销售订单仓储
    /// * `order_number_generator` - 订单编号生成器
    pub fn new(
        repository: Arc<dyn SalesOrderRepository>,
        order_number_generator: Arc<dyn OrderNumberGenerator>,
    ) -> Self {
        Self {
            repository,
            order_number_generator,
        }
    }
}

#[async_trait]
impl CommandHandler<CreateSalesOrderCommand> for CreateSalesOrderHandler {
    /// 执行创建销售订单命令
    ///
    /// # 处理流程
    /// 1. 生成唯一的订单编号
    /// 2. 创建销售订单聚合根
    /// 3. 设置售达方和送达方
    /// 4. 设置可选属性（交货日期、付款条件、贸易条款）
    /// 5. 添加行项目
    /// 6. 保存到仓储
    async fn handle(&self, command: CreateSalesOrderCommand) -> Result<()> {
        // 生成订单编号
        let order_number = self
            .order_number_generator
            .generate(&command.tenant_id)
            .await
            .map_err(|e| anyhow::anyhow!("生成订单编号失败: {}", e))?;

        // 创建销售订单
        let mut order = SalesOrder::new(
            order_number,
            &command.tenant_id,
            command.order_type,
            &command.sales_organization,
            &command.distribution_channel,
            &command.division,
            &command.currency_code,
            &command.created_by,
        );

        // 设置售达方
        if let Some(sold_to) = command.sold_to_party {
            let partner = OrderPartner::new(
                PartnerFunction::SoldTo,
                sold_to.business_partner_id,
                &sold_to.bp_number,
                &sold_to.name,
            );
            order
                .set_sold_to_party(partner, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置售达方失败: {}", e))?;
        }

        // 设置送达方（如果提供）
        if let Some(ship_to) = command.ship_to_party {
            let partner = OrderPartner::new(
                PartnerFunction::ShipTo,
                ship_to.business_partner_id,
                &ship_to.bp_number,
                &ship_to.name,
            );
            order
                .set_ship_to_party(partner, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置送达方失败: {}", e))?;
        }

        // 设置请求交货日期
        if let Some(date) = command.requested_delivery_date {
            order
                .set_requested_delivery_date(date, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置交货日期失败: {}", e))?;
        }

        // 设置付款条件
        if let Some(terms) = command.payment_terms {
            order
                .set_payment_terms(&terms, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置付款条件失败: {}", e))?;
        }

        // 设置国际贸易条款
        if let Some(inco) = command.incoterms {
            let code = IncotermsCode::from_str(&inco.code)
                .ok_or_else(|| anyhow::anyhow!("无效的国际贸易条款代码: {}", inco.code))?;
            let incoterms = Incoterms::new(code, &inco.location);
            order
                .set_incoterms(incoterms, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置贸易条款失败: {}", e))?;
        }

        // 设置客户参考号
        if let Some(ref_no) = command.customer_reference {
            order
                .set_customer_reference(&ref_no, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置客户参考号失败: {}", e))?;
        }

        // 设置备注
        if let Some(notes) = command.notes {
            order
                .set_notes(&notes, &command.created_by)
                .map_err(|e| anyhow::anyhow!("设置备注失败: {}", e))?;
        }

        // 添加行项目
        for item in command.items {
            let quantity = Quantity::new(item.quantity, &item.unit);
            order
                .add_item(
                    item.material_id,
                    &item.material_number,
                    &item.material_description,
                    quantity,
                    &item.plant,
                    &command.created_by,
                )
                .map_err(|e| anyhow::anyhow!("添加行项目失败: {}", e))?;
        }

        // 保存到仓储
        self.repository
            .save(&order)
            .await
            .map_err(|e| anyhow::anyhow!("保存订单失败: {}", e))?;

        // TODO: 通过事件发布器发布领域事件
        // let events = order.take_uncommitted_events();
        // self.event_publisher.publish_all(events).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
