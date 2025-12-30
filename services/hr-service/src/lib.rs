//! HR 服务库
//!
//! 基于 DDD 分层架构的人力资源管理服务
//! - domain: 领域层 - 员工、组织、薪酬等核心业务逻辑
//! - application: 应用层 - 业务用例编排
//! - infrastructure: 基础设施层 - 数据持久化、消息传递等
//! - api: API 层 - gRPC 和 REST 接口

pub mod api;
pub mod application;
pub mod config;
pub mod domain;
pub mod infrastructure;
