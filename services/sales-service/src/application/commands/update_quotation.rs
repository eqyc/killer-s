//! 更新报价单命令
//!
//! 本模块实现报价单更新的命令和处理器。
//! 支持部分更新，使用 FieldMask 指定要更新的字段。
use std::sync::Arc;
use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Command, CommandHandler};
use uuid::Uuid;

use crate::domain::aggregates::{Quotation, QuotationId};
use crate::domain::repositories::QuotationRepository;

/// 更新报价单命令
#[derive(Debug, Clone)]
pub struct UpdateQuotationCommand {
    /// 租户ID
    pub tenant_id: String,
    /// 报价单ID
    pub quotation_id: QuotationId,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
    /// 要更新的字段列表
    pub update_fields: Vec<String>,
    /// 更新数据
    pub update_data: UpdateQuotationData,
    /// 更新人
    pub updated_by: String,
}

impl Command for UpdateQuotationCommand {}

/// 报价单更新数据
#[derive(Debug, Clone, Default)]
pub struct UpdateQuotationData {
    /// 有效期开始
    pub valid_from: Option<NaiveDateTime>,
    /// 有效期结束
    pub valid_to: Option<NaiveDateTime>,
    /// 客户参考号
    pub customer_reference: Option<String>,
    /// 售达方ID
    pub sold_to_party_id: Option<Uuid>,
    /// 售达方名称
    pub sold_to_party_name: Option<String>,
    /// 送达方ID
    pub ship_to_party_id: Option<Uuid>,
    /// 送达方名称
    pub ship_to_party_name: Option<String>,
}

/// 更新报价单命令处理器
pub struct UpdateQuotationHandler {
    repository: Arc<dyn QuotationRepository>,
}

impl UpdateQuotationHandler {
    /// 创建处理器实例
    pub fn new(repository: Arc<dyn QuotationRepository>) -> Self {
        Self { repository }
    }

    /// 执行更新（返回更新后的报价单）
    pub async fn execute(&self, command: UpdateQuotationCommand) -> Result<Quotation> {
        // 查找报价单
        let mut quotation = self
            .repository
            .find_by_id(&command.tenant_id, command.quotation_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("报价单不存在"))?;

        // 检查版本号
        if quotation.version() != command.expected_version {
            return Err(anyhow::anyhow!(
                "版本冲突: 期望 {}, 实际 {}",
                command.expected_version,
                quotation.version()
            ));
        }

        // 根据 update_fields 更新字段
        let data = &command.update_data;
        let should_update_all = command.update_fields.is_empty();

        if should_update_all || command.update_fields.iter().any(|f| f.contains("valid_from")) {
            if let Some(valid_from) = data.valid_from {
                quotation.update_validity(valid_from, quotation.valid_to(), &command.updated_by)
                    .map_err(|e| anyhow::anyhow!(e))?;
            }
        }

        if should_update_all || command.update_fields.iter().any(|f| f.contains("valid_to")) {
            if let Some(valid_to) = data.valid_to {
                quotation.update_validity(quotation.valid_from(), valid_to, &command.updated_by)
                    .map_err(|e| anyhow::anyhow!(e))?;
            }
        }

        if should_update_all || command.update_fields.iter().any(|f| f.contains("customer_reference")) {
            if let Some(ref customer_ref) = data.customer_reference {
                quotation.set_customer_reference(customer_ref.clone(), &command.updated_by);
            }
        }

        if should_update_all || command.update_fields.iter().any(|f| f.contains("sold_to_party")) {
            if let (Some(id), Some(name)) = (data.sold_to_party_id, data.sold_to_party_name.as_ref()) {
                quotation.set_sold_to_party(id, name.clone(), &command.updated_by);
            }
        }

        if should_update_all || command.update_fields.iter().any(|f| f.contains("ship_to_party")) {
            if let (Some(id), Some(name)) = (data.ship_to_party_id, data.ship_to_party_name.as_ref()) {
                quotation.set_ship_to_party(id, name.clone(), &command.updated_by);
            }
        }

        // 保存更新
        self.repository.update(&quotation).await?;

        Ok(quotation)
    }
}

#[async_trait]
impl CommandHandler<UpdateQuotationCommand> for UpdateQuotationHandler {
    async fn handle(&self, command: UpdateQuotationCommand) -> Result<()> {
        self.execute(command).await?;
        Ok(())
    }
}
