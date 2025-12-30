//! 质量管理服务主入口
//!
//! 启动质量管理微服务,初始化日志、配置和各类服务

use anyhow::Result;

/// 服务主函数
#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    tracing_subscriber::fmt::init();
    tracing::info!(
        service = env!("CARGO_PKG_NAME"),
        "starting service scaffold"
    );
    Ok(())
}
