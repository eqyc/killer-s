//! SCM 服务配置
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
    /// 时间序列数据库连接（可选，用于高性能预测数据存储）
    pub timeseries_db_url: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            database_url: "postgres://postgres:password@localhost:5432/erp_scm".into(),
            kafka_brokers: "localhost:9092".into(),
            timeseries_db_url: None,
        }
    }
}
