//! 科目表聚合根
//!
//! 科目表是总账科目的分组和组织方式。
//! 一个科目表包含多个总账科目的定义。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::AccountId;

/// 科目表错误
#[derive(Error, Debug)]
pub enum ChartOfAccountsError {
    /// 科目表代码为空
    #[error("科目表代码不能为空")]
    EmptyCode,
    /// 科目表名称为空
    #[error("科目表名称不能为空")]
    EmptyName,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 科目表已停用
    #[error("科目表已停用")]
    Inactive,
}

/// 科目表聚合根
///
/// 表示一套完整的会计科目体系。
/// 同一个企业集团可能使用多套科目表（如集团科目表、国家科目表等）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartOfAccounts {
    /// 科目表 ID
    id: AccountId,
    /// 租户 ID
    tenant_id: String,
    /// 科目表代码（如 "INT", "CHN"）
    code: String,
    /// 科目表名称
    name: String,
    /// 语言代码（如 "zh", "en"）
    language: String,
    /// 描述
    description: Option<String>,
    /// 是否启用
    is_active: bool,
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 最后更新时间
    updated_at: NaiveDateTime,
    /// 最后更新人
    updated_by: String,
    /// 乐观锁版本号
    version: i64,
}

impl ChartOfAccounts {
    /// 创建新的科目表
    ///
    /// # 参数
    /// * `tenant_id` - 租户 ID
    /// * `code` - 科目表代码
    /// * `name` - 科目表名称
    /// * `language` - 语言代码
    /// * `created_by` - 创建人
    pub fn new(
        tenant_id: impl Into<String>,
        code: impl Into<String>,
        name: impl Into<String>,
        language: impl Into<String>,
        created_by: impl Into<String>,
    ) -> Result<Self, ChartOfAccountsError> {
        let code = code.into();
        let name = name.into();

        if code.trim().is_empty() {
            return Err(ChartOfAccountsError::EmptyCode);
        }

        if name.trim().is_empty() {
            return Err(ChartOfAccountsError::EmptyName);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: AccountId::new(),
            tenant_id: tenant_id.into(),
            code: code.to_uppercase(),
            name,
            language: language.into(),
            description: None,
            is_active: true,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建科目表（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: AccountId,
        tenant_id: String,
        code: String,
        name: String,
        language: String,
        description: Option<String>,
        is_active: bool,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            code,
            name,
            language,
            description,
            is_active,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置描述
    pub fn set_description(&mut self, description: impl Into<String>, updated_by: impl Into<String>) {
        self.description = Some(description.into());
        self.mark_updated(updated_by);
    }

    /// 更新名称
    pub fn update_name(&mut self, name: impl Into<String>, updated_by: impl Into<String>) -> Result<(), ChartOfAccountsError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ChartOfAccountsError::EmptyName);
        }
        self.name = name;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 停用科目表
    pub fn deactivate(&mut self, updated_by: impl Into<String>) {
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 激活科目表
    pub fn activate(&mut self, updated_by: impl Into<String>) {
        self.is_active = true;
        self.mark_updated(updated_by);
    }

    /// 检查是否启用
    pub fn ensure_active(&self) -> Result<(), ChartOfAccountsError> {
        if !self.is_active {
            return Err(ChartOfAccountsError::Inactive);
        }
        Ok(())
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), ChartOfAccountsError> {
        if self.version != expected_version {
            return Err(ChartOfAccountsError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> AccountId {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn created_by(&self) -> &str {
        &self.created_by
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    pub fn updated_by(&self) -> &str {
        &self.updated_by
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_chart_of_accounts() {
        let chart = ChartOfAccounts::new("tenant-1", "INT", "国际科目表", "zh", "admin").unwrap();
        assert_eq!(chart.code(), "INT");
        assert_eq!(chart.name(), "国际科目表");
        assert!(chart.is_active());
        assert_eq!(chart.version(), 1);
    }

    #[test]
    fn test_new_with_empty_code() {
        let result = ChartOfAccounts::new("tenant-1", "", "国际科目表", "zh", "admin");
        assert!(matches!(result, Err(ChartOfAccountsError::EmptyCode)));
    }

    #[test]
    fn test_new_with_empty_name() {
        let result = ChartOfAccounts::new("tenant-1", "INT", "", "zh", "admin");
        assert!(matches!(result, Err(ChartOfAccountsError::EmptyName)));
    }

    #[test]
    fn test_set_description() {
        let mut chart = ChartOfAccounts::new("tenant-1", "INT", "国际科目表", "zh", "admin").unwrap();
        chart.set_description("用于国际业务的科目表", "admin");
        assert_eq!(chart.description(), Some("用于国际业务的科目表"));
        assert_eq!(chart.version(), 2);
    }

    #[test]
    fn test_deactivate() {
        let mut chart = ChartOfAccounts::new("tenant-1", "INT", "国际科目表", "zh", "admin").unwrap();
        chart.deactivate("admin");
        assert!(!chart.is_active());
        assert_eq!(chart.version(), 2);
    }

    #[test]
    fn test_ensure_active() {
        let mut chart = ChartOfAccounts::new("tenant-1", "INT", "国际科目表", "zh", "admin").unwrap();
        assert!(chart.ensure_active().is_ok());

        chart.deactivate("admin");
        assert!(matches!(
            chart.ensure_active(),
            Err(ChartOfAccountsError::Inactive)
        ));
    }

    #[test]
    fn test_check_version() {
        let chart = ChartOfAccounts::new("tenant-1", "INT", "国际科目表", "zh", "admin").unwrap();
        assert!(chart.check_version(1).is_ok());
        assert!(matches!(
            chart.check_version(2),
            Err(ChartOfAccountsError::VersionConflict { .. })
        ));
    }
}
