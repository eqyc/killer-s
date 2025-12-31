//! 科目表仓储 - PostgreSQL 实现
//!
//! 本模块实现科目表聚合根的 PostgreSQL 持久化。
//! 支持完整的 CRUD 操作、分页查询和乐观锁控制。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::aggregates::ChartOfAccounts;
use crate::domain::repositories::{
    ChartOfAccountsRepository, Page, Pagination, RepositoryError,
};
use crate::domain::value_objects::AccountId;

/// PostgreSQL 科目表仓储实现
///
/// 使用 sqlx 进行数据库操作，支持：
/// - 事务管理
/// - 乐观锁控制
/// - 分页查询
pub struct PostgresChartOfAccountsRepository {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresChartOfAccountsRepository {
    /// 创建仓储实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 科目表数据库行映射结构
#[derive(Debug, FromRow)]
struct ChartOfAccountsRow {
    id: Uuid,
    tenant_id: String,
    code: String,
    name: String,
    language: String,
    description: Option<String>,
    is_active: bool,
    created_at: NaiveDateTime,
    created_by: String,
    updated_at: NaiveDateTime,
    updated_by: String,
    version: i64,
}

impl ChartOfAccountsRow {
    /// 将数据库行转换为聚合根
    fn to_aggregate(self) -> ChartOfAccounts {
        ChartOfAccounts::reconstruct(
            AccountId::from_uuid(self.id),
            self.tenant_id,
            self.code,
            self.name,
            self.language,
            self.description,
            self.is_active,
            self.created_at,
            self.created_by,
            self.updated_at,
            self.updated_by,
            self.version,
        )
    }
}

#[async_trait]
impl ChartOfAccountsRepository for PostgresChartOfAccountsRepository {
    async fn save(&self, chart: &ChartOfAccounts) -> Result<(), RepositoryError> {
        sqlx::query(
            r#"
            INSERT INTO chart_of_accounts (
                id, tenant_id, code, name, language, description,
                is_active, created_at, created_by, updated_at, updated_by, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(chart.id().value())
        .bind(chart.tenant_id())
        .bind(chart.code())
        .bind(chart.name())
        .bind(chart.language())
        .bind(chart.description())
        .bind(chart.is_active())
        .bind(chart.created_at())
        .bind(chart.created_by())
        .bind(chart.updated_at())
        .bind(chart.updated_by())
        .bind(chart.version())
        .execute(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                RepositoryError::Duplicate(format!("科目表代码已存在: {}", chart.code()))
            } else {
                RepositoryError::Database(e.to_string())
            }
        })?;

        Ok(())
    }

    async fn update(&self, chart: &ChartOfAccounts) -> Result<(), RepositoryError> {
        // 使用乐观锁进行更新
        let result = sqlx::query(
            r#"
            UPDATE chart_of_accounts
            SET name = $1,
                description = $2,
                is_active = $3,
                updated_at = $4,
                updated_by = $5,
                version = version + 1
            WHERE id = $6 AND tenant_id = $7 AND version = $8
            "#,
        )
        .bind(chart.name())
        .bind(chart.description())
        .bind(chart.is_active())
        .bind(chart.updated_at())
        .bind(chart.updated_by())
        .bind(chart.id().value())
        .bind(chart.tenant_id())
        .bind(chart.version() - 1)
        .execute(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::VersionConflict {
                expected: chart.version() - 1,
                actual: chart.version(),
            });
        }

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: AccountId,
    ) -> Result<Option<ChartOfAccounts>, RepositoryError> {
        let row: Option<ChartOfAccountsRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, code, name, language, description,
                   is_active, created_at, created_by, updated_at, updated_by, version
            FROM chart_of_accounts
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id.value())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.map(|r| r.to_aggregate()))
    }

    async fn find_by_code(
        &self,
        tenant_id: &str,
        code: &str,
    ) -> Result<Option<ChartOfAccounts>, RepositoryError> {
        let row: Option<ChartOfAccountsRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, code, name, language, description,
                   is_active, created_at, created_by, updated_at, updated_by, version
            FROM chart_of_accounts
            WHERE code = $1 AND tenant_id = $2
            "#,
        )
        .bind(code)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.map(|r| r.to_aggregate()))
    }

    async fn list(
        &self,
        tenant_id: &str,
        pagination: &Pagination,
    ) -> Result<Page<ChartOfAccounts>, RepositoryError> {
        // 查询总数
        let total_count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM chart_of_accounts WHERE tenant_id = $1")
                .bind(tenant_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 查询分页数据
        let rows: Vec<ChartOfAccountsRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, code, name, language, description,
                   is_active, created_at, created_by, updated_at, updated_by, version
            FROM chart_of_accounts
            WHERE tenant_id = $1
            ORDER BY code ASC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(pagination.page_size as i64)
        .bind(pagination.offset() as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let items = rows.into_iter().map(|r| r.to_aggregate()).collect();

        Ok(Page::new(items, total_count.0 as u64, pagination))
    }

    async fn exists_by_code(&self, tenant_id: &str, code: &str) -> Result<bool, RepositoryError> {
        let row: (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM chart_of_accounts WHERE code = $1 AND tenant_id = $2)",
        )
        .bind(code)
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0)
    }

    async fn delete(&self, tenant_id: &str, id: AccountId) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM chart_of_accounts WHERE id = $1 AND tenant_id = $2")
            .bind(id.value())
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!(
                "科目表未找到: {}",
                id
            )));
        }

        Ok(())
    }
}
