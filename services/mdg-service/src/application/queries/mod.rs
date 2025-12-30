//! CQRS 查询模块
//!
//! 本模块包含所有读取业务伙伴数据的查询。
//! 遵循 CQRS 模式，查询负责读操作，与命令分离。
//!
//! # 查询列表
//! - `GetBusinessPartnerByIdQuery` - 按 ID 查询业务伙伴
//! - `GetBusinessPartnerByNumberQuery` - 按编号查询业务伙伴
//! - `ListBusinessPartnersQuery` - 列表查询（支持过滤、分页）
//! - `SearchBusinessPartnersQuery` - 全文搜索
//! - `CountBusinessPartnersQuery` - 统计查询

mod get_business_partner;
mod list_business_partners;

pub use get_business_partner::*;
pub use list_business_partners::*;
