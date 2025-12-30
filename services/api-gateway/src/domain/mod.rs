//! 领域层模块
//!
//! API 网关的核心业务逻辑层。
//! 虽然网关主要是技术组件，但仍可包含路由规则等领域概念。
//!
//! # 子模块
//! - [`aggregates`] - 聚合根
//! - [`entities`] - 实体
//! - [`events`] - 领域事件
//! - [`repositories`] - 仓储接口
//! - [`services`] - 领域服务
//! - [`value_objects`] - 值对象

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
