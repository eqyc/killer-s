//! 领域层模块
//!
//! 领域层是 DDD 架构的核心，包含业务逻辑和规则。
//! 本层完全独立于基础设施和应用层，确保业务逻辑的纯粹性。
//!
//! ## 模块结构
//!
//! - `value_objects` - 值对象：不可变的领域概念
//! - `aggregates` - 聚合根：领域实体的根，维护一致性边界
//! - `repositories` - 仓储接口：数据访问契约
//! - `events` - 领域事件：捕获业务过程中的重要事件
//! - `services` - 领域服务：跨聚合的业务逻辑
//! - `entities` - 实体：具有唯一标识的领域对象

pub mod value_objects;
pub mod aggregates;
pub mod repositories;
pub mod events;
pub mod services;
pub mod entities;
