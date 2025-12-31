//! 聚合根模块
//!
//! 聚合根是领域驱动设计（DDD）中的核心概念。
//! 聚合根的特点：
//! - 是聚合的根实体，负责维护聚合内的一致性
//! - 拥有全局唯一标识
//! - 是外部访问聚合的唯一入口
//! - 负责执行业务规则和验证
//!
//! 本模块包含以下聚合根：
//! - `DemandForecast` - 需求预测聚合根
//! - `SOPPlan` - S&OP 计划聚合根
//! - `InventoryPolicy` - 库存策略聚合根
//! - `PlannedOrder` - 计划订单聚合根
//! - `SupplyChainAlert` - 供应链预警聚合根

mod demand_forecast;
mod sop_plan;
mod inventory_policy;
mod planned_order;
mod supply_chain_alert;

pub use demand_forecast::*;
pub use sop_plan::*;
pub use inventory_policy::*;
pub use planned_order::*;
pub use supply_chain_alert::*;
