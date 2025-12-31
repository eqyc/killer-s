//! Materials Service - 物料管理服务
//!
//! 企业物料和采购管理服务,负责物料主数据、采购订单、库存移动等流程。
//!
//! # 主要功能
//! - 物料主数据（Material Master）管理
//! - 供应商（Vendor）管理
//! - 采购申请（Purchase Requisition）管理
//! - 采购订单（Purchase Order）管理
//! - 货物移动（Goods Movement）管理
//! - 库存查询和估值
//!
//! # 技术架构
//! - 领域驱动设计（DDD）分层架构
//! - CQRS 命令查询职责分离
//! - gRPC 服务间通信
//! - PostgreSQL 持久化

use std::net::SocketAddr;
use axum::{Router, routing::get, Json};
use serde_json::json;
use tracing::{info, error};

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

    info!("Materials Service 启动中...");

    // HTTP 服务器（Axum）- 用于健康检查
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8088));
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
    "Materials Service Ready"
}

/// 健康检查端点
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "materials-service"
    }))
}

/// 就绪检查端点
async fn readiness_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ready",
        "service": "materials-service"
    }))
}
