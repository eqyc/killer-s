//! 过账会计凭证命令
//!
//! 本模块实现过账会计凭证的命令和处理器。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::repositories::{DocumentRepository, RepositoryError};
use crate::domain::value_objects::{CompanyCode, DocumentNumber};

/// 过账会计凭证命令
///
/// 将草稿状态的凭证过账，分配凭证编号并锁定。
#[derive(Debug, Clone)]
pub struct PostDocumentCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码
    pub company_code: String,
    /// 凭证 ID
    pub document_id: Uuid,
    /// 过账人标识
    pub posted_by: String,
}

impl Command for PostDocumentCommand {}

/// 过账会计凭证错误类型
#[derive(Error, Debug)]
pub enum PostDocumentError {
    /// 凭证未找到
    #[error("凭证未找到: {0}")]
    DocumentNotFound(String),
    /// 凭证已过账
    #[error("凭证已过账")]
    AlreadyPosted,
    /// 公司代码格式无效
    #[error("公司代码格式无效: {0}")]
    InvalidCompanyCode(String),
    /// 仓储层错误
    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),
    /// 领域层错误
    #[error("领域错误: {0}")]
    Domain(String),
}

/// 过账会计凭证命令处理器
///
/// 负责协调凭证过账流程：
/// 1. 查询凭证
/// 2. 生成凭证编号
/// 3. 执行过账
/// 4. 持久化到仓储
pub struct PostDocumentHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl PostDocumentHandler {
    /// 创建命令处理器实例
    ///
    /// # 参数
    /// * `repository` - 会计凭证仓储
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<PostDocumentCommand> for PostDocumentHandler {
    /// 执行过账会计凭证命令
    ///
    /// # 处理流程
    /// 1. 根据 ID 查询会计凭证
    /// 2. 获取下一个凭证编号序列
    /// 3. 生成凭证编号
    /// 4. 调用过账方法
    /// 5. 保存到仓储
    async fn handle(&self, command: PostDocumentCommand) -> Result<()> {
        // 解析公司代码
        let company_code = CompanyCode::new(&command.company_code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        // 查询凭证
        let mut document = self
            .repository
            .find_by_id(&command.tenant_id, command.document_id)
            .await
            .map_err(|e| anyhow::anyhow!("查询凭证失败: {}", e))?
            .ok_or_else(|| anyhow::anyhow!("凭证不存在"))?;

        // 获取下一个凭证编号序列
        let sequence = self
            .repository
            .next_document_number_sequence(
                &command.tenant_id,
                &company_code,
                document.fiscal_year(),
                "SA", // 使用实际凭证类型
            )
            .await
            .map_err(|e| anyhow::anyhow!("获取凭证编号序列失败: {}", e))?;

        // 生成凭证编号（格式：{公司代码}-{年度}-{序号}）
        let document_number_str = format!(
            "{}-{}-{:010}",
            command.company_code,
            document.fiscal_year(),
            sequence
        );
        let document_number = DocumentNumber::new(&document_number_str)
            .map_err(|e| anyhow::anyhow!("生成凭证编号失败: {}", e))?;

        // 过账凭证
        document
            .post(document_number, &command.posted_by)
            .map_err(|e| anyhow::anyhow!("过账凭证失败: {}", e))?;

        // 保存到仓储
        self.repository
            .update(&document)
            .await
            .map_err(|e| anyhow::anyhow!("保存凭证失败: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would go here with mock repository
}
