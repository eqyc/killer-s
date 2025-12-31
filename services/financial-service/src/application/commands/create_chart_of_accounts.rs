//! 创建科目表命令
//!
//! 本模块实现创建新科目表的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;

use crate::domain::aggregates::ChartOfAccounts;
use crate::domain::repositories::{ChartOfAccountsRepository, RepositoryError};

/// 创建科目表命令
///
/// 包含创建新科目表所需的所有信息。
#[derive(Debug, Clone)]
pub struct CreateChartOfAccountsCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 科目表代码（如 "INT", "CHN"）
    pub code: String,
    /// 科目表名称
    pub name: String,
    /// 语言代码（如 "zh", "en"）
    pub language: String,
    /// 描述（可选）
    pub description: Option<String>,
    /// 创建人标识
    pub created_by: String,
}

impl Command for CreateChartOfAccountsCommand {}

/// 创建科目表错误类型
#[derive(Error, Debug)]
pub enum CreateChartOfAccountsError {
    /// 科目表代码已存在
    #[error("科目表代码已存在: {0}")]
    CodeAlreadyExists(String),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 创建科目表命令处理器
///
/// 负责协调科目表的创建流程：
/// 1. 验证科目表代码是否已存在
/// 2. 创建科目表聚合根
/// 3. 持久化到仓储
pub struct CreateChartOfAccountsHandler {
    /// 科目表仓储
    repository: Arc<dyn ChartOfAccountsRepository>,
}

impl CreateChartOfAccountsHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 科目表仓储
    pub fn new(repository: Arc<dyn ChartOfAccountsRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<CreateChartOfAccountsCommand> for CreateChartOfAccountsHandler {
    /// 执行创建科目表命令
    ///
    /// # 处理流程
    /// 1. 检查科目表代码是否已存在
    /// 2. 创建科目表聚合根
    /// 3. 设置可选属性（描述）
    /// 4. 保存到仓储
    async fn handle(&self, command: CreateChartOfAccountsCommand) -> Result<()> {
        // 检查科目表代码是否已存在
        let exists = self
            .repository
            .exists_by_code(&command.tenant_id, &command.code)
            .await
            .map_err(|e| anyhow::anyhow!("检查科目表代码失败: {}", e))?;

        if exists {
            return Err(anyhow::anyhow!(
                "科目表代码已存在: {}",
                command.code
            ));
        }

        // 创建科目表
        let mut chart = ChartOfAccounts::new(
            &command.tenant_id,
            &command.code,
            &command.name,
            &command.language,
            &command.created_by,
        )
        .map_err(|e| anyhow::anyhow!("创建科目表失败: {}", e))?;

        // 设置描述（如果提供）
        if let Some(description) = command.description {
            chart.set_description(description, &command.created_by);
        }

        // 保存到仓储
        self.repository
            .save(&chart)
            .await
            .map_err(|e| anyhow::anyhow!("保存科目表失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
