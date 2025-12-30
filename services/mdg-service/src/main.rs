//! MDG 服务 - 主数据治理服务
//!
//! 企业主数据管理服务，负责核心主数据的统一管理。
//!
//! # 主要功能
//! - 业务伙伴（Business Partner）管理
//! - 物料（Material）管理（待实现）
//! - 主数据质量治理
//!
//! # 技术架构
//! - 领域驱动设计（DDD）分层架构
//! - CQRS 命令查询职责分离
//! - gRPC 服务间通信
//! - PostgreSQL 持久化

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{Router, routing::get};
use tracing::{info, error};

use mdg_service::api::grpc::{self, GrpcServerConfig};
use mdg_service::config::settings::Settings;
use mdg_service::infrastructure::persistence::postgres::{
    create_pool, run_migrations, PostgresBusinessPartnerRepository, PostgresBpNumberGenerator,
};

/// 服务入口点
///
/// 初始化并启动 HTTP 和 gRPC 双协议服务器。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化可观测性（追踪、指标）
    let obs_router = observability::init("mdg-service")?;

    // 从环境变量加载配置
    let settings = load_settings();

    // 初始化 PostgreSQL 连接池
    let pool = create_pool(&settings.database_url).await?;
    info!("PostgreSQL 连接池已创建");

    // 执行数据库迁移
    if let Err(e) = run_migrations(&pool).await {
        error!("数据库迁移失败: {}", e);
        // 继续运行 - 迁移可能已经执行过
    }

    // 创建仓储实例
    let bp_repository: Arc<dyn mdg_service::domain::repositories::BusinessPartnerRepository> =
        Arc::new(PostgresBusinessPartnerRepository::new(pool.clone()));
    let bp_number_generator: Arc<dyn mdg_service::domain::repositories::BpNumberGenerator> =
        Arc::new(PostgresBpNumberGenerator::new(pool.clone()));

    // HTTP 服务器（Axum）- 用于健康检查和 REST API
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8082));
    let app = Router::new()
        .route("/", get(root))
        .merge(obs_router);

    // gRPC 服务器（Tonic）- 用于业务操作
    let grpc_config = GrpcServerConfig {
        addr: "0.0.0.0:50052".parse().unwrap(),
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
        grpc::serve(grpc_config, bp_repository, bp_number_generator).await?;
        Ok::<_, anyhow::Error>(())
    });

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
        "postgres://postgres:postgres@localhost:5432/erp_mdg".to_string()
    });

    let kafka_brokers = std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| {
        "localhost:9092".to_string()
    });

    Settings {
        database_url,
        kafka_brokers,
    }
}

/// 根端点
async fn root() -> &'static str {
    "MDG Service Ready"
}
