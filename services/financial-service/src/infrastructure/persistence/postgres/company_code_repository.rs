//! 公司代码仓储 - PostgreSQL 实现
//!
//! 本模块实现公司代码聚合根的 PostgreSQL 持久化。
//! 支持完整的 CRUD 操作、分页查询和乐观锁控制。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::aggregates::CompanyCode;
use crate::domain::repositories::{
    CompanyCodeRepository, Page, Pagination, RepositoryError,
};
use crate::domain::value_objects::{AccountId, CompanyCode as CompanyCodeValue};

/// PostgreSQL 公司代码仓储实现
///
/// 使用 sqlx 进行数据库操作，支持：
/// - 事务管理
/// - 乐观锁控制
/// - 分页查询
pub struct PostgresCompanyCodeRepository {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresCompanyCodeRepository {
    /// 创建仓储实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 公司代码数据库行映射结构
#[derive(Debug, FromRow)]
struct CompanyCodeRow {
    id: Uuid,
    tenant_id: String,
    code: String,
    name: String,
    country: String,
    currency: String,
    language: String,
    fiscal_year_variant: Option<String>,
    chart_of_accounts_code: Option<String>,
    street: Option<String>,
    city: Option<String>,
    postal_code: Option<String>,
    region: Option<String>,
    field_status_variant: Option<String>,
    posting_period_variant: Option<String>,
    created_at: NaiveDateTime,
    created_by: String,
    updated_at: NaiveDateTime,
    updated_by: String,
    version: i64,
}

impl CompanyCodeRow {
    /// 将数据库行转换为聚合根
    fn to_aggregate(self) -> Result<CompanyCode, RepositoryError> {
        let code = CompanyCodeValue::new(&self.code)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        Ok(CompanyCode::reconstruct(
            AccountId::from_uuid(self.id),
            self.tenant_id,
            code,
            self.name,
            self.country,
            self.currency,
            self.language,
            self.fiscal_year_variant,
            self.chart_of_accounts_code,
            self.street,
            self.city,
            self.postal_code,
            self.region,
            self.field_status_variant,
            self.posting_period_variant,
            self.created_at,
            self.created_by,
            self.updated_at,
            self.updated_by,
            self.version,
        ))
    }
}

#[async_trait]
impl CompanyCodeRepository for PostgresCompanyCodeRepository {
    async fn save(&self, company: &CompanyCode) -> Result<(), RepositoryError> {
        // 通过序列化获取私有字段
        let company_json = serde_json::to_value(company)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let street = company_json.get("street")
            .and_then(|v| v.as_str().map(String::from));
        let city = company_json.get("city")
            .and_then(|v| v.as_str().map(String::from));
        let postal_code = company_json.get("postal_code")
            .and_then(|v| v.as_str().map(String::from));
        let region = company_json.get("region")
            .and_then(|v| v.as_str().map(String::from));
        let field_status_variant = company_json.get("field_status_variant")
            .and_then(|v| v.as_str().map(String::from));
        let posting_period_variant = company_json.get("posting_period_variant")
            .and_then(|v| v.as_str().map(String::from));
        let created_at = company_json.get("created_at")
            .and_then(|v| v.as_str())
            .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());
        let updated_at = company_json.get("updated_at")
            .and_then(|v| v.as_str())
            .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());
        let created_by = company_json.get("created_by")
            .and_then(|v| v.as_str()).unwrap_or("system").to_string();
        let updated_by = company_json.get("updated_by")
            .and_then(|v| v.as_str()).unwrap_or("system").to_string();

        sqlx::query(
            r#"
            INSERT INTO company_codes (
                id, tenant_id, code, name, country, currency, language,
                fiscal_year_variant, chart_of_accounts_code,
                street, city, postal_code, region,
                field_status_variant, posting_period_variant,
                created_at, created_by, updated_at, updated_by, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
            "#,
        )
        .bind(company.id().value())
        .bind(company.tenant_id())
        .bind(company.code().as_str())
        .bind(company.name())
        .bind(company.country())
        .bind(company.currency())
        .bind(company.language())
        .bind(company.fiscal_year_variant())
        .bind(company.chart_of_accounts_code())
        .bind(street)
        .bind(city)
        .bind(postal_code)
        .bind(region)
        .bind(field_status_variant)
        .bind(posting_period_variant)
        .bind(created_at)
        .bind(created_by)
        .bind(updated_at)
        .bind(updated_by)
        .bind(company.version())
        .execute(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                RepositoryError::Duplicate(format!(
                    "公司代码已存在: {}",
                    company.code().as_str()
                ))
            } else {
                RepositoryError::Database(e.to_string())
            }
        })?;

        Ok(())
    }

    async fn update(&self, company: &CompanyCode) -> Result<(), RepositoryError> {
        // 通过序列化获取私有字段
        let company_json = serde_json::to_value(company)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let street = company_json.get("street")
            .and_then(|v| v.as_str().map(String::from));
        let city = company_json.get("city")
            .and_then(|v| v.as_str().map(String::from));
        let postal_code = company_json.get("postal_code")
            .and_then(|v| v.as_str().map(String::from));
        let region = company_json.get("region")
            .and_then(|v| v.as_str().map(String::from));
        let field_status_variant = company_json.get("field_status_variant")
            .and_then(|v| v.as_str().map(String::from));
        let posting_period_variant = company_json.get("posting_period_variant")
            .and_then(|v| v.as_str().map(String::from));
        let updated_at = company_json.get("updated_at")
            .and_then(|v| v.as_str())
            .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());
        let updated_by = company_json.get("updated_by")
            .and_then(|v| v.as_str()).unwrap_or("system").to_string();

        // 使用乐观锁进行更新
        let result = sqlx::query(
            r#"
            UPDATE company_codes
            SET name = $1,
                fiscal_year_variant = $2,
                chart_of_accounts_code = $3,
                street = $4,
                city = $5,
                postal_code = $6,
                region = $7,
                field_status_variant = $8,
                posting_period_variant = $9,
                updated_at = $10,
                updated_by = $11,
                version = version + 1
            WHERE id = $12 AND tenant_id = $13 AND version = $14
            "#,
        )
        .bind(company.name())
        .bind(company.fiscal_year_variant())
        .bind(company.chart_of_accounts_code())
        .bind(street)
        .bind(city)
        .bind(postal_code)
        .bind(region)
        .bind(field_status_variant)
        .bind(posting_period_variant)
        .bind(updated_at)
        .bind(updated_by)
        .bind(company.id().value())
        .bind(company.tenant_id())
        .bind(company.version() - 1)
        .execute(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::VersionConflict {
                expected: company.version() - 1,
                actual: company.version(),
            });
        }

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: AccountId,
    ) -> Result<Option<CompanyCode>, RepositoryError> {
        let row: Option<CompanyCodeRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, code, name, country, currency, language,
                   fiscal_year_variant, chart_of_accounts_code,
                   street, city, postal_code, region,
                   field_status_variant, posting_period_variant,
                   created_at, created_by, updated_at, updated_by, version
            FROM company_codes
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id.value())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(r.to_aggregate()?)),
            None => Ok(None),
        }
    }

    async fn find_by_code(
        &self,
        tenant_id: &str,
        code: &str,
    ) -> Result<Option<CompanyCode>, RepositoryError> {
        let row: Option<CompanyCodeRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, code, name, country, currency, language,
                   fiscal_year_variant, chart_of_accounts_code,
                   street, city, postal_code, region,
                   field_status_variant, posting_period_variant,
                   created_at, created_by, updated_at, updated_by, version
            FROM company_codes
            WHERE code = $1 AND tenant_id = $2
            "#,
        )
        .bind(code)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(r.to_aggregate()?)),
            None => Ok(None),
        }
    }

    async fn list(
        &self,
        tenant_id: &str,
        pagination: &Pagination,
    ) -> Result<Page<CompanyCode>, RepositoryError> {
        // 查询总数
        let total_count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM company_codes WHERE tenant_id = $1")
                .bind(tenant_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 查询分页数据
        let rows: Vec<CompanyCodeRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, code, name, country, currency, language,
                   fiscal_year_variant, chart_of_accounts_code,
                   street, city, postal_code, region,
                   field_status_variant, posting_period_variant,
                   created_at, created_by, updated_at, updated_by, version
            FROM company_codes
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

        let items: Result<Vec<CompanyCode>, RepositoryError> =
            rows.into_iter().map(|r| r.to_aggregate()).collect();

        Ok(Page::new(items?, total_count.0 as u64, pagination))
    }

    async fn exists_by_code(&self, tenant_id: &str, code: &str) -> Result<bool, RepositoryError> {
        let row: (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM company_codes WHERE code = $1 AND tenant_id = $2)",
        )
        .bind(code)
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0)
    }

    async fn delete(&self, tenant_id: &str, id: AccountId) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM company_codes WHERE id = $1 AND tenant_id = $2")
            .bind(id.value())
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!(
                "公司代码未找到: {}",
                id
            )));
        }

        Ok(())
    }
}
