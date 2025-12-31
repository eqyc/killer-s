//! 创建公司代码命令
//!
//! 本模块实现创建新公司代码的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::CompanyCode;
use crate::domain::repositories::{CompanyCodeRepository, RepositoryError};
use crate::domain::value_objects::CompanyCode as CompanyCodeValue;

/// 创建公司代码命令
///
/// 包含创建新公司代码所需的所有信息。
#[derive(Debug, Clone)]
pub struct CreateCompanyCodeCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码
    pub code: String,
    /// 公司名称
    pub name: String,
    /// 国家代码
    pub country: String,
    /// 本位币
    pub currency: String,
    /// 语言代码
    pub language: String,
    /// 科目表代码（可选）
    pub chart_of_accounts_code: Option<String>,
    /// 会计年度变式代码（可选）
    pub fiscal_year_variant: Option<String>,
    /// 街道地址（可选）
    pub street: Option<String>,
    /// 城市（可选）
    pub city: Option<String>,
    /// 邮政编码（可选）
    pub postal_code: Option<String>,
    /// 州/省（可选）
    pub region: Option<String>,
    /// 创建人标识
    pub created_by: String,
}

impl Command for CreateCompanyCodeCommand {}

/// 创建公司代码错误类型
#[derive(Error, Debug)]
pub enum CreateCompanyCodeError {
    /// 公司代码已存在
    #[error("公司代码已存在: {0}")]
    CodeAlreadyExists(String),
    /// 公司代码格式无效
    #[error("公司代码格式无效: {0}")]
    InvalidCode(String),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 创建公司代码命令处理器
///
/// 负责协调公司代码的创建流程：
/// 1. 验证公司代码是否已存在
/// 2. 创建公司代码聚合根
/// 3. 设置可选属性
/// 4. 持久化到仓储
pub struct CreateCompanyCodeHandler {
    /// 公司代码仓储
    repository: Arc<dyn CompanyCodeRepository>,
}

impl CreateCompanyCodeHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 公司代码仓储
    pub fn new(repository: Arc<dyn CompanyCodeRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<CreateCompanyCodeCommand> for CreateCompanyCodeHandler {
    /// 执行创建公司代码命令
    ///
    /// # 处理流程
    /// 1. 解析并验证公司代码
    /// 2. 检查公司代码是否已存在
    /// 3. 创建公司代码聚合根
    /// 4. 设置可选属性（科目表、地址等）
    /// 5. 保存到仓储
    async fn handle(&self, command: CreateCompanyCodeCommand) -> Result<()> {
        // 检查公司代码是否已存在
        let exists = self
            .repository
            .exists_by_code(&command.tenant_id, &command.code)
            .await
            .map_err(|e| anyhow::anyhow!("检查公司代码失败: {}", e))?;

        if exists {
            return Err(anyhow::anyhow!("公司代码已存在: {}", command.code));
        }

        // 解析公司代码
        let code_value = CompanyCodeValue::new(&command.code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        // 创建公司代码
        let mut company = CompanyCode::new(
            &command.tenant_id,
            code_value,
            &command.name,
            &command.country,
            &command.currency,
            &command.language,
            &command.created_by,
        )
        .map_err(|e| anyhow::anyhow!("创建公司代码失败: {}", e))?;

        // 分配科目表（如果提供）
        if let Some(chart_code) = command.chart_of_accounts_code {
            company.assign_chart_of_accounts(chart_code, &command.created_by);
        }

        // 分配会计年度变式（如果提供）
        if let Some(variant) = command.fiscal_year_variant {
            company.assign_fiscal_year_variant(variant, &command.created_by);
        }

        // 设置地址信息（如果提供）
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
                &command.created_by,
            );
        }

        // 保存到仓储
        self.repository
            .save(&company)
            .await
            .map_err(|e| anyhow::anyhow!("保存公司代码失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
