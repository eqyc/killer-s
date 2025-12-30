//! 领域层模块
//!
//! 分析服务的核心业务逻辑层，包含领域模型和业务规则。
//! 采用领域驱动设计（DDD）战术模式。
//!
//! # 子模块
//! - [`aggregates`] - 聚合根，业务一致性边界
//! - [`entities`] - 实体，具有唯一标识的领域对象
//! - [`events`] - 领域事件，业务状态变更通知
//! - [`repositories`] - 仓储接口，持久化抽象
//! - [`services`] - 领域服务，跨聚合业务逻辑
//! - [`value_objects`] - 值对象，不可变领域概念

/// 聚合根模块
pub mod aggregates;

/// 实体模块
pub mod entities;

/// 领域事件模块
pub mod events;

/// 仓储接口模块
pub mod repositories;

/// 领域服务模块
pub mod services;

/// 值对象模块
pub mod value_objects;
