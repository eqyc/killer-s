//! 领域值对象模块
//!
//! 值对象是领域驱动设计（DDD）中的核心概念之一。
//! 值对象的特点：
//! - 不可变（Immutable）
//! - 通过值相等性比较（而非引用）
//! - 没有独立的生命周期
//! - 可以自由替换
//!
//! 本模块包含以下值对象：
//! - `AccountId` - 科目 ID
//! - `AccountNumber` - 科目编号
//! - `CompanyCode` - 公司代码
//! - `DocumentNumber` - 凭证编号
//! - `FiscalPeriod` - 会计期间
//! - `Money` - 货币金额（高精度）

mod account_id;
mod account_number;
mod company_code;
mod document_number;
mod fiscal_period;
mod money;

pub use account_id::*;
pub use account_number::*;
pub use company_code::*;
pub use document_number::*;
pub use fiscal_period::*;
pub use money::*;
