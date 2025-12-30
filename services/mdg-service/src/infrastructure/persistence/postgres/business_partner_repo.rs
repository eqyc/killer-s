//! 业务伙伴仓储 - PostgreSQL 实现
//!
//! 本模块实现业务伙伴聚合根的 PostgreSQL 持久化。
//! 支持完整的 CRUD 操作、分页查询和乐观锁控制。

use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::aggregates::{
    BusinessPartner, BusinessPartnerCategory, BusinessPartnerStatus, OrganizationData, PersonData,
};
use crate::domain::repositories::{
    BusinessPartnerFilter, BusinessPartnerRepository, Page, Pagination, RepositoryError, Sort,
    SortDirection,
};
use crate::domain::value_objects::{BpNumber, BusinessPartnerId};

/// PostgreSQL 业务伙伴仓储实现
///
/// 使用 sqlx 进行数据库操作，支持：
/// - 事务管理
/// - 乐观锁控制
/// - JSON 类型存储（组织/个人数据）
pub struct PostgresBusinessPartnerRepository {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresBusinessPartnerRepository {
    /// 创建仓储实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 数据库行映射结构
///
/// 用于从数据库查询结果映射到 Rust 结构体
#[derive(Debug, FromRow)]
#[allow(dead_code)] // Fields are used by sqlx::FromRow but not directly read in code
struct BusinessPartnerRow {
    /// 业务伙伴 ID
    id: Uuid,
    /// 租户 ID
    tenant_id: String,
    /// BP 编号
    bp_number: String,
    /// 类别（ORGANIZATION/PERSON）
    category: String,
    /// 状态（ACTIVE/BLOCKED/ARCHIVED）
    status: String,
    /// 组织数据（JSON）
    organization_data: Option<serde_json::Value>,
    /// 个人数据（JSON）
    person_data: Option<serde_json::Value>,
    /// 行业代码
    industry_code: Option<String>,
    /// 行业描述
    industry_description: Option<String>,
    /// 创建时间
    created_at: chrono::NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 更新时间
    updated_at: chrono::NaiveDateTime,
    /// 更新人
    updated_by: String,
    /// 版本号
    version: i64,
}

impl BusinessPartnerRow {
    /// 将数据库行转换为聚合根
    ///
    /// # 返回
    /// 重建的业务伙伴聚合根
    ///
    /// # 错误
    /// 如果类别或状态值无效，返回序列化错误
    fn to_aggregate(self) -> Result<BusinessPartner, RepositoryError> {
        // 解析类别
        let category = match self.category.as_str() {
            "ORGANIZATION" => BusinessPartnerCategory::Organization,
            "PERSON" => BusinessPartnerCategory::Person,
            _ => return Err(RepositoryError::Serialization("无效的类别".into())),
        };

        // 解析状态
        let status = match self.status.as_str() {
            "ACTIVE" => BusinessPartnerStatus::Active,
            "BLOCKED" => BusinessPartnerStatus::Blocked,
            "ARCHIVED" => BusinessPartnerStatus::Archived,
            _ => return Err(RepositoryError::Serialization("无效的状态".into())),
        };

        let bp_number = BpNumber::from_raw(self.bp_number);
        let id = BusinessPartnerId::from_uuid(self.id);

        let org_data: Option<OrganizationData> = self
            .organization_data
            .map(|v| serde_json::from_value(v))
            .transpose()
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let person_data: Option<PersonData> = self
            .person_data
            .map(|v| serde_json::from_value(v))
            .transpose()
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        // 重建业务伙伴聚合根
        Ok(BusinessPartner::reconstitute(
            id,
            bp_number,
            self.tenant_id,
            category,
            status,
            org_data,
            person_data,
            self.industry_code,
            self.industry_description,
            self.created_at,
            self.created_by,
            self.updated_at,
            self.updated_by,
            self.version,
        ))
    }
}

#[async_trait]
impl BusinessPartnerRepository for PostgresBusinessPartnerRepository {
    async fn save(&self, bp: &BusinessPartner) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        let org_data = bp
            .organization()
            .map(|o| serde_json::to_value(o))
            .transpose()
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let person_data = bp
            .person()
            .map(|p| serde_json::to_value(p))
            .transpose()
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let category = match bp.category() {
            BusinessPartnerCategory::Organization => "ORGANIZATION",
            BusinessPartnerCategory::Person => "PERSON",
        };

        let status = match bp.status() {
            BusinessPartnerStatus::Active => "ACTIVE",
            BusinessPartnerStatus::Blocked => "BLOCKED",
            BusinessPartnerStatus::Archived => "ARCHIVED",
        };

        // Insert main record using runtime query
        sqlx::query(
            r#"
            INSERT INTO mdg_business_partners (
                id, tenant_id, bp_number, category, status,
                organization_data, person_data,
                industry_code, industry_description,
                created_at, created_by, updated_at, updated_by, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
        )
        .bind(bp.id().value())
        .bind(bp.tenant_id())
        .bind(bp.bp_number().value())
        .bind(category)
        .bind(status)
        .bind(&org_data)
        .bind(&person_data)
        .bind(bp.industry_code())
        .bind(bp.industry_description())
        .bind(bp.created_at())
        .bind("system")
        .bind(bp.updated_at())
        .bind("system")
        .bind(bp.version())
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                RepositoryError::Duplicate(bp.id().to_string())
            } else {
                RepositoryError::Database(e.to_string())
            }
        })?;

        // Insert roles
        for role in bp.roles() {
            let role_type = format!("{:?}", role.role_type()).to_uppercase();
            let role_data = serde_json::to_value(role.role_data())
                .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

            sqlx::query(
                r#"
                INSERT INTO mdg_business_partner_roles (
                    id, business_partner_id, tenant_id, role_type, role_data,
                    valid_from, valid_to, is_active
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                "#,
            )
            .bind(role.id())
            .bind(bp.id().value())
            .bind(bp.tenant_id())
            .bind(&role_type)
            .bind(&role_data)
            .bind(role.valid_from())
            .bind(role.valid_to())
            .bind(role.is_active())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        // Insert addresses
        for addr in bp.addresses() {
            let addr_type = format!("{:?}", addr.address_type()).to_uppercase();

            sqlx::query(
                r#"
                INSERT INTO mdg_business_partner_addresses (
                    id, business_partner_id, tenant_id, address_type,
                    street, house_number, postal_code, city, region, country_code,
                    is_default, valid_from, valid_to
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
                "#,
            )
            .bind(addr.id())
            .bind(bp.id().value())
            .bind(bp.tenant_id())
            .bind(&addr_type)
            .bind(addr.street())
            .bind(addr.house_number())
            .bind(addr.postal_code())
            .bind(addr.city())
            .bind(addr.region())
            .bind(addr.country_code())
            .bind(addr.is_default())
            .bind(addr.valid_from())
            .bind(addr.valid_to())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        // Insert contacts
        for contact in bp.contacts() {
            let contact_type = format!("{:?}", contact.contact_type()).to_uppercase();

            sqlx::query(
                r#"
                INSERT INTO mdg_business_partner_contacts (
                    id, business_partner_id, tenant_id, contact_type,
                    value, is_primary, description
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                "#,
            )
            .bind(contact.id())
            .bind(bp.id().value())
            .bind(bp.tenant_id())
            .bind(&contact_type)
            .bind(contact.value())
            .bind(contact.is_primary())
            .bind(contact.description())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        // Insert bank accounts
        for bank in bp.bank_accounts() {
            sqlx::query(
                r#"
                INSERT INTO mdg_business_partner_bank_accounts (
                    id, business_partner_id, tenant_id,
                    bank_code, bank_name, account_number, iban, currency_code, account_holder,
                    is_default, valid_from, valid_to
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                "#,
            )
            .bind(bank.id())
            .bind(bp.id().value())
            .bind(bp.tenant_id())
            .bind(bank.bank_code())
            .bind(bank.bank_name())
            .bind(bank.account_number())
            .bind(bank.iban())
            .bind(bank.currency_code())
            .bind(bank.account_holder())
            .bind(bank.is_default())
            .bind(bank.valid_from())
            .bind(bank.valid_to())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        // Insert tax info
        for tax in bp.tax_info() {
            sqlx::query(
                r#"
                INSERT INTO mdg_business_partner_tax_info (
                    id, business_partner_id, tenant_id,
                    tax_type, tax_number, country_code,
                    valid_from, valid_to
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                "#,
            )
            .bind(tax.id())
            .bind(bp.id().value())
            .bind(bp.tenant_id())
            .bind(tax.tax_type())
            .bind(tax.tax_number())
            .bind(tax.country_code())
            .bind(tax.valid_from())
            .bind(tax.valid_to())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn update(&self, bp: &BusinessPartner) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        let org_data = bp
            .organization()
            .map(|o| serde_json::to_value(o))
            .transpose()
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let person_data = bp
            .person()
            .map(|p| serde_json::to_value(p))
            .transpose()
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let status = match bp.status() {
            BusinessPartnerStatus::Active => "ACTIVE",
            BusinessPartnerStatus::Blocked => "BLOCKED",
            BusinessPartnerStatus::Archived => "ARCHIVED",
        };

        // Update main record with optimistic locking
        let result = sqlx::query(
            r#"
            UPDATE mdg_business_partners
            SET status = $1,
                organization_data = $2,
                person_data = $3,
                industry_code = $4,
                industry_description = $5,
                updated_at = $6,
                updated_by = $7,
                version = version + 1
            WHERE id = $8 AND tenant_id = $9 AND version = $10
            "#,
        )
        .bind(status)
        .bind(&org_data)
        .bind(&person_data)
        .bind(bp.industry_code())
        .bind(bp.industry_description())
        .bind(bp.updated_at())
        .bind("system")
        .bind(bp.id().value())
        .bind(bp.tenant_id())
        .bind(bp.version() - 1)
        .execute(&mut *tx)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::VersionConflict {
                expected: bp.version() - 1,
                actual: bp.version(),
            });
        }

        // Delete and re-insert related records
        sqlx::query("DELETE FROM mdg_business_partner_roles WHERE business_partner_id = $1")
            .bind(bp.id().value())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        for role in bp.roles() {
            let role_type = format!("{:?}", role.role_type()).to_uppercase();
            let role_data = serde_json::to_value(role.role_data())
                .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

            sqlx::query(
                r#"
                INSERT INTO mdg_business_partner_roles (
                    id, business_partner_id, tenant_id, role_type, role_data,
                    valid_from, valid_to, is_active
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                "#,
            )
            .bind(role.id())
            .bind(bp.id().value())
            .bind(bp.tenant_id())
            .bind(&role_type)
            .bind(&role_data)
            .bind(role.valid_from())
            .bind(role.valid_to())
            .bind(role.is_active())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: BusinessPartnerId,
    ) -> Result<Option<BusinessPartner>, RepositoryError> {
        let row: Option<BusinessPartnerRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, bp_number, category, status,
                   organization_data, person_data,
                   industry_code, industry_description,
                   created_at, created_by, updated_at, updated_by, version
            FROM mdg_business_partners
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id.value())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(row) => Ok(Some(row.to_aggregate()?)),
            None => Ok(None),
        }
    }

    async fn find_by_bp_number(
        &self,
        tenant_id: &str,
        bp_number: &BpNumber,
    ) -> Result<Option<BusinessPartner>, RepositoryError> {
        let row: Option<BusinessPartnerRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, bp_number, category, status,
                   organization_data, person_data,
                   industry_code, industry_description,
                   created_at, created_by, updated_at, updated_by, version
            FROM mdg_business_partners
            WHERE bp_number = $1 AND tenant_id = $2
            "#,
        )
        .bind(bp_number.value())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(row) => Ok(Some(row.to_aggregate()?)),
            None => Ok(None),
        }
    }

    async fn list(
        &self,
        tenant_id: &str,
        _filter: &BusinessPartnerFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<BusinessPartner>, RepositoryError> {
        // Build order by clause
        let order_by = match sort {
            Some(sorts) if !sorts.is_empty() => {
                let clauses: Vec<String> = sorts
                    .iter()
                    .map(|s| {
                        let dir = match s.direction {
                            SortDirection::Ascending => "ASC",
                            SortDirection::Descending => "DESC",
                        };
                        format!("{} {}", s.field, dir)
                    })
                    .collect();
                clauses.join(", ")
            }
            _ => "created_at DESC".to_string(),
        };

        let query = format!(
            r#"
            SELECT id, tenant_id, bp_number, category, status,
                   organization_data, person_data,
                   industry_code, industry_description,
                   created_at, created_by, updated_at, updated_by, version
            FROM mdg_business_partners
            WHERE tenant_id = $1
            ORDER BY {}
            LIMIT $2 OFFSET $3
            "#,
            order_by
        );

        let rows: Vec<BusinessPartnerRow> = sqlx::query_as(&query)
            .bind(tenant_id)
            .bind(pagination.page_size as i64)
            .bind(pagination.offset() as i64)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total_count = self.count(tenant_id, _filter).await?;

        let items: Result<Vec<BusinessPartner>, RepositoryError> =
            rows.into_iter().map(|row| row.to_aggregate()).collect();

        Ok(Page::new(items?, total_count, pagination))
    }

    async fn count(
        &self,
        tenant_id: &str,
        _filter: &BusinessPartnerFilter,
    ) -> Result<u64, RepositoryError> {
        let row: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM mdg_business_partners WHERE tenant_id = $1")
                .bind(tenant_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0 as u64)
    }

    async fn exists_by_bp_number(
        &self,
        tenant_id: &str,
        bp_number: &BpNumber,
    ) -> Result<bool, RepositoryError> {
        let row: (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM mdg_business_partners WHERE bp_number = $1 AND tenant_id = $2)",
        )
        .bind(bp_number.value())
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0)
    }

    async fn delete(&self, tenant_id: &str, id: BusinessPartnerId) -> Result<(), RepositoryError> {
        let result =
            sqlx::query("DELETE FROM mdg_business_partners WHERE id = $1 AND tenant_id = $2")
                .bind(id.value())
                .bind(tenant_id)
                .execute(&self.pool)
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(id.to_string()));
        }

        Ok(())
    }

    async fn next_sequence(&self, tenant_id: &str) -> Result<u64, RepositoryError> {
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

        Ok(row.0 as u64)
    }
}
