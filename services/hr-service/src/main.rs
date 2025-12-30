//! HR 服务主程序入口
//!
//! 人力资源管理服务，负责员工信息、组织架构、薪酬考勤等业务功能

use anyhow::Result;

/// 服务主函数，初始化日志并启动服务
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!(
        service = env!("CARGO_PKG_NAME"),
        "starting service scaffold"
    );
    Ok(())
}
