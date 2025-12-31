//! 会计凭证聚合根
//!
//! 会计凭证是财务会计的核心交易单据。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{AccountId, AccountNumber, CompanyCode, DocumentNumber, FiscalPeriod, Money};

/// 会计凭证错误
#[derive(Error, Debug)]
pub enum AccountingDocumentError {
    /// 凭证没有行项目
    #[error("凭证必须包含至少一个行项目")]
    NoLineItems,
    /// 借贷不平衡
    #[error("凭证借贷不平衡: 借方 {debit}，贷方 {credit}")]
    Unbalanced { debit: String, credit: String },
    /// 凭证已过账
    #[error("凭证已过账，不能修改")]
    AlreadyPosted,
    /// 凭证已冲销
    #[error("凭证已冲销")]
    AlreadyReversed,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 行项目未找到
    #[error("行项目未找到: {0}")]
    LineItemNotFound(String),
}

/// 凭证状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentStatus {
    /// 草稿
    Draft,
    /// 已过账
    Posted,
    /// 已冲销
    Reversed,
    /// 已清账
    Cleared,
}

/// 借贷方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DebitCredit {
    /// 借方
    Debit,
    /// 贷方
    Credit,
}

/// 会计凭证行项目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentLineItem {
    /// 行项目 ID
    id: Uuid,
    /// 行号
    line_number: i32,
    /// 总账科目
    gl_account: AccountNumber,

    // 金额
    /// 本位币金额
    amount_local: Money,
    /// 凭证货币金额
    amount_document: Option<Money>,
    /// 借贷方向
    debit_credit: DebitCredit,
    /// 汇率
    exchange_rate: Option<String>,

    // 业务伙伴
    /// 业务伙伴 ID
    business_partner_id: Option<Uuid>,
    /// 业务伙伴类型（CUSTOMER, VENDOR）
    business_partner_type: Option<String>,

    // 成本对象
    /// 成本中心
    cost_center: Option<String>,
    /// 利润中心
    profit_center: Option<String>,

    // 税务
    /// 税码
    tax_code: Option<String>,
    /// 税额
    tax_amount: Option<Money>,

    // 付款信息
    /// 付款条件
    payment_terms: Option<String>,
    /// 到期日
    due_date: Option<NaiveDateTime>,

    // 清账
    /// 清账凭证 ID
    clearing_document_id: Option<Uuid>,
    /// 清账日期
    clearing_date: Option<NaiveDateTime>,

    // 文本
    /// 行项目文本
    item_text: Option<String>,
    /// 参考键
    reference_key: Option<String>,
}

impl DocumentLineItem {
    /// 创建新的凭证行项目
    pub fn new(
        line_number: i32,
        gl_account: AccountNumber,
        amount: Money,
        debit_credit: DebitCredit,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            line_number,
            gl_account,
            amount_local: amount,
            amount_document: None,
            debit_credit,
            exchange_rate: None,
            business_partner_id: None,
            business_partner_type: None,
            cost_center: None,
            profit_center: None,
            tax_code: None,
            tax_amount: None,
            payment_terms: None,
            due_date: None,
            clearing_document_id: None,
            clearing_date: None,
            item_text: None,
            reference_key: None,
        }
    }

    /// 设置成本中心
    pub fn with_cost_center(mut self, cost_center: impl Into<String>) -> Self {
        self.cost_center = Some(cost_center.into());
        self
    }

    /// 设置利润中心
    pub fn with_profit_center(mut self, profit_center: impl Into<String>) -> Self {
        self.profit_center = Some(profit_center.into());
        self
    }

    /// 设置税码
    pub fn with_tax_code(mut self, tax_code: impl Into<String>, tax_amount: Money) -> Self {
        self.tax_code = Some(tax_code.into());
        self.tax_amount = Some(tax_amount);
        self
    }

    /// 设置业务伙伴
    pub fn with_business_partner(mut self, partner_id: Uuid, partner_type: impl Into<String>) -> Self {
        self.business_partner_id = Some(partner_id);
        self.business_partner_type = Some(partner_type.into());
        self
    }

    /// 设置行项目文本
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.item_text = Some(text.into());
        self
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn line_number(&self) -> i32 {
        self.line_number
    }

    pub fn gl_account(&self) -> &AccountNumber {
        &self.gl_account
    }

    pub fn amount_local(&self) -> &Money {
        &self.amount_local
    }

    pub fn debit_credit(&self) -> DebitCredit {
        self.debit_credit
    }
}

/// 会计凭证聚合根
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountingDocument {
    /// 凭证 ID
    id: Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 公司代码
    company_code: CompanyCode,
    /// 凭证编号
    document_number: Option<DocumentNumber>,
    /// 会计年度
    fiscal_year: i32,
    /// 会计期间
    fiscal_period: FiscalPeriod,

    /// 凭证日期
    document_date: NaiveDateTime,
    /// 过账日期
    posting_date: NaiveDateTime,
    /// 凭证类型
    document_type: String,
    /// 参考凭证号
    reference: Option<String>,
    /// 表头文本
    header_text: Option<String>,
    /// 凭证货币
    currency: String,

    // 状态
    /// 凭证状态
    status: DocumentStatus,
    /// 过账时间
    posted_at: Option<NaiveDateTime>,
    /// 过账人
    posted_by: Option<String>,

    // 冲销信息
    /// 冲销原因
    reversal_reason: Option<String>,
    /// 被冲销凭证 ID
    reversed_document_id: Option<Uuid>,
    /// 冲销凭证 ID
    reversing_document_id: Option<Uuid>,

    // 行项目
    /// 凭证行项目
    line_items: Vec<DocumentLineItem>,

    // 元数据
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

impl AccountingDocument {
    /// 创建新的会计凭证（草稿状态）
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        company_code: CompanyCode,
        fiscal_period: FiscalPeriod,
        document_date: NaiveDateTime,
        posting_date: NaiveDateTime,
        document_type: impl Into<String>,
        currency: impl Into<String>,
        line_items: Vec<DocumentLineItem>,
        created_by: impl Into<String>,
    ) -> Result<Self, AccountingDocumentError> {
        if line_items.is_empty() {
            return Err(AccountingDocumentError::NoLineItems);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            company_code,
            document_number: None,
            fiscal_year: fiscal_period.year(),
            fiscal_period,
            document_date,
            posting_date,
            document_type: document_type.into(),
            reference: None,
            header_text: None,
            currency: currency.into().to_uppercase(),
            status: DocumentStatus::Draft,
            posted_at: None,
            posted_by: None,
            reversal_reason: None,
            reversed_document_id: None,
            reversing_document_id: None,
            line_items,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 添加行项目（仅草稿状态）
    pub fn add_line_item(&mut self, item: DocumentLineItem) -> Result<(), AccountingDocumentError> {
        self.ensure_not_posted()?;
        self.line_items.push(item);
        Ok(())
    }

    /// 过账凭证
    pub fn post(&mut self, document_number: DocumentNumber, posted_by: impl Into<String>) -> Result<(), AccountingDocumentError> {
        self.ensure_not_posted()?;
        self.validate_balance()?;

        self.document_number = Some(document_number);
        self.status = DocumentStatus::Posted;
        self.posted_at = Some(Utc::now().naive_utc());
        self.posted_by = Some(posted_by.into());
        self.version += 1;

        Ok(())
    }

    /// 冲销凭证
    pub fn reverse(&mut self, reason: impl Into<String>) -> Result<AccountingDocument, AccountingDocumentError> {
        if self.status != DocumentStatus::Posted {
            return Err(AccountingDocumentError::AlreadyPosted);
        }

        // 创建冲销凭证（所有行项目借贷方向相反）
        let reversal_items: Vec<DocumentLineItem> = self
            .line_items
            .iter()
            .map(|item| {
                let opposite_dc = match item.debit_credit {
                    DebitCredit::Debit => DebitCredit::Credit,
                    DebitCredit::Credit => DebitCredit::Debit,
                };
                DocumentLineItem::new(
                    item.line_number,
                    item.gl_account.clone(),
                    item.amount_local.clone(),
                    opposite_dc,
                )
            })
            .collect();

        let mut reversal_doc = Self::new(
            &self.tenant_id,
            self.company_code.clone(),
            self.fiscal_period,
            self.document_date,
            Utc::now().naive_utc(),
            &self.document_type,
            &self.currency,
            reversal_items,
            self.posted_by.as_ref().unwrap_or(&self.created_by),
        )?;

        reversal_doc.reversed_document_id = Some(self.id);
        reversal_doc.reversal_reason = Some(reason.into());

        // 更新原凭证状态
        self.status = DocumentStatus::Reversed;
        self.reversing_document_id = Some(reversal_doc.id);
        self.version += 1;

        Ok(reversal_doc)
    }

    /// 验证借贷平衡
    fn validate_balance(&self) -> Result<(), AccountingDocumentError> {
        use rust_decimal::Decimal;

        let mut debit_total = Decimal::ZERO;
        let mut credit_total = Decimal::ZERO;

        for item in &self.line_items {
            match item.debit_credit {
                DebitCredit::Debit => debit_total += item.amount_local.amount(),
                DebitCredit::Credit => credit_total += item.amount_local.amount(),
            }
        }

        if debit_total != credit_total {
            return Err(AccountingDocumentError::Unbalanced {
                debit: debit_total.to_string(),
                credit: credit_total.to_string(),
            });
        }

        Ok(())
    }

    /// 确保未过账
    fn ensure_not_posted(&self) -> Result<(), AccountingDocumentError> {
        if self.status != DocumentStatus::Draft {
            return Err(AccountingDocumentError::AlreadyPosted);
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn company_code(&self) -> &CompanyCode {
        &self.company_code
    }

    pub fn document_number(&self) -> Option<&DocumentNumber> {
        self.document_number.as_ref()
    }

    pub fn fiscal_year(&self) -> i32 {
        self.fiscal_year
    }

    pub fn fiscal_period(&self) -> FiscalPeriod {
        self.fiscal_period
    }

    pub fn status(&self) -> DocumentStatus {
        self.status
    }

    pub fn line_items(&self) -> &[DocumentLineItem] {
        &self.line_items
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new_document() {
        let company_code = CompanyCode::new("1000").unwrap();
        let fiscal_period = FiscalPeriod::new(2024, 1).unwrap();
        let account = AccountNumber::new("1000000001").unwrap();

        let items = vec![
            DocumentLineItem::new(1, account.clone(), Money::new(dec!(100.00), "CNY"), DebitCredit::Debit),
            DocumentLineItem::new(2, account, Money::new(dec!(100.00), "CNY"), DebitCredit::Credit),
        ];

        let doc = AccountingDocument::new(
            "tenant-1",
            company_code,
            fiscal_period,
            Utc::now().naive_utc(),
            Utc::now().naive_utc(),
            "SA",
            "CNY",
            items,
            "admin",
        )
        .unwrap();

        assert_eq!(doc.status(), DocumentStatus::Draft);
        assert_eq!(doc.line_items().len(), 2);
    }

    #[test]
    fn test_validate_balance() {
        let company_code = CompanyCode::new("1000").unwrap();
        let fiscal_period = FiscalPeriod::new(2024, 1).unwrap();
        let account = AccountNumber::new("1000000001").unwrap();

        let items = vec![
            DocumentLineItem::new(1, account.clone(), Money::new(dec!(100.00), "CNY"), DebitCredit::Debit),
            DocumentLineItem::new(2, account, Money::new(dec!(50.00), "CNY"), DebitCredit::Credit),
        ];

        let doc = AccountingDocument::new(
            "tenant-1",
            company_code,
            fiscal_period,
            Utc::now().naive_utc(),
            Utc::now().naive_utc(),
            "SA",
            "CNY",
            items,
            "admin",
        )
        .unwrap();

        assert!(matches!(
            doc.validate_balance(),
            Err(AccountingDocumentError::Unbalanced { .. })
        ));
    }
}
