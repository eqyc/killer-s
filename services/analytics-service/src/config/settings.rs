//! 服务配置
//!
//! 定义分析服务的配置结构，支持从环境变量加载。

use serde::Deserialize;

/// 服务配置
///
/// 包含服务运行所需的所有配置项，
/// 支持通过环境变量或配置文件加载。
///
/// # 配置项
/// - `database_url` - PostgreSQL 数据库连接字符串
/// - `kafka_brokers` - Kafka 消息代理地址列表
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// 数据库连接 URL
    ///
    /// 格式: `postgres://user:password@host:port/database`
    pub database_url: String,

    /// Kafka 代理地址
    ///
    /// 多个地址用逗号分隔，如: `broker1:9092,broker2:9092`
    pub kafka_brokers: String,
}

impl Default for Settings {
    /// 创建默认配置
    ///
    /// 使用本地开发环境的默认值。
    fn default() -> Self {
        Self {
            database_url: format!(
                "postgres://{}:password@localhost:5432/{}",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_NAME")
            ),
            kafka_brokers: "localhost:9092".into(),
        }
    }
}
