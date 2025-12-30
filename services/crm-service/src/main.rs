//! CRM 服务主入口
//!
//! 客户关系管理（CRM）服务，提供客户、商机、销售线索等业务功能。
//! 采用 DDD 分层架构设计。

use anyhow::Result;

/// 服务主函数
///
/// 初始化日志系统并启动 CRM 服务
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!(
        service = env!("CARGO_PKG_NAME"),
        "starting service scaffold"
    );
    Ok(())
}
