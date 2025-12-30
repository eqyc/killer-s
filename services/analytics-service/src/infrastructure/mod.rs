//! 基础设施层模块
//!
//! 提供分析服务的技术实现，包括持久化、消息传递、
//! 作业调度和外部系统集成。
//!
//! # 子模块
//! - [`external`] - 外部系统适配器，第三方服务集成
//! - [`jobs`] - 后台作业，定时任务调度
//! - [`messaging`] - 消息传递，Kafka 消费者/生产者
//! - [`persistence`] - 持久化层，数据库访问

/// 外部系统适配器模块
pub mod external;

/// 后台作业模块
pub mod jobs;

/// 消息传递模块
pub mod messaging;

/// 持久化模块
pub mod persistence;
