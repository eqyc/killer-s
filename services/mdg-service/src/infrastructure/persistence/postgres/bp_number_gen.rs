//! BP 编号生成器 - PostgreSQL 实现
//!
//! 本模块使用 PostgreSQL 序列实现分布式安全的 BP 编号生成。
//! 使用 INSERT ... ON CONFLICT 保证原子性和并发安全。

use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::repositories::{BpNumberGenerator, RepositoryError};
use crate::domain::value_objects::BpNumber;

/// PostgreSQL BP 编号生成器
///
/// 使用数据库序列表实现编号生成。
/// 每个租户有独立的序列，保证多租户隔离。
pub struct PostgresBpNumberGenerator {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresBpNumberGenerator {
    /// 创建生成器实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BpNumberGenerator for PostgresBpNumberGenerator {
    /// 生成下一个 BP 编号
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    ///
    /// # 返回
    /// 新生成的唯一 BP 编号
    ///
    /// # 实现说明
    /// 使用 INSERT ... ON CONFLICT 实现原子性的序列递增
    async fn generate(&self, tenant_id: &str) -> Result<BpNumber, RepositoryError> {
        // 使用 UPSERT 原子地获取并递增序列
        let row: (i64,) = sqlx::query_as(
            r#"
            INSERT INTO mdg_bp_sequences (tenant_id, next_sequence)
            VALUES ($1, 2)
            ON CONFLICT (tenant_id) DO UPDATE
            SET next_sequence = mdg_bp_sequences.next_sequence + 1,
                updated_at = NOW()
            RETURNING next_sequence - 1
            "#,
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 从租户 ID 生成前缀（取前 3 个字母数字字符，转大写）
        let prefix: String = tenant_id
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(3)
            .collect::<String>()
            .to_uppercase();

        // 如果前缀为空，使用默认值
        let prefix = if prefix.is_empty() {
            "000".to_string()
        } else {
            prefix
        };

        Ok(BpNumber::generate(&prefix, row.0 as u64))
    }
}
