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
//! - `SalesOrderId` - 销售订单唯一标识符
//! - `OrderNumber` - 人类可读的订单编号
//! - `Money` - 货币金额（高精度）
//! - `Quantity` - 数量及计量单位
//! - `PricingCondition` - 定价条件
//! - `OrderPartner` - 订单合作伙伴
//! - `Incoterms` - 国际贸易条款

mod sales_order_id;
mod order_number;
mod money;
mod quantity;
mod pricing;
mod partner;
mod incoterms;

pub use sales_order_id::*;
pub use order_number::*;
pub use money::*;
pub use quantity::*;
pub use pricing::*;
pub use partner::*;
pub use incoterms::*;
