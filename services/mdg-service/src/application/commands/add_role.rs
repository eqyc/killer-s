//! 业务伙伴角色管理命令
//!
//! 本模块实现角色添加和移除的命令。
//! 支持的角色类型：客户、供应商、员工等。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};

use crate::domain::entities::{CustomerRoleData, EmployeeRoleData, RoleType, VendorRoleData};
use crate::domain::repositories::BusinessPartnerRepository;
use crate::domain::value_objects::BusinessPartnerId;

/// 添加角色命令
///
/// 为业务伙伴添加新角色（客户、供应商、员工等）。
/// 同一角色类型不能重复添加。
#[derive(Debug, Clone)]
pub struct AddBusinessPartnerRoleCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 要添加的角色类型
    pub role_type: RoleType,
    /// 客户角色数据（仅当 role_type 为 Customer 时使用）
    pub customer_data: Option<CustomerRoleData>,
    /// 供应商角色数据（仅当 role_type 为 Vendor 时使用）
    pub vendor_data: Option<VendorRoleData>,
    /// 员工角色数据（仅当 role_type 为 Employee 时使用）
    pub employee_data: Option<EmployeeRoleData>,
    /// 操作人标识
    pub added_by: String,
}

impl Command for AddBusinessPartnerRoleCommand {}

/// 添加角色命令处理器
pub struct AddBusinessPartnerRoleHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl AddBusinessPartnerRoleHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<AddBusinessPartnerRoleCommand> for AddBusinessPartnerRoleHandler {
    /// 执行添加角色命令
    async fn handle(&self, command: AddBusinessPartnerRoleCommand) -> Result<()> {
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

        // 根据角色类型添加对应角色
        match command.role_type {
            RoleType::Customer => {
                let data = command.customer_data.unwrap_or_default();
                bp.add_customer_role(data, &command.added_by)?;
            }
            RoleType::Vendor => {
                let data = command.vendor_data.unwrap_or_default();
                bp.add_vendor_role(data, &command.added_by)?;
            }
            RoleType::Employee => {
                let data = command.employee_data.unwrap_or_default();
                bp.add_employee_role(data, &command.added_by)?;
            }
            RoleType::ContactPerson | RoleType::Prospect => {
                // 联系人和潜在客户角色暂不支持
                return Err(anyhow::anyhow!(
                    "角色类型 {:?} 暂不支持",
                    command.role_type
                ));
            }
        }

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}

/// 移除角色命令
///
/// 从业务伙伴中移除指定角色。
#[derive(Debug, Clone)]
pub struct RemoveBusinessPartnerRoleCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 要移除的角色 ID
    pub role_id: uuid::Uuid,
    /// 操作人标识
    pub removed_by: String,
}

impl Command for RemoveBusinessPartnerRoleCommand {}

/// 移除角色命令处理器
pub struct RemoveBusinessPartnerRoleHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl RemoveBusinessPartnerRoleHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<RemoveBusinessPartnerRoleCommand> for RemoveBusinessPartnerRoleHandler {
    /// 执行移除角色命令
    async fn handle(&self, command: RemoveBusinessPartnerRoleCommand) -> Result<()> {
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

        // 移除角色
        bp.remove_role(command.role_id, &command.removed_by)?;

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}
