use axum::{Router, routing::get};
use std::net::SocketAddr;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let obs_router = observability::init("mdg-service")?;

    let app = Router::new().route("/", get(root)).merge(obs_router);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8082)); // 使用不同的端口
    info!("MDG Service listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "MDG Service Ready"
}
