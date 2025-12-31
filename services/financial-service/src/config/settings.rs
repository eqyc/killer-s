//! 财务服务配置
//!
//! 从环境变量加载服务配置参数

use serde::Deserialize;

/// 服务配置
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// PostgreSQL 数据库连接字符串
    pub database_url: String,
    /// Kafka 代理地址列表
    pub kafka_brokers: String,
}

impl Default for Settings {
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
