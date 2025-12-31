//! CQRS 查询模块
//!
//! 本模块包含所有财务数据的查询操作。
//! 遵循 CQRS 模式，查询负责读操作，与命令分离。
//!
//! # 查询列表
//!
//! ## 科目表相关
//! - `GetChartOfAccountsByIdQuery` - 按 ID 查询科目表
//! - `GetChartOfAccountsByCodeQuery` - 按代码查询科目表
//! - `ListChartOfAccountsQuery` - 列表查询科目表
//!
//! ## 总账科目相关
//! - `GetGLAccountByIdQuery` - 按 ID 查询总账科目
//! - `GetGLAccountByNumberQuery` - 按科目编号查询总账科目
//! - `ListGLAccountsQuery` - 列表查询总账科目
//! - `GetGLAccountBalanceQuery` - 查询科目余额
//!
//! ## 公司代码相关
//! - `GetCompanyCodeByIdQuery` - 按 ID 查询公司代码
//! - `GetCompanyCodeByCodeQuery` - 按代码查询公司代码
//! - `ListCompanyCodesQuery` - 列表查询公司代码
//!
//! ## 会计凭证相关
//! - `GetDocumentByIdQuery` - 按 ID 查询会计凭证
//! - `GetDocumentByNumberQuery` - 按凭证编号查询会计凭证
//! - `ListDocumentsQuery` - 列表查询会计凭证

mod get_chart_of_accounts;
mod list_chart_of_accounts;
mod get_gl_account;
mod list_gl_accounts;
mod get_company_code;
mod list_company_codes;
mod get_document;
mod list_documents;
mod get_gl_account_balance;

pub use get_chart_of_accounts::*;
pub use list_chart_of_accounts::*;
pub use get_gl_account::*;
pub use list_gl_accounts::*;
pub use get_company_code::*;
pub use list_company_codes::*;
pub use get_document::*;
pub use list_documents::*;
pub use get_gl_account_balance::*;
