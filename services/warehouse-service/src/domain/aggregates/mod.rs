//! 仓库服务聚合根模块
//!
//! 聚合根是领域驱动设计中的核心概念，用于维护业务不变式。
//! 每个聚合根代表一个业务概念的完整生命周期管理。
//!
//! # 主要聚合根
//! - `Warehouse` - 仓库管理
//! - `HandlingUnit` - 处理单元管理
//! - `InboundDelivery` - 入库交货管理
//! - `OutboundDelivery` - 出库交货管理
//! - `WarehouseOrder` - 仓库订单管理

pub mod handling_unit;
pub mod inbound_delivery;
pub mod outbound_delivery;
pub mod warehouse;
pub mod warehouse_order;

pub use handling_unit::{
    HUPackItem, HandlingUnit, HandlingUnitError, HandlingUnitStatus, HandlingUnitType,
};
pub use inbound_delivery::{DeliveryItem, DeliveryStatus, InboundDelivery, InboundDeliveryError};
pub use outbound_delivery::{OutboundDelivery, OutboundDeliveryError};
pub use warehouse::{
    StorageBin, StorageBinCode as StorageBinCodeEnum, StorageSection, StorageType,
    StorageTypeCode, Warehouse, WarehouseError, WarehouseType,
};
pub use warehouse_order::{
    WarehouseOrder, WarehouseOrderError, WarehouseTask, WarehouseTaskStatus,
};
