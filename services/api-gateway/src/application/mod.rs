//! 应用层模块
//!
//! 本模块采用 CQRS（命令查询职责分离）模式。
//!
//! # 子模块
//! - [`commands`] - 命令处理器
//! - [`queries`] - 查询处理器
//! - [`services`] - 应用服务

/// 命令模块
pub mod commands;

/// 查询模块
pub mod queries;

/// 应用服务模块
pub mod services;
