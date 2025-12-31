//! 转换报价单为订单命令
//!
//! 本模块实现将报价单转换为销售订单的命令和处理器。

use std::sync::Arc;
use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};

use crate::domain::aggregates::{QuotationId, SalesOrder, SalesOrderType};
use crate::domain::repositories::{
    OrderNumberGenerator, QuotationRepository, SalesOrderRepository,
};

/// 转换报价单为订单命令
#[derive(Debug, Clone)]
pub struct ConvertQuotationToOrderCommand {
    /// 租户ID
    pub tenant_id: String,
    /// 报价单ID
    pub quotation_id: QuotationId,
    /// 订单类型（可选，默认为标准订单）
    pub order_type: Option<SalesOrderType>,
    /// 操作人
    pub converted_by: String,
}

impl Command for ConvertQuotationToOrderCommand {}

/// 转换结果
#[derive(Debug)]
pub struct ConvertQuotationResult {
    /// 创建的销售订单
    pub sales_order: SalesOrder,
    /// 更新后的报价单ID
    pub quotation_id: QuotationId,
}

/// 转换报价单为订单命令处理器
pub struct ConvertQuotationToOrderHandler {
    quotation_repository: Arc<dyn QuotationRepository>,
    order_repository: Arc<dyn SalesOrderRepository>,
    order_number_generator: Arc<dyn OrderNumberGenerator>,
}

impl ConvertQuotationToOrderHandler {
    /// 创建处理器实例
    pub fn new(
        quotation_repository: Arc<dyn QuotationRepository>,
        order_repository: Arc<dyn SalesOrderRepository>,
        order_number_generator: Arc<dyn OrderNumberGenerator>,
    ) -> Self {
        Self {
            quotation_repository,
            order_repository,
            order_number_generator,
        }
    }

    /// 执行转换（返回转换结果）
    pub async fn execute(&self, command: ConvertQuotationToOrderCommand) -> Result<ConvertQuotationResult> {
        // 查找报价单
        let mut quotation = self
            .quotation_repository
            .find_by_id(&command.tenant_id, command.quotation_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("报价单不存在"))?;

        // 生成订单编号
        let order_number = self.order_number_generator.generate(&command.tenant_id).await?;

        // 创建销售订单
        let order_type = command.order_type.unwrap_or(SalesOrderType::Standard);
        let mut order = SalesOrder::new(
            order_number,
            command.tenant_id.clone(),
            order_type,
            quotation.sales_organization().to_string(),
            quotation.distribution_channel().to_string(),
            quotation.division().to_string(),
            quotation.currency_code().to_string(),
            command.converted_by.clone(),
        );

        // 复制合作伙伴信息
        if let Some(sold_to) = quotation.sold_to_party() {
            order.set_sold_to_party(sold_to.clone(), &command.converted_by)?;
        }
        if let Some(ship_to) = quotation.ship_to_party() {
            order.set_ship_to_party(ship_to.clone(), &command.converted_by)?;
        }

        // 复制客户参考号
        if let Some(customer_ref) = quotation.customer_reference() {
            order.set_customer_reference(customer_ref.to_string(), &command.converted_by)?;
        }

        // 复制行项目
        for quotation_item in quotation.items() {
            order.add_item(
                quotation_item.material_id,
                quotation_item.material_number.clone(),
                quotation_item.material_description.clone(),
                quotation_item.quantity.clone(),
                "", // plant 暂时为空
                &command.converted_by,
            )?;
        }

        // 保存订单
        self.order_repository.save(&order).await?;

        // 更新报价单状态
        quotation.convert_to_order(order.id().as_uuid(), &command.converted_by)
            .map_err(|e| anyhow::anyhow!(e))?;
        self.quotation_repository.update(&quotation).await?;

        Ok(ConvertQuotationResult {
            sales_order: order,
            quotation_id: quotation.id(),
        })
    }
}

#[async_trait]
impl CommandHandler<ConvertQuotationToOrderCommand> for ConvertQuotationToOrderHandler {
    async fn handle(&self, command: ConvertQuotationToOrderCommand) -> Result<()> {
        self.execute(command).await?;
        Ok(())
    }
}
