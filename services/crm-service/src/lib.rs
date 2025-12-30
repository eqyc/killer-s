//! CRM 服务核心库
//!
//! 本服务采用 DDD 分层架构：
//! - domain: 领域层，包含业务核心逻辑（聚合根、实体、值对象、仓储接口等）
//! - application: 应用层，编排业务用例（命令、查询、应用服务）
//! - infrastructure: 基础设施层，实现技术细节（数据持久化、消息队列、外部适配器等）
//! - api: API 层，对外暴露接口（gRPC、REST）
//! - config: 配置模块，管理服务配置和特性开关

pub mod api;
pub mod application;
pub mod config;
pub mod domain;
pub mod infrastructure;
