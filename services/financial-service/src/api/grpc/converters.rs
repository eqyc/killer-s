//! Proto ↔ Domain 类型转换器
//!
//! 本模块提供 Protobuf 消息与领域对象之间的转换功能。

use chrono::{DateTime, NaiveDateTime};
use prost_types::Timestamp;
use rust_decimal::Decimal;
use tonic::Status;
use uuid::Uuid;

use api_contracts::generated::killer_financial_v1 as proto;
use api_contracts::generated::killer_common_v1 as common_proto;

use crate::domain::aggregates::{
    ChartOfAccounts, GLAccount, CompanyCode, AccountingDocument,
    DocumentLineItem, AccountType, CurrencyType, DocumentStatus, DebitCredit,
};
use crate::domain::value_objects::{
    AccountId, AccountNumber, Money, FiscalPeriod,
};
use crate::application::commands::{
    CreateChartOfAccountsCommand, CreateGLAccountCommand, CreateCompanyCodeCommand,
    CreateDocumentCommand, DocumentLineItemInput,
};

// ============================================================================
// Timestamp 转换
// ============================================================================

/// 将 prost Timestamp 转换为 chrono NaiveDateTime
pub fn timestamp_to_datetime(ts: &Timestamp) -> Option<NaiveDateTime> {
    DateTime::from_timestamp(ts.seconds, ts.nanos as u32)
        .map(|dt| dt.naive_utc())
}

/// 将 chrono NaiveDateTime 转换为 prost Timestamp
pub fn datetime_to_timestamp(dt: NaiveDateTime) -> Timestamp {
    Timestamp {
        seconds: dt.and_utc().timestamp(),
        nanos: dt.and_utc().timestamp_subsec_nanos() as i32,
    }
}

// ============================================================================
// AccountType 转换
// ============================================================================

impl From<proto::AccountType> for AccountType {
    fn from(proto_type: proto::AccountType) -> Self {
        match proto_type {
            proto::AccountType::Unspecified | proto::AccountType::Asset => AccountType::Asset,
            proto::AccountType::Liability => AccountType::Liability,
            proto::AccountType::Equity => AccountType::Equity,
            proto::AccountType::Revenue => AccountType::Revenue,
            proto::AccountType::Expense => AccountType::Expense,
        }
    }
}

impl From<AccountType> for proto::AccountType {
    fn from(domain: AccountType) -> Self {
        match domain {
            AccountType::Asset => proto::AccountType::Asset,
            AccountType::Liability => proto::AccountType::Liability,
            AccountType::Equity => proto::AccountType::Equity,
            AccountType::Revenue => proto::AccountType::Revenue,
            AccountType::Expense => proto::AccountType::Expense,
        }
    }
}

// ============================================================================
// CurrencyType 转换
// ============================================================================

impl From<proto::CurrencyType> for CurrencyType {
    fn from(proto_type: proto::CurrencyType) -> Self {
        match proto_type {
            proto::CurrencyType::Unspecified | proto::CurrencyType::Local => CurrencyType::Local,
            proto::CurrencyType::Foreign => CurrencyType::Foreign,
            proto::CurrencyType::Dual => CurrencyType::Dual,
        }
    }
}

impl From<CurrencyType> for proto::CurrencyType {
    fn from(domain: CurrencyType) -> Self {
        match domain {
            CurrencyType::Local => proto::CurrencyType::Local,
            CurrencyType::Foreign => proto::CurrencyType::Foreign,
            CurrencyType::Dual => proto::CurrencyType::Dual,
        }
    }
}

// ============================================================================
// DocumentStatus 转换
// ============================================================================

impl From<DocumentStatus> for proto::DocumentStatus {
    fn from(domain: DocumentStatus) -> Self {
        match domain {
            DocumentStatus::Draft => proto::DocumentStatus::Draft,
            DocumentStatus::Posted => proto::DocumentStatus::Posted,
            DocumentStatus::Reversed => proto::DocumentStatus::Reversed,
            DocumentStatus::Cleared => proto::DocumentStatus::Cleared,
        }
    }
}

// ============================================================================
// DebitCredit 转换
// ============================================================================

impl From<proto::DebitCredit> for DebitCredit {
    fn from(proto_type: proto::DebitCredit) -> Self {
        match proto_type {
            proto::DebitCredit::Unspecified | proto::DebitCredit::Debit => DebitCredit::Debit,
            proto::DebitCredit::Credit => DebitCredit::Credit,
        }
    }
}

impl From<DebitCredit> for proto::DebitCredit {
    fn from(domain: DebitCredit) -> Self {
        match domain {
            DebitCredit::Debit => proto::DebitCredit::Debit,
            DebitCredit::Credit => proto::DebitCredit::Credit,
        }
    }
}

// ============================================================================
// Money 转换
// ============================================================================

pub fn money_to_proto(money: &Money) -> common_proto::Money {
    common_proto::Money {
        amount: money.amount().to_string(),
        currency_code: money.currency_code().to_string(),
    }
}

pub fn proto_to_money(proto: &common_proto::Money) -> Result<Money, Status> {
    let amount = proto.amount.parse::<Decimal>()
        .map_err(|_| Status::invalid_argument("无效的金额格式"))?;
    Ok(Money::new(amount, &proto.currency_code))
}

// ============================================================================
// ChartOfAccounts 转换
// ============================================================================

/// 将领域 ChartOfAccounts 转换为 Proto ChartOfAccounts
pub fn chart_of_accounts_to_proto(chart: &ChartOfAccounts) -> proto::ChartOfAccounts {
    proto::ChartOfAccounts {
        id: chart.id().to_string(),
        tenant_id: chart.tenant_id().to_string(),
        code: chart.code().to_string(),
        name: chart.name().to_string(),
        language: chart.language().to_string(),
        description: chart.description().unwrap_or("").to_string(),
        is_active: chart.is_active(),
        audit: Some(common_proto::AuditInfo {
            created_at: Some(datetime_to_timestamp(chart.created_at())),
            created_by: chart.created_by().to_string(),
            updated_at: Some(datetime_to_timestamp(chart.updated_at())),
            updated_by: chart.updated_by().to_string(),
        }),
        version: chart.version(),
    }
}

// ============================================================================
// GLAccount 转换
// ============================================================================

/// 将领域 GLAccount 转换为 Proto GLAccount
pub fn gl_account_to_proto(account: &GLAccount) -> proto::GlAccount {
    proto::GlAccount {
        id: account.id().to_string(),
        tenant_id: account.tenant_id().to_string(),
        chart_of_accounts_id: account.chart_of_accounts_id().to_string(),
        account_number: account.account_number().to_string(),
        account_name: account.account_name().to_string(),
        account_name_en: account.account_name_en().unwrap_or("").to_string(),
        account_group: account.account_group().unwrap_or("").to_string(),
        account_type: proto::AccountType::from(account.account_type()) as i32,
        parent_account_id: account.parent_account_id().map(|id| id.to_string()).unwrap_or_default(),
        level: account.level(),
        hierarchy_path: account.hierarchy_path().unwrap_or("").to_string(),
        is_header: account.is_header(),
        is_balance_sheet_account: account.is_balance_sheet_account(),
        is_pl_account: account.is_pl_account(),
        posting_allowed: account.posting_allowed(),
        line_item_display: account.line_item_display(),
        open_item_management: account.open_item_management(),
        currency_type: proto::CurrencyType::from(account.currency_type()) as i32,
        account_currency: account.account_currency().unwrap_or("").to_string(),
        exchange_rate_required: account.exchange_rate_required(),
        tax_relevant: account.tax_relevant(),
        audit: Some(common_proto::AuditInfo {
            created_at: Some(datetime_to_timestamp(account.created_at())),
            created_by: account.created_by().to_string(),
            updated_at: Some(datetime_to_timestamp(account.updated_at())),
            updated_by: account.updated_by().to_string(),
        }),
        version: account.version(),
    }
}

// ============================================================================
// CompanyCode 转换
// ============================================================================

/// 将领域 CompanyCode 转换为 Proto CompanyCode
pub fn company_code_to_proto(company_code: &CompanyCode) -> proto::CompanyCode {
    proto::CompanyCode {
        id: company_code.id().to_string(),
        tenant_id: company_code.tenant_id().to_string(),
        code: company_code.code().to_string(),
        name: company_code.name().to_string(),
        country: company_code.country().to_string(),
        currency: company_code.currency().to_string(),
        language: company_code.language().to_string(),
        fiscal_year_variant: company_code.fiscal_year_variant().to_string(),
        chart_of_accounts_code: company_code.chart_of_accounts_code().to_string(),
        address: None, // TODO: 如果 CompanyCode 有地址字段，需要转换
        field_status_variant: company_code.field_status_variant().unwrap_or("").to_string(),
        posting_period_variant: company_code.posting_period_variant().unwrap_or("").to_string(),
        audit: Some(common_proto::AuditInfo {
            created_at: Some(datetime_to_timestamp(company_code.created_at())),
            created_by: company_code.created_by().to_string(),
            updated_at: Some(datetime_to_timestamp(company_code.updated_at())),
            updated_by: company_code.updated_by().to_string(),
        }),
        version: company_code.version(),
    }
}

// ============================================================================
// DocumentLineItem 转换
// ============================================================================

fn document_line_item_to_proto(item: &DocumentLineItem) -> proto::DocumentLineItem {
    proto::DocumentLineItem {
        id: item.id().to_string(),
        line_number: item.line_number(),
        gl_account: item.gl_account().to_string(),
        amount_local: Some(money_to_proto(item.amount_local())),
        amount_document: Some(money_to_proto(item.amount_document())),
        debit_credit: proto::DebitCredit::from(item.debit_credit()) as i32,
        exchange_rate: item.exchange_rate().map(|r| r.to_string()).unwrap_or_default(),
        business_partner_id: item.business_partner_id().unwrap_or("").to_string(),
        business_partner_type: item.business_partner_type().unwrap_or("").to_string(),
        cost_center: item.cost_center().unwrap_or("").to_string(),
        profit_center: item.profit_center().unwrap_or("").to_string(),
        tax_code: item.tax_code().unwrap_or("").to_string(),
        tax_amount: item.tax_amount().map(|m| money_to_proto(&m)),
        payment_terms: item.payment_terms().unwrap_or("").to_string(),
        due_date: item.due_date().map(datetime_to_timestamp),
        clearing_document_id: item.clearing_document_id().unwrap_or("").to_string(),
        clearing_date: item.clearing_date().map(datetime_to_timestamp),
        item_text: item.item_text().unwrap_or("").to_string(),
        reference_key: item.reference_key().unwrap_or("").to_string(),
    }
}

// ============================================================================
// AccountingDocument 完整转换
// ============================================================================

/// 将领域 AccountingDocument 转换为 Proto AccountingDocument
pub fn accounting_document_to_proto(document: &AccountingDocument) -> proto::AccountingDocument {
    proto::AccountingDocument {
        id: document.id().to_string(),
        tenant_id: document.tenant_id().to_string(),
        company_code: document.company_code().to_string(),
        document_number: document.document_number().to_string(),
        fiscal_year: document.fiscal_year(),
        document_date: Some(datetime_to_timestamp(document.document_date())),
        posting_date: Some(datetime_to_timestamp(document.posting_date())),
        document_type: document.document_type().to_string(),
        reference: document.reference().unwrap_or("").to_string(),
        header_text: document.header_text().unwrap_or("").to_string(),
        currency: document.currency().to_string(),
        status: proto::DocumentStatus::from(document.status()) as i32,
        posted_at: document.posted_at().map(datetime_to_timestamp),
        posted_by: document.posted_by().unwrap_or("").to_string(),
        reversal_reason: document.reversal_reason().unwrap_or("").to_string(),
        reversed_document_id: document.reversed_document_id().map(|id| id.to_string()).unwrap_or_default(),
        reversing_document_id: document.reversing_document_id().map(|id| id.to_string()).unwrap_or_default(),
        line_items: document.line_items().iter().map(document_line_item_to_proto).collect(),
        audit: Some(common_proto::AuditInfo {
            created_at: Some(datetime_to_timestamp(document.created_at())),
            created_by: document.created_by().to_string(),
            updated_at: Some(datetime_to_timestamp(document.updated_at())),
            updated_by: document.updated_by().to_string(),
        }),
        version: document.version(),
    }
}

// ============================================================================
// Proto -> Command 转换
// ============================================================================

/// 将 CreateChartOfAccountsRequest 转换为 CreateChartOfAccountsCommand
pub fn create_chart_of_accounts_request_to_command(
    req: proto::CreateChartOfAccountsRequest,
) -> Result<CreateChartOfAccountsCommand, Status> {
    if req.code.trim().is_empty() {
        return Err(Status::invalid_argument("科目表代码不能为空"));
    }
    if req.name.trim().is_empty() {
        return Err(Status::invalid_argument("科目表名称不能为空"));
    }

    Ok(CreateChartOfAccountsCommand {
        tenant_id: req.tenant_id,
        code: req.code,
        name: req.name,
        language: req.language,
        description: if req.description.is_empty() { None } else { Some(req.description) },
        created_by: req.created_by,
    })
}

/// 将 CreateGLAccountRequest 转换为 CreateGLAccountCommand
pub fn create_gl_account_request_to_command(
    req: proto::CreateGlAccountRequest,
) -> Result<CreateGLAccountCommand, Status> {
    if req.account_number.trim().is_empty() {
        return Err(Status::invalid_argument("科目编号不能为空"));
    }
    if req.account_name.trim().is_empty() {
        return Err(Status::invalid_argument("科目名称不能为空"));
    }

    let account_type = proto::AccountType::try_from(req.account_type)
        .unwrap_or(proto::AccountType::Asset)
        .into();

    let currency_type = proto::CurrencyType::try_from(req.currency_type)
        .unwrap_or(proto::CurrencyType::Local)
        .into();

    let parent_account_id = if req.parent_account_id.is_empty() {
        None
    } else {
        Some(Uuid::parse_str(&req.parent_account_id)
            .map_err(|_| Status::invalid_argument("无效的父科目ID"))?)
    };

    Ok(CreateGLAccountCommand {
        tenant_id: req.tenant_id,
        chart_of_accounts_id: Uuid::parse_str(&req.chart_of_accounts_id)
            .map_err(|_| Status::invalid_argument("无效的科目表ID"))?,
        account_number: req.account_number,
        account_name: req.account_name,
        account_name_en: if req.account_name_en.is_empty() { None } else { Some(req.account_name_en) },
        account_group: if req.account_group.is_empty() { None } else { Some(req.account_group) },
        account_type,
        parent_account_id,
        is_header: req.is_header,
        is_balance_sheet_account: req.is_balance_sheet_account,
        is_pl_account: req.is_pl_account,
        posting_allowed: req.posting_allowed,
        line_item_display: req.line_item_display,
        open_item_management: req.open_item_management,
        currency_type,
        account_currency: if req.account_currency.is_empty() { None } else { Some(req.account_currency) },
        tax_relevant: req.tax_relevant,
        created_by: req.created_by,
    })
}

/// 将 CreateCompanyCodeRequest 转换为 CreateCompanyCodeCommand
pub fn create_company_code_request_to_command(
    req: proto::CreateCompanyCodeRequest,
) -> Result<CreateCompanyCodeCommand, Status> {
    if req.code.trim().is_empty() {
        return Err(Status::invalid_argument("公司代码不能为空"));
    }
    if req.name.trim().is_empty() {
        return Err(Status::invalid_argument("公司名称不能为空"));
    }

    Ok(CreateCompanyCodeCommand {
        tenant_id: req.tenant_id,
        code: req.code,
        name: req.name,
        country: req.country,
        currency: req.currency,
        language: req.language,
        fiscal_year_variant: req.fiscal_year_variant,
        chart_of_accounts_code: req.chart_of_accounts_code,
        created_by: req.created_by,
    })
}

/// 将 CreateDocumentRequest 转换为 CreateDocumentCommand
pub fn create_document_request_to_command(
    req: proto::CreateDocumentRequest,
) -> Result<CreateDocumentCommand, Status> {
    let document_date = req.document_date
        .as_ref()
        .and_then(timestamp_to_datetime)
        .ok_or_else(|| Status::invalid_argument("凭证日期不能为空"))?;

    let posting_date = req.posting_date
        .as_ref()
        .and_then(timestamp_to_datetime)
        .ok_or_else(|| Status::invalid_argument("过账日期不能为空"))?;

    let line_items = req.line_items
        .into_iter()
        .map(|item| {
            let amount = item.amount
                .as_ref()
                .ok_or_else(|| Status::invalid_argument("行项目金额不能为空"))?;

            let money = proto_to_money(amount)?;

            let debit_credit = proto::DebitCredit::try_from(item.debit_credit)
                .unwrap_or(proto::DebitCredit::Debit)
                .into();

            Ok(DocumentLineItemInput {
                gl_account: item.gl_account,
                amount: money,
                debit_credit,
                business_partner_id: if item.business_partner_id.is_empty() { None } else { Some(item.business_partner_id) },
                business_partner_type: if item.business_partner_type.is_empty() { None } else { Some(item.business_partner_type) },
                cost_center: if item.cost_center.is_empty() { None } else { Some(item.cost_center) },
                profit_center: if item.profit_center.is_empty() { None } else { Some(item.profit_center) },
                tax_code: if item.tax_code.is_empty() { None } else { Some(item.tax_code) },
                payment_terms: if item.payment_terms.is_empty() { None } else { Some(item.payment_terms) },
                due_date: item.due_date.as_ref().and_then(timestamp_to_datetime),
                item_text: if item.item_text.is_empty() { None } else { Some(item.item_text) },
                reference_key: if item.reference_key.is_empty() { None } else { Some(item.reference_key) },
            })
        })
        .collect::<Result<Vec<_>, Status>>()?;

    Ok(CreateDocumentCommand {
        tenant_id: req.tenant_id,
        company_code: req.company_code,
        document_date,
        posting_date,
        document_type: req.document_type,
        reference: if req.reference.is_empty() { None } else { Some(req.reference) },
        header_text: if req.header_text.is_empty() { None } else { Some(req.header_text) },
        currency: req.currency,
        line_items,
        created_by: req.created_by,
    })
}
