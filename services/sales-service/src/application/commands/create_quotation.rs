//! 创建报价单命令
//!
//! 本模块实现报价单创建的命令和处理器。

use std::sync::Arc;
use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Command, CommandHandler};
use uuid::Uuid;

use crate::domain::aggregates::{Quotation, QuotationItem};
use crate::domain::repositories::{QuotationNumberGenerator, QuotationRepository};
use crate::domain::value_objects::Quantity;

/// 创建报价单命令
#[derive(Debug, Clone)]
pub struct CreateQuotationCommand {
    /// 租户ID
    pub tenant_id: String,
    /// 销售组织
    pub sales_organization: String,
    /// 分销渠道
    pub distribution_channel: String,
    /// 产品组
    pub division: String,
    /// 货币代码
    pub currency_code: String,
    /// 有效期开始
    pub valid_from: NaiveDateTime,
    /// 有效期结束
    pub valid_to: NaiveDateTime,
    /// 售达方ID
    pub sold_to_party_id: Option<Uuid>,
    /// 售达方名称
    pub sold_to_party_name: Option<String>,
    /// 送达方ID
    pub ship_to_party_id: Option<Uuid>,
    /// 送达方名称
    pub ship_to_party_name: Option<String>,
    /// 客户参考号
    pub customer_reference: Option<String>,
    /// 关联询价单ID
    pub inquiry_id: Option<String>,
    /// 行项目
    pub items: Vec<CreateQuotationItemInput>,
    /// 创建人
    pub created_by: String,
}

/// 创建报价单行项目输入
#[derive(Debug, Clone)]
pub struct CreateQuotationItemInput {
    /// 物料ID
    pub material_id: Uuid,
    /// 物料编号
    pub material_number: String,
    /// 物料描述
    pub material_description: String,
    /// 数量
    pub quantity: Quantity,
    /// 交货日期
    pub delivery_date: Option<NaiveDateTime>,
}

impl Command for CreateQuotationCommand {}

/// 创建报价单命令处理器
pub struct CreateQuotationHandler {
    repository: Arc<dyn QuotationRepository>,
    number_generator: Arc<dyn QuotationNumberGenerator>,
}

impl CreateQuotationHandler {
    /// 创建处理器实例
    pub fn new(
        repository: Arc<dyn QuotationRepository>,
        number_generator: Arc<dyn QuotationNumberGenerator>,
    ) -> Self {
        Self {
            repository,
            number_generator,
        }
    }

    /// 执行创建报价单（返回创建的报价单）
    pub async fn execute(&self, command: CreateQuotationCommand) -> Result<Quotation> {
        // 生成报价单编号
        let quotation_number = self.number_generator.generate(&command.tenant_id).await?;

        // 创建报价单
        let mut quotation = Quotation::new(
            quotation_number,
            command.tenant_id,
            command.sales_organization,
            command.distribution_channel,
            command.division,
            command.currency_code.clone(),
            command.valid_from,
            command.valid_to,
            command.created_by.clone(),
        );

        // 设置合作伙伴
        if let (Some(id), Some(name)) = (command.sold_to_party_id, command.sold_to_party_name) {
            quotation.set_sold_to_party(id, name, &command.created_by);
        }
        if let (Some(id), Some(name)) = (command.ship_to_party_id, command.ship_to_party_name) {
            quotation.set_ship_to_party(id, name, &command.created_by);
        }

        // 设置可选字段
        if let Some(ref customer_ref) = command.customer_reference {
            quotation.set_customer_reference(customer_ref.clone(), &command.created_by);
        }
        if let Some(ref inquiry_id) = command.inquiry_id {
            quotation.set_inquiry_id(inquiry_id.clone(), &command.created_by);
        }

        // 添加行项目
        for (idx, item_input) in command.items.into_iter().enumerate() {
            let mut item = QuotationItem::new(
                (idx + 1) as i32 * 10, // 行项目号：10, 20, 30...
                item_input.material_id,
                item_input.material_number,
                item_input.material_description,
                item_input.quantity,
                &command.currency_code,
            );
            if let Some(date) = item_input.delivery_date {
                item = item.with_delivery_date(date);
            }
            quotation.add_item(item, &command.created_by);
        }

        // 保存报价单
        self.repository.save(&quotation).await?;

        Ok(quotation)
    }
}

#[async_trait]
impl CommandHandler<CreateQuotationCommand> for CreateQuotationHandler {
    async fn handle(&self, command: CreateQuotationCommand) -> Result<()> {
        self.execute(command).await?;
        Ok(())
    }
}
