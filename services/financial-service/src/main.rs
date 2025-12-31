//! Financial Service - 财务会计服务
//!
//! 企业财务会计管理服务,负责财务核算和会计管理流程。
//!
//! # 主要功能
//! - 科目表（Chart of Accounts）管理
//! - 总账科目（GL Accounts）管理
//! - 公司代码（Company Code）管理
//! - 会计凭证（Accounting Documents）管理
//! - 会计期间（Fiscal Periods）管理
//! - 余额查询和报表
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

use financial_service::api::grpc::{self, GrpcServerConfig};
use financial_service::config::settings::Settings;
use financial_service::infrastructure::persistence::postgres::{
    create_pool, run_migrations,
    PostgresChartOfAccountsRepository,
    PostgresGLAccountRepository,
    PostgresCompanyCodeRepository,
    PostgresDocumentRepository,
};

/// 服务入口点
///
/// 初始化并启动 HTTP 和 gRPC 双协议服务器。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化可观测性（追踪、指标）
    let obs_router = observability::init("financial-service")?;

    // 从环境变量加载配置
    let settings = load_settings();

    info!("Financial Service 启动中...");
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
    let chart_of_accounts_repo: Arc<dyn financial_service::domain::repositories::ChartOfAccountsRepository> =
        Arc::new(PostgresChartOfAccountsRepository::new(pool.clone()));
    let gl_account_repo: Arc<dyn financial_service::domain::repositories::GLAccountRepository> =
        Arc::new(PostgresGLAccountRepository::new(pool.clone()));
    let company_code_repo: Arc<dyn financial_service::domain::repositories::CompanyCodeRepository> =
        Arc::new(PostgresCompanyCodeRepository::new(pool.clone()));
    let document_repo: Arc<dyn financial_service::domain::repositories::DocumentRepository> =
        Arc::new(PostgresDocumentRepository::new(pool.clone()));

    info!("仓储实例已创建");

    // HTTP 服务器（Axum）- 用于健康检查和 REST API
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8086));
    let app = Router::new()
        .route("/", get(root))
        .route("/ready", get(readiness_check))
        .merge(obs_router);  // obs_router 已包含 /health 和 /metrics

    // gRPC 服务器（Tonic）- 用于业务操作
    let grpc_config = GrpcServerConfig {
        addr: "0.0.0.0:50056".parse().unwrap(),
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
            chart_of_accounts_repo,
            gl_account_repo,
            company_code_repo,
            document_repo,
        ).await?;
        Ok::<_, anyhow::Error>(())
    });

    info!("Financial Service 已启动");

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
        "postgres://postgres:postgres@localhost:5432/erp_financial".to_string()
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
    "Financial Service Ready"
}

/// 就绪检查端点
async fn readiness_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ready",
        "service": "financial-service"
    }))
}
