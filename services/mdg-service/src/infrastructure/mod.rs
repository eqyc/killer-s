//! 基础设施层模块
//!
//! 基础设施层是 DDD 分层架构中的技术实现层。
//! 负责与外部系统、数据库、消息队列等技术组件的集成。
//!
//! # 子模块
//! - `persistence` - 数据持久化（PostgreSQL、Redis）
//! - `messaging` - 消息队列集成（Kafka、RabbitMQ）
//! - `external` - 外部服务集成
//! - `jobs` - 后台任务调度

pub mod external;
pub mod jobs;
pub mod messaging;
pub mod persistence;
