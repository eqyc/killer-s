//! 创建会计凭证命令
//!
//! 本模块实现创建新会计凭证的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Command, CommandHandler};
use rust_decimal::Decimal;
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::{AccountingDocument, DebitCredit, DocumentLineItem};
use crate::domain::repositories::{DocumentRepository, RepositoryError};
use crate::domain::value_objects::{AccountNumber, CompanyCode, FiscalPeriod, Money};

/// 凭证行项目输入
#[derive(Debug, Clone)]
pub struct LineItemInput {
    /// 行号
    pub line_number: i32,
    /// 总账科目编号
    pub gl_account: String,
    /// 金额
    pub amount: Decimal,
    /// 借贷方向
    pub debit_credit: DebitCredit,
    /// 成本中心（可选）
    pub cost_center: Option<String>,
    /// 利润中心（可选）
    pub profit_center: Option<String>,
    /// 税码（可选）
    pub tax_code: Option<String>,
    /// 税额（可选）
    pub tax_amount: Option<Decimal>,
    /// 业务伙伴 ID（可选）
    pub business_partner_id: Option<Uuid>,
    /// 业务伙伴类型（可选，如 CUSTOMER, VENDOR）
    pub business_partner_type: Option<String>,
    /// 行项目文本（可选）
    pub item_text: Option<String>,
}

/// 创建会计凭证命令
///
/// 包含创建新会计凭证所需的所有信息。
#[derive(Debug, Clone)]
pub struct CreateDocumentCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码
    pub company_code: String,
    /// 会计年度
    pub fiscal_year: i32,
    /// 会计期间（1-12）
    pub fiscal_period: u8,
    /// 凭证日期
    pub document_date: NaiveDateTime,
    /// 过账日期
    pub posting_date: NaiveDateTime,
    /// 凭证类型（如 SA-销售凭证, AA-资产凭证）
    pub document_type: String,
    /// 凭证货币
    pub currency: String,
    /// 参考凭证号（可选）
    pub reference: Option<String>,
    /// 表头文本（可选）
    pub header_text: Option<String>,
    /// 凭证行项目
    pub line_items: Vec<LineItemInput>,
    /// 创建人标识
    pub created_by: String,
}

impl Command for CreateDocumentCommand {}

/// 创建会计凭证错误类型
#[derive(Error, Debug)]
pub enum CreateDocumentError {
    /// 公司代码格式无效
    #[error("公司代码格式无效: {0}")]
    InvalidCompanyCode(String),
    /// 会计期间无效
    #[error("会计期间无效: {0}")]
    InvalidFiscalPeriod(String),
    /// 科目编号无效
    #[error("科目编号无效: {0}")]
    InvalidAccountNumber(String),
    /// 凭证行项目为空
    #[error("凭证必须包含至少一个行项目")]
    NoLineItems,
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 创建会计凭证命令处理器
///
/// 负责协调会计凭证的创建流程：
/// 1. 验证输入数据
/// 2. 创建凭证行项目
/// 3. 创建会计凭证聚合根
/// 4. 持久化到仓储
pub struct CreateDocumentHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl CreateDocumentHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 会计凭证仓储
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<CreateDocumentCommand> for CreateDocumentHandler {
    /// 执行创建会计凭证命令
    ///
    /// # 处理流程
    /// 1. 解析并验证公司代码、会计期间
    /// 2. 构建凭证行项目
    /// 3. 创建会计凭证聚合根（草稿状态）
    /// 4. 保存到仓储
    async fn handle(&self, command: CreateDocumentCommand) -> Result<()> {
        // 解析公司代码
        let company_code = CompanyCode::new(&command.company_code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        // 解析会计期间
        let fiscal_period = FiscalPeriod::new(command.fiscal_year, command.fiscal_period as i32)
            .map_err(|e| anyhow::anyhow!("会计期间无效: {}", e))?;

        // 验证至少有一个行项目
        if command.line_items.is_empty() {
            return Err(anyhow::anyhow!("凭证必须包含至少一个行项目"));
        }

        // 构建凭证行项目
        let mut line_items = Vec::new();
        for item_input in command.line_items {
            // 解析科目编号
            let account_number = AccountNumber::new(&item_input.gl_account)
                .map_err(|e| anyhow::anyhow!("科目编号格式无效: {}", e))?;

            // 创建金额对象
            let amount = Money::new(item_input.amount, &command.currency);

            // 创建行项目
            let mut line_item = DocumentLineItem::new(
                item_input.line_number,
                account_number,
                amount,
                item_input.debit_credit,
            );

            // 设置成本中心
            if let Some(cost_center) = item_input.cost_center {
                line_item = line_item.with_cost_center(cost_center);
            }

            // 设置利润中心
            if let Some(profit_center) = item_input.profit_center {
                line_item = line_item.with_profit_center(profit_center);
            }

            // 设置税码
            if let Some(tax_code) = item_input.tax_code {
                if let Some(tax_amount) = item_input.tax_amount {
                    let tax_money = Money::new(tax_amount, &command.currency);
                    line_item = line_item.with_tax_code(tax_code, tax_money);
                }
            }

            // 设置业务伙伴
            if let Some(partner_id) = item_input.business_partner_id {
                if let Some(partner_type) = item_input.business_partner_type {
                    line_item = line_item.with_business_partner(partner_id, partner_type);
                }
            }

            // 设置行项目文本
            if let Some(text) = item_input.item_text {
                line_item = line_item.with_text(text);
            }

            line_items.push(line_item);
        }

        // 创建会计凭证（草稿状态）
        let mut document = AccountingDocument::new(
            &command.tenant_id,
            company_code,
            fiscal_period,
            command.document_date,
            command.posting_date,
            &command.document_type,
            &command.currency,
            line_items,
            &command.created_by,
        )
        .map_err(|e| anyhow::anyhow!("创建会计凭证失败: {}", e))?;

        // 保存到仓储
        self.repository
            .save(&document)
            .await
            .map_err(|e| anyhow::anyhow!("保存会计凭证失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
