//! 基础设施层模块
//!
//! 提供 API 网关的技术实现。
//!
//! # 子模块
//! - [`external`] - 外部系统适配器
//! - [`jobs`] - 后台作业
//! - [`messaging`] - 消息传递
//! - [`persistence`] - 持久化层

/// 外部系统适配器模块
pub mod external;

/// 后台作业模块
pub mod jobs;

/// 消息传递模块
pub mod messaging;

/// 持久化模块
pub mod persistence;
