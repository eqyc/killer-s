//! 业务伙伴银行账户管理命令
//!
//! 本模块实现银行账户添加和移除的命令。
//! 支持国内账户和国际账户（IBAN/SWIFT）。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use uuid::Uuid;

use crate::domain::repositories::BusinessPartnerRepository;
use crate::domain::value_objects::{BankAccount, BusinessPartnerId};

/// 添加银行账户命令
///
/// 为业务伙伴添加新的银行账户。
#[derive(Debug, Clone)]
pub struct AddBusinessPartnerBankAccountCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 要添加的银行账户
    pub bank_account: BankAccount,
    /// 操作人标识
    pub added_by: String,
}

impl Command for AddBusinessPartnerBankAccountCommand {}

/// 添加银行账户命令处理器
pub struct AddBusinessPartnerBankAccountHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl AddBusinessPartnerBankAccountHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<AddBusinessPartnerBankAccountCommand> for AddBusinessPartnerBankAccountHandler {
    /// 执行添加银行账户命令
    async fn handle(&self, command: AddBusinessPartnerBankAccountCommand) -> Result<()> {
        // 加载业务伙伴
        let mut bp = self
            .repository
            .find_by_id(&command.tenant_id, command.business_partner_id)
            .await?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "业务伙伴未找到: {}",
                    command.business_partner_id
                )
            })?;

        // 添加银行账户
        bp.add_bank_account(command.bank_account, &command.added_by)?;

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}

/// 移除银行账户命令
///
/// 从业务伙伴中移除指定银行账户。
#[derive(Debug, Clone)]
pub struct RemoveBusinessPartnerBankAccountCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 要移除的银行账户 ID
    pub bank_account_id: Uuid,
    /// 操作人标识
    pub removed_by: String,
}

impl Command for RemoveBusinessPartnerBankAccountCommand {}

/// 移除银行账户命令处理器
pub struct RemoveBusinessPartnerBankAccountHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl RemoveBusinessPartnerBankAccountHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<RemoveBusinessPartnerBankAccountCommand>
    for RemoveBusinessPartnerBankAccountHandler
{
    /// 执行移除银行账户命令
    async fn handle(&self, command: RemoveBusinessPartnerBankAccountCommand) -> Result<()> {
        // 加载业务伙伴
        let mut bp = self
            .repository
            .find_by_id(&command.tenant_id, command.business_partner_id)
            .await?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "业务伙伴未找到: {}",
                    command.business_partner_id
                )
            })?;

        // 移除银行账户
        bp.remove_bank_account(command.bank_account_id, &command.removed_by)?;

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}
