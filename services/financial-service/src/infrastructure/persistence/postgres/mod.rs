//! PostgreSQL 持久化实现
//!
//! 本模块提供基于 PostgreSQL 的仓储实现。
//!
//! # 功能
//! - 科目表仓储实现
//! - 总账科目仓储实现
//! - 公司代码仓储实现
//! - 会计凭证仓储实现
//! - 连接池管理
//! - 数据库迁移

mod chart_of_accounts_repository;
mod gl_account_repository;
mod company_code_repository;
mod document_repository;

pub use chart_of_accounts_repository::*;
pub use gl_account_repository::*;
pub use company_code_repository::*;
pub use document_repository::*;

use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;
use tracing::info;

/// 创建 PostgreSQL 连接池
///
/// # 参数
/// * `database_url` - 数据库连接字符串
///
/// # 配置
/// - 最大连接数：10
/// - 最小连接数：2
/// - 连接获取超时：30 秒
/// - 空闲超时：600 秒
pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    info!("正在创建 PostgreSQL 连接池");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(2)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .connect(database_url)
        .await?;

    info!("PostgreSQL 连接池创建成功");
    Ok(pool)
}

/// 执行数据库迁移
///
/// # 参数
/// * `pool` - 数据库连接池
///
/// # 说明
/// 迁移脚本位于 `./migrations` 目录
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    info!("正在执行数据库迁移");
    sqlx::migrate!("./migrations").run(pool).await?;
    info!("数据库迁移完成");
    Ok(())
}
