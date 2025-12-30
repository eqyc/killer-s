//! 创建业务伙伴命令
//!
//! 本模块实现创建新业务伙伴的命令和处理器。
//! 支持创建组织类型和个人类型的业务伙伴。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::{BusinessPartner, BusinessPartnerCategory, OrganizationData, PersonData};
use crate::domain::entities::{CustomerRoleData, RoleType, VendorRoleData};
use crate::domain::repositories::{BpNumberGenerator, BusinessPartnerRepository, RepositoryError};
use crate::domain::value_objects::{Address, BusinessPartnerId, ContactInfo};

/// 创建业务伙伴命令
///
/// 包含创建新业务伙伴所需的所有信息。
/// 根据 `category` 字段决定创建组织还是个人类型。
#[derive(Debug, Clone)]
pub struct CreateBusinessPartnerCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴类别（组织/个人）
    pub category: BusinessPartnerCategory,
    /// 组织数据（仅当 category 为 Organization 时必填）
    pub organization: Option<OrganizationData>,
    /// 个人数据（仅当 category 为 Person 时必填）
    pub person: Option<PersonData>,
    /// 初始角色列表
    pub initial_roles: Vec<RoleType>,
    /// 初始地址列表
    pub addresses: Vec<Address>,
    /// 初始联系方式列表
    pub contacts: Vec<ContactInfo>,
    /// 行业代码
    pub industry_code: Option<String>,
    /// 创建人标识
    pub created_by: String,
}

impl Command for CreateBusinessPartnerCommand {}

/// 创建业务伙伴的返回结果
#[derive(Debug, Clone)]
pub struct CreateBusinessPartnerResult {
    /// 新创建的业务伙伴 ID
    pub id: BusinessPartnerId,
    /// 新生成的业务伙伴编号
    pub bp_number: String,
}

/// 创建业务伙伴错误类型
#[derive(Error, Debug)]
pub enum CreateBusinessPartnerError {
    /// 组织类别缺少组织数据
    #[error("组织类别需要组织数据")]
    OrganizationDataRequired,
    /// 个人类别缺少个人数据
    #[error("个人类别需要个人数据")]
    PersonDataRequired,
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 创建业务伙伴命令处理器
///
/// 负责协调业务伙伴的创建流程：
/// 1. 生成唯一的 BP 编号
/// 2. 创建业务伙伴聚合根
/// 3. 添加初始角色、地址、联系方式
/// 4. 持久化到仓储
pub struct CreateBusinessPartnerHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
    /// BP 编号生成器
    bp_number_generator: Arc<dyn BpNumberGenerator>,
}

impl CreateBusinessPartnerHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 业务伙伴仓储
    /// * `bp_number_generator` - BP 编号生成器
    pub fn new(
        repository: Arc<dyn BusinessPartnerRepository>,
        bp_number_generator: Arc<dyn BpNumberGenerator>,
    ) -> Self {
        Self {
            repository,
            bp_number_generator,
        }
    }
}

#[async_trait]
impl CommandHandler<CreateBusinessPartnerCommand> for CreateBusinessPartnerHandler {
    /// 执行创建业务伙伴命令
    ///
    /// # 处理流程
    /// 1. 生成唯一的 BP 编号
    /// 2. 根据类别创建业务伙伴（组织/个人）
    /// 3. 添加初始角色
    /// 4. 添加初始地址和联系方式
    /// 5. 设置行业信息
    /// 6. 保存到仓储
    async fn handle(&self, command: CreateBusinessPartnerCommand) -> Result<()> {
        // 生成 BP 编号
        let bp_number = self.bp_number_generator.generate(&command.tenant_id).await?;

        // 根据类别创建业务伙伴
        let mut bp = match command.category {
            BusinessPartnerCategory::Organization => {
                let org_data = command
                    .organization
                    .ok_or_else(|| anyhow::anyhow!("组织类别需要组织数据"))?;
                BusinessPartner::new_organization(
                    bp_number,
                    &command.tenant_id,
                    org_data,
                    &command.created_by,
                )
            }
            BusinessPartnerCategory::Person => {
                let person_data = command
                    .person
                    .ok_or_else(|| anyhow::anyhow!("个人类别需要个人数据"))?;
                BusinessPartner::new_person(
                    bp_number,
                    &command.tenant_id,
                    person_data,
                    &command.created_by,
                )
            }
        };

        // 添加初始角色
        for role_type in command.initial_roles {
            match role_type {
                RoleType::Customer => {
                    bp.add_customer_role(CustomerRoleData::new(), &command.created_by)?;
                }
                RoleType::Vendor => {
                    bp.add_vendor_role(VendorRoleData::new(), &command.created_by)?;
                }
                _ => {
                    // 其他角色类型暂不支持
                }
            }
        }

        // 添加初始地址
        for address in command.addresses {
            bp.add_address(address, &command.created_by)?;
        }

        // 添加初始联系方式
        for contact in command.contacts {
            bp.add_contact(contact, &command.created_by)?;
        }

        // 设置行业信息
        if let Some(code) = command.industry_code {
            bp.set_industry(code, None, &command.created_by)?;
        }

        // 保存到仓储
        self.repository.save(&bp).await?;

        // TODO: 通过事件发布器发布领域事件
        // let events = bp.take_uncommitted_events();
        // self.event_publisher.publish_all(events).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
