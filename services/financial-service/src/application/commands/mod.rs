//! CQRS 命令模块
//!
//! 本模块包含所有修改财务数据状态的命令。
//! 遵循 CQRS 模式，命令负责写操作，与查询分离。
//!
//! # 命令列表
//!
//! ## 科目表相关
//! - `CreateChartOfAccountsCommand` - 创建科目表
//!
//! ## 总账科目相关
//! - `CreateGLAccountCommand` - 创建总账科目
//! - `UpdateGLAccountCommand` - 更新总账科目
//!
//! ## 公司代码相关
//! - `CreateCompanyCodeCommand` - 创建公司代码
//! - `UpdateCompanyCodeCommand` - 更新公司代码
//!
//! ## 会计凭证相关
//! - `CreateDocumentCommand` - 创建会计凭证
//! - `PostDocumentCommand` - 过账凭证
//! - `ReverseDocumentCommand` - 冲销凭证
//! - `ClearDocumentsCommand` - 清账

mod create_chart_of_accounts;
mod create_gl_account;
mod update_gl_account;
mod create_company_code;
mod update_company_code;
mod create_document;
mod post_document;
mod reverse_document;
mod clear_documents;

pub use create_chart_of_accounts::*;
pub use create_gl_account::*;
pub use update_gl_account::*;
pub use create_company_code::*;
pub use update_company_code::*;
pub use create_document::*;
pub use post_document::*;
pub use reverse_document::*;
pub use clear_documents::*;
