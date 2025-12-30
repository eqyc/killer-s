//! 持久化模块
//!
//! 提供数据持久化的具体实现。
//!
//! # 支持的存储后端
//! - `postgres` - PostgreSQL 关系型数据库
//! - `redis` - Redis 缓存与分布式锁

pub mod postgres;
pub mod redis;
