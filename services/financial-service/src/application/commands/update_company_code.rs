//! 更新公司代码命令
//!
//! 本模块实现更新公司代码的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::repositories::{CompanyCodeRepository, RepositoryError};
use crate::domain::value_objects::AccountId;

/// 更新公司代码命令
///
/// 包含更新公司代码所需的信息。
#[derive(Debug, Clone)]
pub struct UpdateCompanyCodeCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码 ID
    pub company_id: AccountId,
    /// 公司名称（可选）
    pub name: Option<String>,
    /// 科目表代码（可选）
    pub chart_of_accounts_code: Option<String>,
    /// 会计年度变式代码（可选）
    pub fiscal_year_variant: Option<String>,
    /// 字段状态变式（可选）
    pub field_status_variant: Option<String>,
    /// 过账期间变式（可选）
    pub posting_period_variant: Option<String>,
    /// 街道地址（可选）
    pub street: Option<String>,
    /// 城市（可选）
    pub city: Option<String>,
    /// 邮政编码（可选）
    pub postal_code: Option<String>,
    /// 州/省（可选）
    pub region: Option<String>,
    /// 更新人标识
    pub updated_by: String,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
}

impl Command for UpdateCompanyCodeCommand {}

/// 更新公司代码错误类型
#[derive(Error, Debug)]
pub enum UpdateCompanyCodeError {
    /// 公司代码未找到
    #[error("公司代码未找到: {0}")]
    CompanyCodeNotFound(String),
    /// 版本冲突
    #[error("版本冲突")]
    VersionConflict,
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 更新公司代码命令处理器
///
/// 负责协调公司代码的更新流程：
/// 1. 查询现有公司代码
/// 2. 验证版本号
/// 3. 更新公司代码属性
/// 4. 持久化到仓储
pub struct UpdateCompanyCodeHandler {
    /// 公司代码仓储
    repository: Arc<dyn CompanyCodeRepository>,
}

impl UpdateCompanyCodeHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 公司代码仓储
    pub fn new(repository: Arc<dyn CompanyCodeRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<UpdateCompanyCodeCommand> for UpdateCompanyCodeHandler {
    /// 执行更新公司代码命令
    ///
    /// # 处理流程
    /// 1. 根据 ID 查询公司代码
    /// 2. 检查版本号
    /// 3. 更新各项属性
    /// 4. 保存到仓储
    async fn handle(&self, command: UpdateCompanyCodeCommand) -> Result<()> {
        // 查询公司代码
        let mut company = self
            .repository
            .find_by_id(&command.tenant_id, command.company_id)
            .await
            .map_err(|e| anyhow::anyhow!("查询公司代码失败: {}", e))?
            .ok_or_else(|| anyhow::anyhow!("公司代码不存在"))?;

        // 检查版本号（乐观锁）
        company
            .check_version(command.expected_version)
            .map_err(|e| anyhow::anyhow!("版本冲突: {}", e))?;

        // 更新公司名称
        if let Some(name) = command.name {
            company
                .update_name(name, &command.updated_by)
                .map_err(|e| anyhow::anyhow!("更新公司名称失败: {}", e))?;
        }

        // 分配科目表
        if let Some(chart_code) = command.chart_of_accounts_code {
            company.assign_chart_of_accounts(chart_code, &command.updated_by);
        }

        // 分配会计年度变式
        if let Some(variant) = command.fiscal_year_variant {
            company.assign_fiscal_year_variant(variant, &command.updated_by);
        }

        // 设置字段状态变式
        if let Some(variant) = command.field_status_variant {
            company.set_field_status_variant(variant, &command.updated_by);
        }

        // 设置过账期间变式
        if let Some(variant) = command.posting_period_variant {
            company.set_posting_period_variant(variant, &command.updated_by);
        }

        // 更新地址信息（如果提供任何地址字段）
        if command.street.is_some()
            || command.city.is_some()
            || command.postal_code.is_some()
            || command.region.is_some()
        {
            company.set_address(
                command.street,
                command.city,
                command.postal_code,
                command.region,
                &command.updated_by,
            );
        }

        // 保存到仓储
        self.repository
            .update(&company)
            .await
            .map_err(|e| anyhow::anyhow!("更新公司代码失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
