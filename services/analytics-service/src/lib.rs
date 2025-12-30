//! 分析服务库
//!
//! 本模块采用领域驱动设计（DDD）分层架构，
//! 提供企业级数据分析与商业智能能力。
//!
//! # 模块结构
//! - [`api`] - API 层，提供 gRPC 和 REST 接口
//! - [`application`] - 应用层，实现 CQRS 命令查询
//! - [`config`] - 配置模块，管理服务配置
//! - [`domain`] - 领域层，核心业务逻辑
//! - [`infrastructure`] - 基础设施层，外部系统集成

/// API 层 - 外部接口
pub mod api;

/// 应用层 - 用例编排
pub mod application;

/// 配置模块 - 服务配置管理
pub mod config;

/// 领域层 - 核心业务逻辑
pub mod domain;

/// 基础设施层 - 技术实现
pub mod infrastructure;
