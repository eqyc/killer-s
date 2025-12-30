//! CQRS 命令模块
//!
//! 本模块包含所有修改业务伙伴状态的命令。
//! 遵循 CQRS 模式，命令负责写操作，与查询分离。
//!
//! # 命令列表
//! - `CreateBusinessPartnerCommand` - 创建新的业务伙伴
//! - `ChangeBusinessPartnerStatusCommand` - 变更业务伙伴状态
//! - `AddBusinessPartnerRoleCommand` - 添加角色
//! - `AddBusinessPartnerAddressCommand` - 添加地址
//! - `AddBusinessPartnerBankAccountCommand` - 添加银行账户

mod create_business_partner;
mod change_status;
mod add_role;
mod add_address;
mod add_bank_account;

pub use create_business_partner::*;
pub use change_status::*;
pub use add_role::*;
pub use add_address::*;
pub use add_bank_account::*;
