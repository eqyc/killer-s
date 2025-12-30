//! 业务伙伴地址管理命令
//!
//! 本模块实现地址添加和移除的命令。
//! 支持的地址类型：账单地址、收货地址、注册地址、通讯地址。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use uuid::Uuid;

use crate::domain::repositories::BusinessPartnerRepository;
use crate::domain::value_objects::{Address, BusinessPartnerId};

/// 添加地址命令
///
/// 为业务伙伴添加新地址。
#[derive(Debug, Clone)]
pub struct AddBusinessPartnerAddressCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 要添加的地址
    pub address: Address,
    /// 操作人标识
    pub added_by: String,
}

impl Command for AddBusinessPartnerAddressCommand {}

/// 添加地址命令处理器
pub struct AddBusinessPartnerAddressHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl AddBusinessPartnerAddressHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<AddBusinessPartnerAddressCommand> for AddBusinessPartnerAddressHandler {
    /// 执行添加地址命令
    async fn handle(&self, command: AddBusinessPartnerAddressCommand) -> Result<()> {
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

        // 添加地址
        bp.add_address(command.address, &command.added_by)?;

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}

/// 移除地址命令
///
/// 从业务伙伴中移除指定地址。
#[derive(Debug, Clone)]
pub struct RemoveBusinessPartnerAddressCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 要移除的地址 ID
    pub address_id: Uuid,
    /// 操作人标识
    pub removed_by: String,
}

impl Command for RemoveBusinessPartnerAddressCommand {}

/// 移除地址命令处理器
pub struct RemoveBusinessPartnerAddressHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl RemoveBusinessPartnerAddressHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<RemoveBusinessPartnerAddressCommand> for RemoveBusinessPartnerAddressHandler {
    /// 执行移除地址命令
    async fn handle(&self, command: RemoveBusinessPartnerAddressCommand) -> Result<()> {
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

        // 移除地址
        bp.remove_address(command.address_id, &command.removed_by)?;

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}
