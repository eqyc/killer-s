//! 创建总账科目命令
//!
//! 本模块实现创建新总账科目的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::{AccountType, GLAccount};
use crate::domain::repositories::{GLAccountRepository, RepositoryError};
use crate::domain::value_objects::{AccountId, AccountNumber};

/// 创建总账科目命令
///
/// 包含创建新总账科目所需的所有信息。
#[derive(Debug, Clone)]
pub struct CreateGLAccountCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目表 ID
    pub chart_of_accounts_id: AccountId,
    /// 科目编号
    pub account_number: String,
    /// 科目名称（中文）
    pub account_name: String,
    /// 科目名称（英文，可选）
    pub account_name_en: Option<String>,
    /// 科目类型
    pub account_type: AccountType,
    /// 科目组（可选）
    pub account_group: Option<String>,
    /// 是否为统驭科目（不能直接过账）
    pub is_header: bool,
    /// 父科目 ID（可选）
    pub parent_account_id: Option<AccountId>,
    /// 允许过账（默认非统驭科目允许过账）
    pub posting_allowed: Option<bool>,
    /// 管理行项目
    pub line_item_display: Option<bool>,
    /// 管理未清项
    pub open_item_management: Option<bool>,
    /// 外币科目的货币代码（可选）
    pub foreign_currency: Option<String>,
    /// 税务相关
    pub tax_relevant: Option<bool>,
    /// 创建人标识
    pub created_by: String,
}

impl Command for CreateGLAccountCommand {}

/// 创建总账科目错误类型
#[derive(Error, Debug)]
pub enum CreateGLAccountError {
    /// 科目编号已存在
    #[error("科目编号已存在: {0}")]
    AccountNumberAlreadyExists(String),
    /// 科目编号格式无效
    #[error("科目编号格式无效: {0}")]
    InvalidAccountNumber(String),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 创建总账科目命令处理器
///
/// 负责协调总账科目的创建流程：
/// 1. 验证科目编号是否已存在
/// 2. 创建总账科目聚合根
/// 3. 设置可选属性
/// 4. 持久化到仓储
pub struct CreateGLAccountHandler {
    /// 总账科目仓储
    repository: Arc<dyn GLAccountRepository>,
}

impl CreateGLAccountHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 总账科目仓储
    pub fn new(repository: Arc<dyn GLAccountRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<CreateGLAccountCommand> for CreateGLAccountHandler {
    /// 执行创建总账科目命令
    ///
    /// # 处理流程
    /// 1. 解析并验证科目编号
    /// 2. 检查科目编号是否已存在
    /// 3. 创建总账科目聚合根
    /// 4. 设置可选属性（英文名称、科目组、层次结构、控制参数等）
    /// 5. 保存到仓储
    async fn handle(&self, command: CreateGLAccountCommand) -> Result<()> {
        // 解析科目编号
        let account_number = AccountNumber::new(&command.account_number)
            .map_err(|e| anyhow::anyhow!("科目编号格式无效: {}", e))?;

        // 检查科目编号是否已存在
        let exists = self
            .repository
            .exists_by_account_number(
                &command.tenant_id,
                command.chart_of_accounts_id,
                &account_number,
            )
            .await
            .map_err(|e| anyhow::anyhow!("检查科目编号失败: {}", e))?;

        if exists {
            return Err(anyhow::anyhow!(
                "科目编号已存在: {}",
                command.account_number
            ));
        }

        // 创建总账科目
        let mut account = GLAccount::new(
            &command.tenant_id,
            command.chart_of_accounts_id,
            account_number,
            &command.account_name,
            command.account_type,
            command.is_header,
            &command.created_by,
        )
        .map_err(|e| anyhow::anyhow!("创建总账科目失败: {}", e))?;

        // 设置英文名称（如果提供）
        if let Some(name_en) = command.account_name_en {
            account.set_english_name(name_en, &command.created_by);
        }

        // 设置科目组（如果提供）
        if let Some(group) = command.account_group {
            account.set_account_group(group, &command.created_by);
        }

        // 设置父科目（如果提供）
        if let Some(parent_id) = command.parent_account_id {
            // 获取父科目以构建层次路径
            let parent = self
                .repository
                .find_by_id(&command.tenant_id, parent_id)
                .await
                .map_err(|e| anyhow::anyhow!("查询父科目失败: {}", e))?
                .ok_or_else(|| anyhow::anyhow!("父科目不存在"))?;

            account.set_parent(
                parent_id,
                parent.account_number().as_str(),
                &command.created_by,
            );
        }

        // 设置行项目管理
        if let Some(true) = command.line_item_display {
            account.enable_line_item_display(&command.created_by);
        }

        // 设置未清项管理
        if let Some(true) = command.open_item_management {
            account.enable_open_item_management(&command.created_by);
        }

        // 设置外币科目
        if let Some(currency) = command.foreign_currency {
            account.set_foreign_currency(currency, &command.created_by);
        }

        // 设置税务相关
        if let Some(tax_relevant) = command.tax_relevant {
            account.set_tax_relevant(tax_relevant, &command.created_by);
        }

        // 保存到仓储
        self.repository
            .save(&account)
            .await
            .map_err(|e| anyhow::anyhow!("保存总账科目失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
