//! 冲销会计凭证命令
//!
//! 本模块实现冲销会计凭证的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::repositories::{DocumentRepository, RepositoryError};

/// 冲销会计凭证命令
///
/// 创建一张与原凭证借贷方向相反的新凭证，实现冲销。
#[derive(Debug, Clone)]
pub struct ReverseDocumentCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 要冲销的凭证 ID
    pub document_id: Uuid,
    /// 冲销原因
    pub reversal_reason: String,
    /// 执行人标识
    pub reversed_by: String,
}

impl Command for ReverseDocumentCommand {}

/// 冲销会计凭证错误类型
#[derive(Error, Debug)]
pub enum ReverseDocumentError {
    /// 凭证未找到
    #[error("凭证未找到: {0}")]
    DocumentNotFound(String),
    /// 凭证未过账
    #[error("只能冲销已过账的凭证")]
    NotPosted,
    /// 凭证已冲销
    #[error("凭证已被冲销")]
    AlreadyReversed,
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 冲销会计凭证命令处理器
///
/// 负责协调凭证冲销流程：
/// 1. 查询原凭证
/// 2. 创建冲销凭证
/// 3. 更新原凭证状态
/// 4. 持久化到仓储
pub struct ReverseDocumentHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl ReverseDocumentHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 会计凭证仓储
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<ReverseDocumentCommand> for ReverseDocumentHandler {
    /// 执行冲销会计凭证命令
    ///
    /// # 处理流程
    /// 1. 根据 ID 查询原凭证
    /// 2. 调用冲销方法生成冲销凭证
    /// 3. 保存冲销凭证
    /// 4. 更新原凭证状态
    async fn handle(&self, command: ReverseDocumentCommand) -> Result<()> {
        // 查询原凭证
        let mut original_document = self
            .repository
            .find_by_id(&command.tenant_id, command.document_id)
            .await
            .map_err(|e| anyhow::anyhow!("查询凭证失败: {}", e))?
            .ok_or_else(|| anyhow::anyhow!("凭证不存在"))?;

        // 执行冲销，生成冲销凭证
        let reversal_document = original_document
            .reverse(&command.reversal_reason)
            .map_err(|e| anyhow::anyhow!("冲销凭证失败: {}", e))?;

        // 保存冲销凭证（草稿状态）
        self.repository
            .save(&reversal_document)
            .await
            .map_err(|e| anyhow::anyhow!("保存冲销凭证失败: {}", e))?;

        // 更新原凭证状态为已冲销
        self.repository
            .update(&original_document)
            .await
            .map_err(|e| anyhow::anyhow!("更新原凭证状态失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
