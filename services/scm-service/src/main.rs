//! SCM Service - 供应链管理服务
//!
//! 企业供应链计划和优化服务，基于 SAP IBP (Integrated Business Planning) 设计。
//!
//! # 主要功能
//! - 需求计划（Demand Planning）- 统计预测、机器学习预测
//! - S&OP 计划（Sales & Operations Planning）- 综合计划和模拟
//! - 库存优化（Inventory Optimization）- 多级库存优化、安全库存计算
//! - 供应计划（Supply Planning）- 启发式和优化器
//! - ATP 检查（Available-to-Promise）- 可承诺量检查和分配
//! - 供应链协作（Supply Chain Collaboration）- 供应商协作
//! - 供应链可视化（Supply Chain Visibility）- 预警和 KPI
//!
//! # 技术架构
//! - 领域驱动设计（DDD）分层架构
//! - CQRS 命令查询职责分离
//! - gRPC 服务间通信
//! - PostgreSQL 持久化
//! - 时间序列数据优化

use std::net::SocketAddr;
use axum::{Router, routing::get, Json};
use serde_json::json;
use tracing::info;

/// 服务入口点
///
/// 初始化并启动 HTTP 服务器（gRPC 服务待实现）
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化追踪
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    info!("SCM Service 启动中...");

    // HTTP 服务器（Axum）- 用于健康检查
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8089));
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check));

    info!("HTTP 服务器监听: {}", http_addr);
    let listener = tokio::net::TcpListener::bind(http_addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// 根端点
async fn root() -> &'static str {
    "SCM Service Ready"
}

/// 健康检查端点
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "scm-service"
    }))
}

/// 就绪检查端点
async fn readiness_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ready",
        "service": "scm-service"
    }))
}
