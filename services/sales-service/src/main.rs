//! Sales Service - 销售服务
//!
//! 企业销售管理服务，负责订单到现金（Order-to-Cash）流程。
//!
//! # 主要功能
//! - 销售订单（Sales Order）管理
//! - 报价单（Quotation）管理
//! - 信用检查与放行
//! - 定价与折扣
//! - ATP 可用性检查
//!
//! # 技术架构
//! - 领域驱动设计（DDD）分层架构
//! - CQRS 命令查询职责分离
//! - gRPC 服务间通信
//! - PostgreSQL 持久化

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{Router, routing::get, Json};
use serde_json::json;
use tracing::{info, error};

use sales_service::api::grpc::{self, GrpcServerConfig};
use sales_service::config::settings::Settings;
use sales_service::infrastructure::persistence::postgres::{
    create_pool, run_migrations, PostgresSalesOrderRepository, PostgresOrderNumberGenerator,
};
use sales_service::infrastructure::persistence::memory::{
    InMemoryQuotationRepository, InMemoryQuotationNumberGenerator,
};

/// 服务入口点
///
/// 初始化并启动 HTTP 和 gRPC 双协议服务器。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化可观测性（追踪、指标）
    let obs_router = observability::init("sales-service")?;

    // 从环境变量加载配置
    let settings = load_settings();

    info!("Sales Service 启动中...");
    info!("数据库: {}", mask_password(&settings.database_url));

    // 初始化 PostgreSQL 连接池
    let pool = create_pool(&settings.database_url).await?;
    info!("PostgreSQL 连接池已创建");

    // 执行数据库迁移
    if let Err(e) = run_migrations(&pool).await {
        error!("数据库迁移失败: {}", e);
        // 继续运行 - 迁移可能已经执行过
    }

    // 创建仓储实例
    let so_repository: Arc<dyn sales_service::domain::repositories::SalesOrderRepository> =
        Arc::new(PostgresSalesOrderRepository::new(pool.clone()));
    let order_number_generator: Arc<dyn sales_service::domain::repositories::OrderNumberGenerator> =
        Arc::new(PostgresOrderNumberGenerator::new(pool.clone()));

    // 报价单仓储（使用内存实现，生产环境应使用 PostgreSQL）
    let quotation_repository: Arc<dyn sales_service::domain::repositories::QuotationRepository> =
        Arc::new(InMemoryQuotationRepository::new());
    let quotation_number_generator: Arc<dyn sales_service::domain::repositories::QuotationNumberGenerator> =
        Arc::new(InMemoryQuotationNumberGenerator::new());

    info!("仓储实例已创建");

    // HTTP 服务器（Axum）- 用于健康检查和 REST API
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8083));
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .merge(obs_router);

    // gRPC 服务器（Tonic）- 用于业务操作
    let grpc_config = GrpcServerConfig {
        addr: "0.0.0.0:50053".parse().unwrap(),
    };

    // 并发启动两个服务器
    let http_server = tokio::spawn(async move {
        info!("HTTP 服务器监听: {}", http_addr);
        let listener = tokio::net::TcpListener::bind(http_addr).await?;
        axum::serve(listener, app).await?;
        Ok::<_, anyhow::Error>(())
    });

    let grpc_server = tokio::spawn(async move {
        info!("gRPC 服务器监听: {}", grpc_config.addr);
        grpc::serve(
            grpc_config,
            so_repository,
            order_number_generator,
            quotation_repository,
            quotation_number_generator,
        ).await?;
        Ok::<_, anyhow::Error>(())
    });

    info!("Sales Service 已启动");

    // 等待任一服务器退出
    tokio::select! {
        result = http_server => {
            if let Err(e) = result {
                error!("HTTP 服务器错误: {}", e);
            }
        }
        result = grpc_server => {
            if let Err(e) = result {
                error!("gRPC 服务器错误: {}", e);
            }
        }
    }

    Ok(())
}

/// 从环境变量加载配置
///
/// # 环境变量
/// - `DATABASE_URL` - PostgreSQL 连接字符串
/// - `KAFKA_BROKERS` - Kafka 代理地址
fn load_settings() -> Settings {
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://postgres:postgres@localhost:5432/erp_sales".to_string()
    });

    let kafka_brokers = std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| {
        "localhost:9092".to_string()
    });

    Settings {
        database_url,
        kafka_brokers,
    }
}

/// 掩盖数据库密码
fn mask_password(url: &str) -> String {
    if let Some(at_pos) = url.find('@') {
        if let Some(colon_pos) = url[..at_pos].rfind(':') {
            let prefix = &url[..colon_pos + 1];
            let suffix = &url[at_pos..];
            return format!("{}****{}", prefix, suffix);
        }
    }
    url.to_string()
}

/// 根端点
async fn root() -> &'static str {
    "Sales Service Ready"
}

/// 健康检查端点
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "sales-service",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

/// 就绪检查端点
async fn readiness_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ready",
        "service": "sales-service"
    }))
}
