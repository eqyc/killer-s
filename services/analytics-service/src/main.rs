use axum::{Router, routing::get};
use std::net::SocketAddr;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 初始化 Observability
    let obs_router = observability::init("analytics-service")?;

    // 2. 构建应用 Router
    let app = Router::new().route("/", get(root)).merge(obs_router);

    // 3. 启动服务
    let addr = SocketAddr::from(([0, 0, 0, 0], 8081));
    info!("Analytics Service listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Analytics Service Ready"
}
