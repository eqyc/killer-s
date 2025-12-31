//! 领域聚合根模块
//!
//! 聚合根是领域驱动设计（DDD）中的核心概念。
//! 聚合根的特点：
//! - 是聚合的入口点
//! - 保证聚合内的一致性
//! - 封装业务规则和不变式
//! - 发布领域事件
//!
//! 本模块包含以下聚合根：
//! - `ChartOfAccounts` - 科目表聚合根
//! - `GLAccount` - 总账科目聚合根
//! - `CompanyCode` - 公司代码聚合根
//! - `AccountingDocument` - 会计凭证聚合根

mod chart_of_accounts;
mod gl_account;
mod company_code;
mod accounting_document;

pub use chart_of_accounts::*;
pub use gl_account::*;
pub use company_code::*;
pub use accounting_document::*;
