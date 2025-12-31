//! 更新总账科目命令
//!
//! 本模块实现更新总账科目的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::repositories::{GLAccountRepository, RepositoryError};
use crate::domain::value_objects::AccountId;

/// 更新总账科目命令
///
/// 包含更新总账科目所需的信息。
#[derive(Debug, Clone)]
pub struct UpdateGLAccountCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目 ID
    pub account_id: AccountId,
    /// 科目名称（英文，可选）
    pub account_name_en: Option<String>,
    /// 科目组（可选）
    pub account_group: Option<String>,
    /// 允许过账（可选）
    pub posting_allowed: Option<bool>,
    /// 管理行项目（可选）
    pub line_item_display: Option<bool>,
    /// 管理未清项（可选）
    pub open_item_management: Option<bool>,
    /// 外币科目的货币代码（可选）
    pub foreign_currency: Option<String>,
    /// 税务相关（可选）
    pub tax_relevant: Option<bool>,
    /// 是否启用（可选）
    pub is_active: Option<bool>,
    /// 更新人标识
    pub updated_by: String,
    /// 期望版本号（乐观锁）
    pub expected_version: i64,
}

impl Command for UpdateGLAccountCommand {}

/// 更新总账科目错误类型
#[derive(Error, Debug)]
pub enum UpdateGLAccountError {
    /// 科目未找到
    #[error("科目未找到: {0}")]
    AccountNotFound(String),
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

/// 更新总账科目命令处理器
///
/// 负责协调总账科目的更新流程：
/// 1. 查询现有科目
/// 2. 验证版本号
/// 3. 更新科目属性
/// 4. 持久化到仓储
pub struct UpdateGLAccountHandler {
    /// 总账科目仓储
    repository: Arc<dyn GLAccountRepository>,
}

impl UpdateGLAccountHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 总账科目仓储
    pub fn new(repository: Arc<dyn GLAccountRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<UpdateGLAccountCommand> for UpdateGLAccountHandler {
    /// 执行更新总账科目命令
    ///
    /// # 处理流程
    /// 1. 根据 ID 查询总账科目
    /// 2. 检查版本号
    /// 3. 更新各项属性
    /// 4. 保存到仓储
    async fn handle(&self, command: UpdateGLAccountCommand) -> Result<()> {
        // 查询科目
        let mut account = self
            .repository
            .find_by_id(&command.tenant_id, command.account_id)
            .await
            .map_err(|e| anyhow::anyhow!("查询总账科目失败: {}", e))?
            .ok_or_else(|| anyhow::anyhow!("总账科目不存在"))?;

        // 检查版本号（乐观锁）
        account
            .check_version(command.expected_version)
            .map_err(|e| anyhow::anyhow!("版本冲突: {}", e))?;

        // 更新英文名称
        if let Some(name_en) = command.account_name_en {
            account.set_english_name(name_en, &command.updated_by);
        }

        // 更新科目组
        if let Some(group) = command.account_group {
            account.set_account_group(group, &command.updated_by);
        }

        // 更新过账允许
        if let Some(allowed) = command.posting_allowed {
            if allowed {
                account
                    .allow_posting(&command.updated_by)
                    .map_err(|e| anyhow::anyhow!("设置允许过账失败: {}", e))?;
            } else {
                account.disallow_posting(&command.updated_by);
            }
        }

        // 更新行项目管理
        if let Some(true) = command.line_item_display {
            account.enable_line_item_display(&command.updated_by);
        }

        // 更新未清项管理
        if let Some(true) = command.open_item_management {
            account.enable_open_item_management(&command.updated_by);
        }

        // 更新外币设置
        if let Some(currency) = command.foreign_currency {
            account.set_foreign_currency(currency, &command.updated_by);
        }

        // 更新税务相关
        if let Some(tax_relevant) = command.tax_relevant {
            account.set_tax_relevant(tax_relevant, &command.updated_by);
        }

        // 更新启用状态
        if let Some(is_active) = command.is_active {
            if is_active {
                account.activate(&command.updated_by);
            } else {
                account.deactivate(&command.updated_by);
            }
        }

        // 保存到仓储
        self.repository
            .update(&account)
            .await
            .map_err(|e| anyhow::anyhow!("更新总账科目失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
