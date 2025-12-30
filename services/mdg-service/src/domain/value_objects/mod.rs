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
//! - `BusinessPartnerId` - 业务伙伴唯一标识符
//! - `BpNumber` - 人类可读的业务伙伴编号
//! - `Address` - 地址信息
//! - `ContactInfo` - 联系方式
//! - `BankAccount` - 银行账户
//! - `TaxInfo` - 税务信息

mod business_partner_id;
mod bp_number;
mod address;
mod contact_info;
mod bank_account;
mod tax_info;

pub use business_partner_id::*;
pub use bp_number::*;
pub use address::*;
pub use contact_info::*;
pub use bank_account::*;
pub use tax_info::*;
