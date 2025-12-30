//! 配置模块
//!
//! 管理 API 网关的配置项，包括数据库连接、
//! 消息队列配置和功能开关。
//!
//! # 子模块
//! - [`feature_flags`] - 功能开关，控制特性启用
//! - [`settings`] - 服务配置，环境变量绑定

/// 功能开关 - 动态特性控制
pub mod feature_flags;

/// 服务配置 - 环境配置管理
pub mod settings;
