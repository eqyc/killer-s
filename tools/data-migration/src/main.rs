use anyhow::{Context, Result};
use clap::Parser;
use sqlx::migrate::Migrator;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    /// 数据库连接 URL
    #[arg(short, long, env = "DATABASE_URL")]
    database_url: String,

    /// 迁移文件目录
    #[arg(short, long, default_value = "migrations")]
    migrations_dir: PathBuf,

    /// 是否仅模拟运行
    #[arg(long)]
    dry_run: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = observability::init("data-migration")?;
    let args = Args::parse();

    let m = Migrator::new(args.migrations_dir)
        .await
        .context("Failed to load migrations")?;

    if args.dry_run {
        println!("Dry run: would apply {} migrations", m.iter().count());
        for migration in m.iter() {
            println!("  - {}", migration.description);
        }
        return Ok(());
    }

    let pool = sqlx::PgPool::connect(&args.database_url)
        .await
        .context("Failed to connect to database")?;

    println!("Starting migrations...");
    m.run(&pool).await.context("Migration execution failed")?;
    println!("Migrations applied successfully.");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::{Row, SqlitePool};
    use std::fs;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_sqlite_migration() {
        let db_url = "sqlite::memory:";
        let pool = SqlitePool::connect(db_url).await.unwrap();

        // 创建一个简单的迁移
        let mig_dir = tempdir().unwrap();
        fs::write(
            mig_dir.path().join("20230101000000_init.sql"),
            "CREATE TABLE test (id INTEGER PRIMARY KEY);",
        )
        .unwrap();

        let m = Migrator::new(mig_dir.path()).await.unwrap();
        m.run(&pool).await.unwrap();

        // 验证表是否存在
        let res = sqlx::query("SELECT name FROM sqlite_master WHERE type='table' AND name='test'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(res.get::<String, _>(0), "test");
    }
}
