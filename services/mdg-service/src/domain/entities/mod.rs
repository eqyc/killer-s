//! 领域实体模块
//!
//! 实体是领域驱动设计（DDD）中具有唯一标识的对象。
//! 实体的特点：
//! - 具有唯一标识符（ID）
//! - 标识符在整个生命周期内保持不变
//! - 可以改变状态（可变）
//! - 通过标识符进行相等性比较
//!
//! 本模块包含以下实体：
//! - `BusinessPartnerRole` - 业务伙伴角色

mod business_partner_role;

pub use business_partner_role::*;
