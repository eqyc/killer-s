//! 分析服务 - Analytics Service
//!
//! 企业级数据分析与商业智能服务，提供实时数据分析、
//! 报表生成、KPI 监控和预测分析能力。
//!
//! # 主要功能
//! - 实时数据聚合与分析
//! - 多维度报表生成
//! - KPI 指标计算与监控
//! - 趋势分析与预测
//! - 数据可视化支持
//!
//! # 技术架构
//! - 基于 Axum 的 HTTP 服务
//! - ClickHouse 用于 OLAP 分析
//! - Redis 用于缓存加速
//! - Kafka 用于实时数据流处理

use axum::{Router, routing::get};
use std::net::SocketAddr;
use tracing::info;

/// 服务入口点
///
/// 初始化可观测性组件并启动 HTTP 服务器。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化可观测性（追踪、指标、日志）
    let obs_router = observability::init("analytics-service")?;

    // 构建应用路由
    let app = Router::new().route("/", get(root)).merge(obs_router);

    // 配置服务监听地址
    let addr = SocketAddr::from(([0, 0, 0, 0], 8081));
    info!("分析服务监听: {}", addr);

    // 启动 HTTP 服务器
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// 根端点 - 健康检查
///
/// 返回服务就绪状态，用于负载均衡器健康探测。
async fn root() -> &'static str {
    "Analytics Service Ready"
}
