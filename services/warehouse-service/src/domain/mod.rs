//! 仓库服务领域层
//!
//! 领域层是 DDD 架构的核心，包含业务逻辑和规则。
//! 本层完全独立于基础设施和应用层，确保业务逻辑的纯粹性。
//!
//! # 模块结构
//! - `value_objects` - 值对象：不可变的业务概念
//! - `aggregates` - 聚合根：业务实体的生命周期管理
//! - `entities` - 实体：有唯一标识的业务对象
//! - `repositories` - 仓储接口：数据访问契约
//! - `events` - 领域事件：业务事件定义
//! - `services` - 领域服务：跨聚合的业务逻辑

pub mod aggregates;
pub mod entities;
pub mod events;
pub mod repositories;
pub mod services;
pub mod value_objects;
