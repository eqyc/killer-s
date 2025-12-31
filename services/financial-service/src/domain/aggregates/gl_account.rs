//! 总账科目聚合根
//!
//! 总账科目是财务会计的核心主数据。
//! 支持层次结构、多种科目属性和控制参数。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{AccountId, AccountNumber};

/// 总账科目错误
#[derive(Error, Debug)]
pub enum GLAccountError {
    /// 科目编号无效
    #[error("科目编号无效: {0}")]
    InvalidAccountNumber(String),
    /// 科目名称为空
    #[error("科目名称不能为空")]
    EmptyName,
    /// 统驭科目不能直接过账
    #[error("统驭科目不能直接过账")]
    HeaderAccountPostingNotAllowed,
    /// 科目已停用
    #[error("科目已停用")]
    Inactive,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 科目类型无效
    #[error("科目类型无效")]
    InvalidAccountType,
}

/// 科目类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountType {
    /// 资产
    Asset,
    /// 负债
    Liability,
    /// 所有者权益
    Equity,
    /// 收入
    Revenue,
    /// 费用
    Expense,
}

/// 货币类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CurrencyType {
    /// 本位币
    Local,
    /// 外币
    Foreign,
    /// 双币
    Dual,
}

/// 总账科目聚合根
///
/// 表示总账科目的完整定义，包括科目属性、控制参数和层次结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GLAccount {
    /// 科目 ID
    id: AccountId,
    /// 租户 ID
    tenant_id: String,
    /// 科目表 ID
    chart_of_accounts_id: AccountId,
    /// 科目编号
    account_number: AccountNumber,
    /// 科目名称（中文）
    account_name: String,
    /// 科目名称（英文）
    account_name_en: Option<String>,
    /// 科目组
    account_group: Option<String>,
    /// 科目类型
    account_type: AccountType,

    // 层次结构
    /// 父科目 ID
    parent_account_id: Option<AccountId>,
    /// 层次级别（1为顶层）
    level: i32,
    /// 层次路径（如 "100000/110000/110100"）
    hierarchy_path: String,
    /// 是否为统驭科目（不能直接过账）
    is_header: bool,

    // 科目属性
    /// 是否为资产负债表科目
    is_balance_sheet_account: bool,
    /// 是否为损益表科目
    is_pl_account: bool,
    /// 允许过账
    posting_allowed: bool,
    /// 管理行项目
    line_item_display: bool,
    /// 管理未清项
    open_item_management: bool,

    // 货币设置
    /// 货币类型
    currency_type: CurrencyType,
    /// 科目货币（外币科目时）
    account_currency: Option<String>,
    /// 需要汇率
    exchange_rate_required: bool,

    // 税务
    /// 税务相关
    tax_relevant: bool,

    // 元数据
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

impl GLAccount {
    /// 创建新的总账科目
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        chart_of_accounts_id: AccountId,
        account_number: AccountNumber,
        account_name: impl Into<String>,
        account_type: AccountType,
        is_header: bool,
        created_by: impl Into<String>,
    ) -> Result<Self, GLAccountError> {
        let account_name = account_name.into();

        if account_name.trim().is_empty() {
            return Err(GLAccountError::EmptyName);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();
        let level = account_number.level() as i32;

        // 统驭科目默认不允许过账
        let posting_allowed = !is_header;

        // 根据科目类型设置默认属性
        let (is_balance_sheet_account, is_pl_account) = match account_type {
            AccountType::Asset | AccountType::Liability | AccountType::Equity => (true, false),
            AccountType::Revenue | AccountType::Expense => (false, true),
        };

        Ok(Self {
            id: AccountId::new(),
            tenant_id: tenant_id.into(),
            chart_of_accounts_id,
            account_number: account_number.clone(),
            account_name,
            account_name_en: None,
            account_group: None,
            account_type,
            parent_account_id: None,
            level,
            hierarchy_path: account_number.as_str().to_string(),
            is_header,
            is_balance_sheet_account,
            is_pl_account,
            posting_allowed,
            line_item_display: false,
            open_item_management: false,
            currency_type: CurrencyType::Local,
            account_currency: None,
            exchange_rate_required: false,
            tax_relevant: false,
            is_active: true,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建总账科目（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: AccountId,
        tenant_id: String,
        chart_of_accounts_id: AccountId,
        account_number: AccountNumber,
        account_name: String,
        account_name_en: Option<String>,
        account_group: Option<String>,
        account_type: AccountType,
        parent_account_id: Option<AccountId>,
        level: i32,
        hierarchy_path: String,
        is_header: bool,
        is_balance_sheet_account: bool,
        is_pl_account: bool,
        posting_allowed: bool,
        line_item_display: bool,
        open_item_management: bool,
        currency_type: CurrencyType,
        account_currency: Option<String>,
        exchange_rate_required: bool,
        tax_relevant: bool,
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
            chart_of_accounts_id,
            account_number,
            account_name,
            account_name_en,
            account_group,
            account_type,
            parent_account_id,
            level,
            hierarchy_path,
            is_header,
            is_balance_sheet_account,
            is_pl_account,
            posting_allowed,
            line_item_display,
            open_item_management,
            currency_type,
            account_currency,
            exchange_rate_required,
            tax_relevant,
            is_active,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置英文名称
    pub fn set_english_name(&mut self, name: impl Into<String>, updated_by: impl Into<String>) {
        self.account_name_en = Some(name.into());
        self.mark_updated(updated_by);
    }

    /// 设置科目组
    pub fn set_account_group(&mut self, group: impl Into<String>, updated_by: impl Into<String>) {
        self.account_group = Some(group.into());
        self.mark_updated(updated_by);
    }

    /// 设置父科目（建立层次结构）
    pub fn set_parent(&mut self, parent_id: AccountId, parent_path: &str, updated_by: impl Into<String>) {
        self.parent_account_id = Some(parent_id);
        self.hierarchy_path = format!("{}/{}", parent_path, self.account_number.as_str());
        self.mark_updated(updated_by);
    }

    /// 允许过账
    pub fn allow_posting(&mut self, updated_by: impl Into<String>) -> Result<(), GLAccountError> {
        if self.is_header {
            return Err(GLAccountError::HeaderAccountPostingNotAllowed);
        }
        self.posting_allowed = true;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 禁止过账
    pub fn disallow_posting(&mut self, updated_by: impl Into<String>) {
        self.posting_allowed = false;
        self.mark_updated(updated_by);
    }

    /// 启用行项目管理
    pub fn enable_line_item_display(&mut self, updated_by: impl Into<String>) {
        self.line_item_display = true;
        self.mark_updated(updated_by);
    }

    /// 启用未清项管理
    pub fn enable_open_item_management(&mut self, updated_by: impl Into<String>) {
        self.open_item_management = true;
        self.mark_updated(updated_by);
    }

    /// 设置为外币科目
    pub fn set_foreign_currency(&mut self, currency: impl Into<String>, updated_by: impl Into<String>) {
        self.currency_type = CurrencyType::Foreign;
        self.account_currency = Some(currency.into());
        self.exchange_rate_required = true;
        self.mark_updated(updated_by);
    }

    /// 设置税务相关
    pub fn set_tax_relevant(&mut self, relevant: bool, updated_by: impl Into<String>) {
        self.tax_relevant = relevant;
        self.mark_updated(updated_by);
    }

    /// 停用科目
    pub fn deactivate(&mut self, updated_by: impl Into<String>) {
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 激活科目
    pub fn activate(&mut self, updated_by: impl Into<String>) {
        self.is_active = true;
        self.mark_updated(updated_by);
    }

    /// 检查是否允许过账
    pub fn ensure_posting_allowed(&self) -> Result<(), GLAccountError> {
        if !self.posting_allowed {
            return Err(GLAccountError::HeaderAccountPostingNotAllowed);
        }
        if !self.is_active {
            return Err(GLAccountError::Inactive);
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
    pub fn check_version(&self, expected_version: i64) -> Result<(), GLAccountError> {
        if self.version != expected_version {
            return Err(GLAccountError::VersionConflict {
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

    pub fn chart_of_accounts_id(&self) -> AccountId {
        self.chart_of_accounts_id
    }

    pub fn account_number(&self) -> &AccountNumber {
        &self.account_number
    }

    pub fn account_name(&self) -> &str {
        &self.account_name
    }

    pub fn account_name_en(&self) -> Option<&str> {
        self.account_name_en.as_deref()
    }

    pub fn account_type(&self) -> AccountType {
        self.account_type
    }

    pub fn is_header(&self) -> bool {
        self.is_header
    }

    pub fn posting_allowed(&self) -> bool {
        self.posting_allowed
    }

    pub fn line_item_display(&self) -> bool {
        self.line_item_display
    }

    pub fn open_item_management(&self) -> bool {
        self.open_item_management
    }

    pub fn currency_type(&self) -> CurrencyType {
        self.currency_type
    }

    pub fn tax_relevant(&self) -> bool {
        self.tax_relevant
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_gl_account() {
        let chart_id = AccountId::new();
        let account_number = AccountNumber::new("1000000000").unwrap();
        let account = GLAccount::new(
            "tenant-1",
            chart_id,
            account_number,
            "银行存款",
            AccountType::Asset,
            false,
            "admin",
        )
        .unwrap();

        assert_eq!(account.account_name(), "银行存款");
        assert_eq!(account.account_type(), AccountType::Asset);
        assert!(account.is_balance_sheet_account);
        assert!(!account.is_pl_account);
        assert!(account.posting_allowed());
    }

    #[test]
    fn test_header_account_posting() {
        let chart_id = AccountId::new();
        let account_number = AccountNumber::new("1000000000").unwrap();
        let mut account = GLAccount::new(
            "tenant-1",
            chart_id,
            account_number,
            "流动资产",
            AccountType::Asset,
            true,
            "admin",
        )
        .unwrap();

        assert!(!account.posting_allowed());
        assert!(matches!(
            account.allow_posting("admin"),
            Err(GLAccountError::HeaderAccountPostingNotAllowed)
        ));
    }

    #[test]
    fn test_set_foreign_currency() {
        let chart_id = AccountId::new();
        let account_number = AccountNumber::new("1000000001").unwrap();
        let mut account = GLAccount::new(
            "tenant-1",
            chart_id,
            account_number,
            "美元账户",
            AccountType::Asset,
            false,
            "admin",
        )
        .unwrap();

        account.set_foreign_currency("USD", "admin");
        assert_eq!(account.currency_type(), CurrencyType::Foreign);
        assert_eq!(account.account_currency, Some("USD".to_string()));
        assert!(account.exchange_rate_required);
    }
}
