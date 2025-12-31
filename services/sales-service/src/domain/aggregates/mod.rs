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
//! - `SalesOrder` - 销售订单聚合根
//! - `Quotation` - 报价单聚合根

mod sales_order;
mod quotation;

pub use sales_order::*;
pub use quotation::*;
