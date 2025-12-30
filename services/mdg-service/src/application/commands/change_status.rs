//! 变更业务伙伴状态命令
//!
//! 本模块实现业务伙伴状态变更的命令和处理器。
//! 支持的状态转换：活跃 ↔ 冻结、活跃 → 归档。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Command, CommandHandler};

use crate::domain::aggregates::BusinessPartnerStatus;
use crate::domain::repositories::BusinessPartnerRepository;
use crate::domain::value_objects::BusinessPartnerId;

/// 变更业务伙伴状态命令
///
/// 用于冻结、解冻或归档业务伙伴。
/// 支持乐观锁版本控制。
#[derive(Debug, Clone)]
pub struct ChangeBusinessPartnerStatusCommand {
    /// 租户标识符
    pub tenant_id: String,
    /// 业务伙伴 ID
    pub business_partner_id: BusinessPartnerId,
    /// 目标状态
    pub new_status: BusinessPartnerStatus,
    /// 变更原因
    pub reason: String,
    /// 期望版本号（乐观锁，可选）
    pub expected_version: Option<i64>,
    /// 操作人标识
    pub changed_by: String,
}

impl Command for ChangeBusinessPartnerStatusCommand {}

/// 变更状态命令处理器
///
/// 负责执行业务伙伴状态变更：
/// 1. 加载业务伙伴
/// 2. 验证乐观锁版本
/// 3. 执行状态变更
/// 4. 保存更新
pub struct ChangeBusinessPartnerStatusHandler {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
}

impl ChangeBusinessPartnerStatusHandler {
    /// 创建命令处理器实例
    pub fn new(repository: Arc<dyn BusinessPartnerRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl CommandHandler<ChangeBusinessPartnerStatusCommand> for ChangeBusinessPartnerStatusHandler {
    /// 执行状态变更命令
    async fn handle(&self, command: ChangeBusinessPartnerStatusCommand) -> Result<()> {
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

        // 验证乐观锁版本
        if let Some(expected) = command.expected_version {
            bp.check_version(expected)?;
        }

        // 执行状态变更
        bp.change_status(command.new_status, &command.reason, &command.changed_by)?;

        // 保存更新到仓储
        self.repository.update(&bp).await?;

        Ok(())
    }
}
