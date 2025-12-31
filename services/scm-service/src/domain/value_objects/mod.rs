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
//! - `ForecastId` - 预测 ID
//! - `PlanningHorizon` - 计划期间（短期/中期/长期）
//! - `Quantity` - 数量和计量单位
//! - `LocationId` - 地点 ID
//! - `ProductId` - 产品 ID

mod forecast_id;
mod planning_horizon;
mod quantity;
mod location_id;
mod product_id;

pub use forecast_id::*;
pub use planning_horizon::*;
pub use quantity::*;
pub use location_id::*;
pub use product_id::*;
