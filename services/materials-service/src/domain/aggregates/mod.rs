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
//! - `Material` - 物料主数据
//! - `Vendor` - 供应商主数据
//! - `PurchaseOrder` - 采购订单
//! - `PurchaseRequisition` - 采购申请
//! - `GoodsMovement` - 货物移动

mod material;
mod vendor;
mod purchase_order;
mod purchase_requisition;
mod goods_movement;

pub use material::*;
pub use vendor::*;
pub use purchase_order::*;
pub use purchase_requisition::*;
pub use goods_movement::*;
