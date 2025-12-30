//! 持久化模块
//!
//! 提供 API 网关的数据持久化实现。
//!
//! # 子模块
//! - [`postgres`] - PostgreSQL 存储
//! - [`redis`] - Redis 缓存

/// PostgreSQL 存储
pub mod postgres;

/// Redis 缓存
pub mod redis;
