//! 持久化模块
//!
//! 提供分析服务的数据持久化实现，
//! 支持多种存储后端以满足不同场景需求。
//!
//! # 子模块
//! - [`clickhouse`] - ClickHouse OLAP 数据库，用于大数据分析
//! - [`postgres`] - PostgreSQL 关系数据库，用于元数据存储
//! - [`redis`] - Redis 缓存，用于查询结果缓存

/// ClickHouse OLAP 分析数据库
pub mod clickhouse;

/// PostgreSQL 关系数据库
pub mod postgres;

/// Redis 缓存服务
pub mod redis;
