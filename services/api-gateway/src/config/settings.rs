//! 服务配置
//!
//! 定义 API 网关的配置结构，支持从环境变量加载。

use serde::Deserialize;

/// 服务配置
///
/// 包含服务运行所需的所有配置项。
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// 数据库连接 URL
    pub database_url: String,

    /// Kafka 代理地址
    pub kafka_brokers: String,
}

impl Default for Settings {
    /// 创建默认配置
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
