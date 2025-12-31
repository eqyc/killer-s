//! 财务会计领域事件
//!
//! 领域事件用于捕获财务会计业务过程中的重要事件。
//! 这些事件可用于：
//! - 事件溯源
//! - 跨服务通信
//! - 审计追踪
//! - 触发后续业务流程

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::aggregates::{AccountType, DocumentStatus};
use crate::domain::value_objects::{AccountId, AccountNumber, CompanyCode, DocumentNumber, FiscalPeriod, Money};

/// 财务领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type")]
pub enum FinancialEvent {
    // 科目表事件
    /// 科目表已创建
    ChartOfAccountsCreated(ChartOfAccountsCreatedEvent),
    /// 科目表已更新
    ChartOfAccountsUpdated(ChartOfAccountsUpdatedEvent),

    // 总账科目事件
    /// 总账科目已创建
    GLAccountCreated(GLAccountCreatedEvent),
    /// 总账科目已更新
    GLAccountUpdated(GLAccountUpdatedEvent),
    /// 总账科目已停用
    GLAccountDeactivated(GLAccountDeactivatedEvent),

    // 公司代码事件
    /// 公司代码已创建
    CompanyCodeCreated(CompanyCodeCreatedEvent),
    /// 公司代码已更新
    CompanyCodeUpdated(CompanyCodeUpdatedEvent),

    // 会计凭证事件
    /// 会计凭证已创建
    DocumentCreated(DocumentCreatedEvent),
    /// 会计凭证已过账
    DocumentPosted(DocumentPostedEvent),
    /// 会计凭证已冲销
    DocumentReversed(DocumentReversedEvent),
    /// 会计凭证已清账
    DocumentCleared(DocumentClearedEvent),
}

impl FinancialEvent {
    /// 获取事件ID
    pub fn event_id(&self) -> Uuid {
        match self {
            Self::ChartOfAccountsCreated(e) => e.event_id,
            Self::ChartOfAccountsUpdated(e) => e.event_id,
            Self::GLAccountCreated(e) => e.event_id,
            Self::GLAccountUpdated(e) => e.event_id,
            Self::GLAccountDeactivated(e) => e.event_id,
            Self::CompanyCodeCreated(e) => e.event_id,
            Self::CompanyCodeUpdated(e) => e.event_id,
            Self::DocumentCreated(e) => e.event_id,
            Self::DocumentPosted(e) => e.event_id,
            Self::DocumentReversed(e) => e.event_id,
            Self::DocumentCleared(e) => e.event_id,
        }
    }

    /// 获取事件发生时间
    pub fn occurred_at(&self) -> NaiveDateTime {
        match self {
            Self::ChartOfAccountsCreated(e) => e.occurred_at,
            Self::ChartOfAccountsUpdated(e) => e.occurred_at,
            Self::GLAccountCreated(e) => e.occurred_at,
            Self::GLAccountUpdated(e) => e.occurred_at,
            Self::GLAccountDeactivated(e) => e.occurred_at,
            Self::CompanyCodeCreated(e) => e.occurred_at,
            Self::CompanyCodeUpdated(e) => e.occurred_at,
            Self::DocumentCreated(e) => e.occurred_at,
            Self::DocumentPosted(e) => e.occurred_at,
            Self::DocumentReversed(e) => e.occurred_at,
            Self::DocumentCleared(e) => e.occurred_at,
        }
    }

    /// 获取租户ID
    pub fn tenant_id(&self) -> &str {
        match self {
            Self::ChartOfAccountsCreated(e) => &e.tenant_id,
            Self::ChartOfAccountsUpdated(e) => &e.tenant_id,
            Self::GLAccountCreated(e) => &e.tenant_id,
            Self::GLAccountUpdated(e) => &e.tenant_id,
            Self::GLAccountDeactivated(e) => &e.tenant_id,
            Self::CompanyCodeCreated(e) => &e.tenant_id,
            Self::CompanyCodeUpdated(e) => &e.tenant_id,
            Self::DocumentCreated(e) => &e.tenant_id,
            Self::DocumentPosted(e) => &e.tenant_id,
            Self::DocumentReversed(e) => &e.tenant_id,
            Self::DocumentCleared(e) => &e.tenant_id,
        }
    }

    /// 获取事件类型名称（用于 Kafka 主题路由）
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::ChartOfAccountsCreated(_) => "financial.chart_of_accounts.created",
            Self::ChartOfAccountsUpdated(_) => "financial.chart_of_accounts.updated",
            Self::GLAccountCreated(_) => "financial.gl_account.created",
            Self::GLAccountUpdated(_) => "financial.gl_account.updated",
            Self::GLAccountDeactivated(_) => "financial.gl_account.deactivated",
            Self::CompanyCodeCreated(_) => "financial.company_code.created",
            Self::CompanyCodeUpdated(_) => "financial.company_code.updated",
            Self::DocumentCreated(_) => "financial.document.created",
            Self::DocumentPosted(_) => "financial.document.posted",
            Self::DocumentReversed(_) => "financial.document.reversed",
            Self::DocumentCleared(_) => "financial.document.cleared",
        }
    }
}

// ============================================================================
// 科目表事件
// ============================================================================

/// 科目表已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartOfAccountsCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 科目表ID
    pub chart_id: AccountId,
    /// 科目表代码
    pub code: String,
    /// 科目表名称
    pub name: String,
    /// 创建人
    pub created_by: String,
}

/// 科目表已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartOfAccountsUpdatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 科目表ID
    pub chart_id: AccountId,
    /// 变更的字段列表
    pub changed_fields: Vec<String>,
    /// 更新人
    pub updated_by: String,
}

// ============================================================================
// 总账科目事件
// ============================================================================

/// 总账科目已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GLAccountCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 科目ID
    pub account_id: AccountId,
    /// 科目表ID
    pub chart_of_accounts_id: AccountId,
    /// 科目编号
    pub account_number: AccountNumber,
    /// 科目名称
    pub account_name: String,
    /// 科目类型
    pub account_type: AccountType,
    /// 创建人
    pub created_by: String,
}

/// 总账科目已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GLAccountUpdatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 科目ID
    pub account_id: AccountId,
    /// 变更的字段列表
    pub changed_fields: Vec<String>,
    /// 更新人
    pub updated_by: String,
}

/// 总账科目已停用事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GLAccountDeactivatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 科目ID
    pub account_id: AccountId,
    /// 科目编号
    pub account_number: AccountNumber,
    /// 停用人
    pub deactivated_by: String,
}

// ============================================================================
// 公司代码事件
// ============================================================================

/// 公司代码已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyCodeCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 公司代码ID
    pub company_code_id: AccountId,
    /// 公司代码
    pub code: CompanyCode,
    /// 公司名称
    pub name: String,
    /// 本位币
    pub currency: String,
    /// 创建人
    pub created_by: String,
}

/// 公司代码已更新事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyCodeUpdatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 公司代码ID
    pub company_code_id: AccountId,
    /// 变更的字段列表
    pub changed_fields: Vec<String>,
    /// 更新人
    pub updated_by: String,
}

// ============================================================================
// 会计凭证事件
// ============================================================================

/// 会计凭证已创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentCreatedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 凭证ID
    pub document_id: Uuid,
    /// 公司代码
    pub company_code: CompanyCode,
    /// 会计期间
    pub fiscal_period: FiscalPeriod,
    /// 凭证类型
    pub document_type: String,
    /// 创建人
    pub created_by: String,
}

/// 会计凭证已过账事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentPostedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 凭证ID
    pub document_id: Uuid,
    /// 凭证编号
    pub document_number: DocumentNumber,
    /// 公司代码
    pub company_code: CompanyCode,
    /// 会计年度
    pub fiscal_year: i32,
    /// 凭证金额（借方）
    pub debit_amount: Money,
    /// 凭证金额（贷方）
    pub credit_amount: Money,
    /// 过账人
    pub posted_by: String,
}

/// 会计凭证已冲销事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentReversedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 原凭证ID
    pub original_document_id: Uuid,
    /// 原凭证编号
    pub original_document_number: DocumentNumber,
    /// 冲销凭证ID
    pub reversal_document_id: Uuid,
    /// 冲销原因
    pub reversal_reason: String,
    /// 冲销人
    pub reversed_by: String,
}

/// 会计凭证已清账事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentClearedEvent {
    /// 事件ID
    pub event_id: Uuid,
    /// 发生时间
    pub occurred_at: NaiveDateTime,
    /// 租户ID
    pub tenant_id: String,
    /// 凭证ID列表
    pub document_ids: Vec<Uuid>,
    /// 清账日期
    pub clearing_date: NaiveDateTime,
    /// 清账人
    pub cleared_by: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_event_type_name() {
        let event = FinancialEvent::DocumentPosted(DocumentPostedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            document_id: Uuid::new_v4(),
            document_number: DocumentNumber::from_sequence(1),
            company_code: CompanyCode::new("1000").unwrap(),
            fiscal_year: 2024,
            debit_amount: Money::zero("CNY"),
            credit_amount: Money::zero("CNY"),
            posted_by: "admin".to_string(),
        });

        assert_eq!(event.event_type_name(), "financial.document.posted");
    }

    #[test]
    fn test_event_serialization() {
        let event = FinancialEvent::GLAccountCreated(GLAccountCreatedEvent {
            event_id: Uuid::new_v4(),
            occurred_at: Utc::now().naive_utc(),
            tenant_id: "tenant-1".to_string(),
            account_id: AccountId::new(),
            chart_of_accounts_id: AccountId::new(),
            account_number: AccountNumber::new("1000000000").unwrap(),
            account_name: "银行存款".to_string(),
            account_type: AccountType::Asset,
            created_by: "admin".to_string(),
        });

        let json = serde_json::to_string(&event).unwrap();
        let deserialized: FinancialEvent = serde_json::from_str(&json).unwrap();

        assert_eq!(event.event_id(), deserialized.event_id());
    }
}
