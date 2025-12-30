//! 订单编号生成器 - PostgreSQL 实现
//!
//! 本模块使用 PostgreSQL 序列实现分布式安全的订单编号生成。
//! 使用 INSERT ... ON CONFLICT 保证原子性和并发安全。

use async_trait::async_trait;
use chrono::{Datelike, Utc};
use sqlx::PgPool;

use crate::domain::repositories::{OrderNumberGenerator, RepositoryError};
use crate::domain::value_objects::OrderNumber;

/// PostgreSQL 订单编号生成器
///
/// 使用数据库序列表实现编号生成。
/// 每个租户和年份有独立的序列，保证多租户隔离。
///
/// # 编号格式
/// SO-YYYY-NNNNNN
/// - SO: 销售订单前缀
/// - YYYY: 年份
/// - NNNNNN: 6位序列号
pub struct PostgresOrderNumberGenerator {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresOrderNumberGenerator {
    /// 创建生成器实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OrderNumberGenerator for PostgresOrderNumberGenerator {
    /// 生成下一个订单编号
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    ///
    /// # 返回
    /// 新生成的唯一订单编号（格式：SO-YYYY-NNNNNN）
    ///
    /// # 实现说明
    /// 使用 INSERT ... ON CONFLICT 实现原子性的序列递增
    /// 序列按年份分隔，每年从 1 开始
    async fn generate(&self, tenant_id: &str) -> Result<OrderNumber, RepositoryError> {
        let current_year = Utc::now().year() as i32;

        // 使用 UPSERT 原子地获取并递增序列
        let row: (i64,) = sqlx::query_as(
            r#"
            INSERT INTO sales_order_sequences (tenant_id, year, next_sequence)
            VALUES ($1, $2, 2)
            ON CONFLICT (tenant_id, year) DO UPDATE
            SET next_sequence = sales_order_sequences.next_sequence + 1,
                updated_at = NOW()
            RETURNING next_sequence - 1
            "#,
        )
        .bind(tenant_id)
        .bind(current_year)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(OrderNumber::generate(current_year as u16, row.0 as u32))
    }
}
