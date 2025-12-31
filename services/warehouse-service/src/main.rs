//! Warehouse Service - 仓库管理服务
//!
//! 企业仓库管理服务，基于 SAP EWM (Extended Warehouse Management) 设计。
//!
//! # 主要功能
//! - 仓库结构管理 - 仓库、存储类型、存储区域、仓位
//! - 处理单元管理 - HU 创建、打包、解包、嵌套
//! - 入库管理 - 入库交货、收货确认、上架
//! - 出库管理 - 出库交货、拣货、打包、发货
//! - 仓库任务 - 仓库订单、任务确认、移库
//! - 波次管理 - 波次创建、释放、执行
//! - 库存管理 - 库存查询、调整、转移
//! - 物理盘点 - 盘点创建、盘点、差异过账
//! - 资源管理 - 叉车、拣货员、传送带
//! - 增值服务 - 贴标、重新包装
//! - 场院管理 - 车辆进出管理
//! - 存储策略 - 上架策略、出库策略、补货策略
//! - 槽位管理 - 槽位优化推荐
//! - 跨库转移 - Cross-Docking
//! - 劳动力管理 - 工时记录、绩效分析
//! - 运输集成 - 运输单元、货运单
//! - 套件管理 - Kit to Stock/Order
//!
//! # 技术架构
//! - 领域驱动设计（DDD）分层架构
//! - CQRS 命令查询职责分离
//! - gRPC 服务间通信
//! - PostgreSQL 持久化
//! - Kafka 事件发布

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

    info!("Warehouse Service 启动中...");

    // HTTP 服务器（Axum）- 用于健康检查
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8090));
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
    "Warehouse Service Ready"
}

/// 健康检查端点
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "warehouse-service"
    }))
}

/// 就绪检查端点
async fn readiness_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ready",
        "service": "warehouse-service"
    }))
}
