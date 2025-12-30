//! 资金管理服务入口
//!
//! 启动并运行资金管理服务的主程序

use anyhow::Result;

/// 服务主入口函数
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!(
        service = env!("CARGO_PKG_NAME"),
        "starting service scaffold"
    );
    Ok(())
}
