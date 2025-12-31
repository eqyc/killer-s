//! 总账科目仓储 - PostgreSQL 实现
//!
//! 本模块实现总账科目聚合根的 PostgreSQL 持久化。
//! 支持复杂的查询、过滤、层次结构查询和乐观锁控制。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::aggregates::{AccountType, CurrencyType, GLAccount};
use crate::domain::repositories::{
    GLAccountFilter, GLAccountRepository, Page, Pagination, RepositoryError, Sort, SortDirection,
};
use crate::domain::value_objects::{AccountId, AccountNumber};

/// PostgreSQL 总账科目仓储实现
///
/// 使用 sqlx 进行数据库操作，支持：
/// - 事务管理
/// - 乐观锁控制
/// - 复杂查询和过滤
/// - 层次结构查询
pub struct PostgresGLAccountRepository {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresGLAccountRepository {
    /// 创建仓储实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 总账科目数据库行映射结构
#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct GLAccountRow {
    id: Uuid,
    tenant_id: String,
    chart_of_accounts_id: Uuid,
    account_number: String,
    account_name: String,
    account_name_en: Option<String>,
    account_group: Option<String>,
    account_type: String,
    parent_account_id: Option<Uuid>,
    level: i32,
    hierarchy_path: String,
    is_header: bool,
    is_balance_sheet_account: bool,
    is_pl_account: bool,
    posting_allowed: bool,
    line_item_display: bool,
    open_item_management: bool,
    currency_type: String,
    account_currency: Option<String>,
    exchange_rate_required: bool,
    tax_relevant: bool,
    is_active: bool,
    created_at: NaiveDateTime,
    created_by: String,
    updated_at: NaiveDateTime,
    updated_by: String,
    version: i64,
}

impl GLAccountRow {
    /// 将数据库行转换为聚合根
    fn to_aggregate(self) -> Result<GLAccount, RepositoryError> {
        // 解析科目类型
        let account_type = match self.account_type.as_str() {
            "ASSET" => AccountType::Asset,
            "LIABILITY" => AccountType::Liability,
            "EQUITY" => AccountType::Equity,
            "REVENUE" => AccountType::Revenue,
            "EXPENSE" => AccountType::Expense,
            _ => return Err(RepositoryError::Serialization("无效的科目类型".into())),
        };

        // 解析货币类型
        let currency_type = match self.currency_type.as_str() {
            "LOCAL" => CurrencyType::Local,
            "FOREIGN" => CurrencyType::Foreign,
            "DUAL" => CurrencyType::Dual,
            _ => return Err(RepositoryError::Serialization("无效的货币类型".into())),
        };

        let account_number = AccountNumber::new(&self.account_number)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        Ok(GLAccount::reconstruct(
            AccountId::from_uuid(self.id),
            self.tenant_id,
            AccountId::from_uuid(self.chart_of_accounts_id),
            account_number,
            self.account_name,
            self.account_name_en,
            self.account_group,
            account_type,
            self.parent_account_id.map(AccountId::from_uuid),
            self.level,
            self.hierarchy_path,
            self.is_header,
            self.is_balance_sheet_account,
            self.is_pl_account,
            self.posting_allowed,
            self.line_item_display,
            self.open_item_management,
            currency_type,
            self.account_currency,
            self.exchange_rate_required,
            self.tax_relevant,
            self.is_active,
            self.created_at,
            self.created_by,
            self.updated_at,
            self.updated_by,
            self.version,
        ))
    }
}

/// 将科目类型转换为字符串
fn account_type_to_string(account_type: AccountType) -> &'static str {
    match account_type {
        AccountType::Asset => "ASSET",
        AccountType::Liability => "LIABILITY",
        AccountType::Equity => "EQUITY",
        AccountType::Revenue => "REVENUE",
        AccountType::Expense => "EXPENSE",
    }
}

/// 将货币类型转换为字符串
fn currency_type_to_string(currency_type: CurrencyType) -> &'static str {
    match currency_type {
        CurrencyType::Local => "LOCAL",
        CurrencyType::Foreign => "FOREIGN",
        CurrencyType::Dual => "DUAL",
    }
}

#[async_trait]
impl GLAccountRepository for PostgresGLAccountRepository {
    async fn save(&self, account: &GLAccount) -> Result<(), RepositoryError> {
        let account_type = account_type_to_string(account.account_type());
        let currency_type = currency_type_to_string(account.currency_type());

        // 由于字段是私有的，我们需要通过序列化来获取值
        // 这里我们假设有合适的 getter 方法，如果没有则需要在 domain 层添加
        let account_json = serde_json::to_value(account)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let account_group = account_json.get("account_group")
            .and_then(|v| v.as_str().map(String::from));
        let parent_account_id = account_json.get("parent_account_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let level = account_json.get("level").and_then(|v| v.as_i64()).unwrap_or(1) as i32;
        let hierarchy_path = account_json.get("hierarchy_path")
            .and_then(|v| v.as_str()).unwrap_or("").to_string();
        let is_balance_sheet_account = account_json.get("is_balance_sheet_account")
            .and_then(|v| v.as_bool()).unwrap_or(false);
        let is_pl_account = account_json.get("is_pl_account")
            .and_then(|v| v.as_bool()).unwrap_or(false);
        let account_currency = account_json.get("account_currency")
            .and_then(|v| v.as_str().map(String::from));
        let exchange_rate_required = account_json.get("exchange_rate_required")
            .and_then(|v| v.as_bool()).unwrap_or(false);
        let created_at = account_json.get("created_at")
            .and_then(|v| v.as_str())
            .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());
        let updated_at = account_json.get("updated_at")
            .and_then(|v| v.as_str())
            .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());
        let created_by = account_json.get("created_by")
            .and_then(|v| v.as_str()).unwrap_or("system").to_string();
        let updated_by = account_json.get("updated_by")
            .and_then(|v| v.as_str()).unwrap_or("system").to_string();

        sqlx::query(
            r#"
            INSERT INTO gl_accounts (
                id, tenant_id, chart_of_accounts_id, account_number,
                account_name, account_name_en, account_group, account_type,
                parent_account_id, level, hierarchy_path, is_header,
                is_balance_sheet_account, is_pl_account, posting_allowed,
                line_item_display, open_item_management,
                currency_type, account_currency, exchange_rate_required,
                tax_relevant, is_active,
                created_at, created_by, updated_at, updated_by, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27)
            "#,
        )
        .bind(account.id().value())
        .bind(account.tenant_id())
        .bind(account.chart_of_accounts_id().value())
        .bind(account.account_number().as_str())
        .bind(account.account_name())
        .bind(account.account_name_en())
        .bind(account_group)
        .bind(account_type)
        .bind(parent_account_id)
        .bind(level)
        .bind(hierarchy_path)
        .bind(account.is_header())
        .bind(is_balance_sheet_account)
        .bind(is_pl_account)
        .bind(account.posting_allowed())
        .bind(account.line_item_display())
        .bind(account.open_item_management())
        .bind(currency_type)
        .bind(account_currency)
        .bind(exchange_rate_required)
        .bind(account.tax_relevant())
        .bind(account.is_active())
        .bind(created_at)
        .bind(created_by)
        .bind(updated_at)
        .bind(updated_by)
        .bind(account.version())
        .execute(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                RepositoryError::Duplicate(format!(
                    "科目编号已存在: {}",
                    account.account_number().as_str()
                ))
            } else {
                RepositoryError::Database(e.to_string())
            }
        })?;

        Ok(())
    }

    async fn update(&self, account: &GLAccount) -> Result<(), RepositoryError> {
        let currency_type = currency_type_to_string(account.currency_type());

        // 通过序列化获取私有字段值
        let account_json = serde_json::to_value(account)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let account_group = account_json.get("account_group")
            .and_then(|v| v.as_str().map(String::from));
        let parent_account_id = account_json.get("parent_account_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let hierarchy_path = account_json.get("hierarchy_path")
            .and_then(|v| v.as_str()).unwrap_or("").to_string();
        let account_currency = account_json.get("account_currency")
            .and_then(|v| v.as_str().map(String::from));
        let exchange_rate_required = account_json.get("exchange_rate_required")
            .and_then(|v| v.as_bool()).unwrap_or(false);
        let updated_at = account_json.get("updated_at")
            .and_then(|v| v.as_str())
            .and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());
        let updated_by = account_json.get("updated_by")
            .and_then(|v| v.as_str()).unwrap_or("system").to_string();

        // 使用乐观锁进行更新
        let result = sqlx::query(
            r#"
            UPDATE gl_accounts
            SET account_name = $1,
                account_name_en = $2,
                account_group = $3,
                parent_account_id = $4,
                hierarchy_path = $5,
                posting_allowed = $6,
                line_item_display = $7,
                open_item_management = $8,
                currency_type = $9,
                account_currency = $10,
                exchange_rate_required = $11,
                tax_relevant = $12,
                is_active = $13,
                updated_at = $14,
                updated_by = $15,
                version = version + 1
            WHERE id = $16 AND tenant_id = $17 AND version = $18
            "#,
        )
        .bind(account.account_name())
        .bind(account.account_name_en())
        .bind(account_group)
        .bind(parent_account_id)
        .bind(hierarchy_path)
        .bind(account.posting_allowed())
        .bind(account.line_item_display())
        .bind(account.open_item_management())
        .bind(currency_type)
        .bind(account_currency)
        .bind(exchange_rate_required)
        .bind(account.tax_relevant())
        .bind(account.is_active())
        .bind(updated_at)
        .bind(updated_by)
        .bind(account.id().value())
        .bind(account.tenant_id())
        .bind(account.version() - 1)
        .execute(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::VersionConflict {
                expected: account.version() - 1,
                actual: account.version(),
            });
        }

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: AccountId,
    ) -> Result<Option<GLAccount>, RepositoryError> {
        let row: Option<GLAccountRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, chart_of_accounts_id, account_number,
                   account_name, account_name_en, account_group, account_type,
                   parent_account_id, level, hierarchy_path, is_header,
                   is_balance_sheet_account, is_pl_account, posting_allowed,
                   line_item_display, open_item_management,
                   currency_type, account_currency, exchange_rate_required,
                   tax_relevant, is_active,
                   created_at, created_by, updated_at, updated_by, version
            FROM gl_accounts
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

    async fn find_by_account_number(
        &self,
        tenant_id: &str,
        chart_of_accounts_id: AccountId,
        account_number: &AccountNumber,
    ) -> Result<Option<GLAccount>, RepositoryError> {
        let row: Option<GLAccountRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, chart_of_accounts_id, account_number,
                   account_name, account_name_en, account_group, account_type,
                   parent_account_id, level, hierarchy_path, is_header,
                   is_balance_sheet_account, is_pl_account, posting_allowed,
                   line_item_display, open_item_management,
                   currency_type, account_currency, exchange_rate_required,
                   tax_relevant, is_active,
                   created_at, created_by, updated_at, updated_by, version
            FROM gl_accounts
            WHERE chart_of_accounts_id = $1 AND account_number = $2 AND tenant_id = $3
            "#,
        )
        .bind(chart_of_accounts_id.value())
        .bind(account_number.as_str())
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
        chart_of_accounts_id: AccountId,
        filter: &GLAccountFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<GLAccount>, RepositoryError> {
        // 构建 WHERE 条件
        let mut conditions = vec![
            "tenant_id = $1".to_string(),
            "chart_of_accounts_id = $2".to_string(),
        ];
        let mut param_index = 3;

        if filter.account_types.is_some() {
            conditions.push(format!("account_type = ANY(${})", param_index));
            param_index += 1;
        }
        if filter.account_group.is_some() {
            conditions.push(format!("account_group = ${}", param_index));
            param_index += 1;
        }
        if filter.only_posting_allowed {
            conditions.push("posting_allowed = true".to_string());
        }
        if filter.only_with_line_items {
            conditions.push("line_item_display = true".to_string());
        }
        if filter.search_term.is_some() {
            conditions.push(format!(
                "(account_number LIKE ${} OR account_name LIKE ${})",
                param_index,
                param_index + 1
            ));
            param_index += 2;
        }
        if filter.parent_account_id.is_some() {
            conditions.push(format!("parent_account_id = ${}", param_index));
            param_index += 1;
        }
        if filter.level.is_some() {
            conditions.push(format!("level = ${}", param_index));
            param_index += 1;
        }

        let where_clause = conditions.join(" AND ");

        // 构建 ORDER BY 条件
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
            _ => "account_number ASC".to_string(),
        };

        // 查询总数
        let count_query = format!(
            "SELECT COUNT(*) FROM gl_accounts WHERE {}",
            where_clause
        );

        let mut count_query_builder = sqlx::query_as::<_, (i64,)>(&count_query)
            .bind(tenant_id)
            .bind(chart_of_accounts_id.value());

        if let Some(ref types) = filter.account_types {
            let type_strings: Vec<&str> = types.iter().map(|t| account_type_to_string(*t)).collect();
            count_query_builder = count_query_builder.bind(type_strings);
        }
        if let Some(ref group) = filter.account_group {
            count_query_builder = count_query_builder.bind(group);
        }
        if let Some(ref term) = filter.search_term {
            let search_pattern = format!("%{}%", term);
            count_query_builder = count_query_builder.bind(&search_pattern).bind(&search_pattern);
        }
        if let Some(parent_id) = filter.parent_account_id {
            count_query_builder = count_query_builder.bind(parent_id.value());
        }
        if let Some(level) = filter.level {
            count_query_builder = count_query_builder.bind(level);
        }

        let total_count: (i64,) = count_query_builder
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 查询分页数据
        let data_query = format!(
            r#"
            SELECT id, tenant_id, chart_of_accounts_id, account_number,
                   account_name, account_name_en, account_group, account_type,
                   parent_account_id, level, hierarchy_path, is_header,
                   is_balance_sheet_account, is_pl_account, posting_allowed,
                   line_item_display, open_item_management,
                   currency_type, account_currency, exchange_rate_required,
                   tax_relevant, is_active,
                   created_at, created_by, updated_at, updated_by, version
            FROM gl_accounts
            WHERE {}
            ORDER BY {}
            LIMIT ${} OFFSET ${}
            "#,
            where_clause,
            order_by,
            param_index,
            param_index + 1
        );

        let mut data_query_builder = sqlx::query_as::<_, GLAccountRow>(&data_query)
            .bind(tenant_id)
            .bind(chart_of_accounts_id.value());

        if let Some(ref types) = filter.account_types {
            let type_strings: Vec<&str> = types.iter().map(|t| account_type_to_string(*t)).collect();
            data_query_builder = data_query_builder.bind(type_strings);
        }
        if let Some(ref group) = filter.account_group {
            data_query_builder = data_query_builder.bind(group);
        }
        if let Some(ref term) = filter.search_term {
            let search_pattern = format!("%{}%", term);
            data_query_builder = data_query_builder.bind(&search_pattern).bind(&search_pattern);
        }
        if let Some(parent_id) = filter.parent_account_id {
            data_query_builder = data_query_builder.bind(parent_id.value());
        }
        if let Some(level) = filter.level {
            data_query_builder = data_query_builder.bind(level);
        }

        data_query_builder = data_query_builder
            .bind(pagination.page_size as i64)
            .bind(pagination.offset() as i64);

        let rows: Vec<GLAccountRow> = data_query_builder
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let items: Result<Vec<GLAccount>, RepositoryError> =
            rows.into_iter().map(|r| r.to_aggregate()).collect();

        Ok(Page::new(items?, total_count.0 as u64, pagination))
    }

    async fn find_children(
        &self,
        tenant_id: &str,
        parent_id: AccountId,
    ) -> Result<Vec<GLAccount>, RepositoryError> {
        let rows: Vec<GLAccountRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, chart_of_accounts_id, account_number,
                   account_name, account_name_en, account_group, account_type,
                   parent_account_id, level, hierarchy_path, is_header,
                   is_balance_sheet_account, is_pl_account, posting_allowed,
                   line_item_display, open_item_management,
                   currency_type, account_currency, exchange_rate_required,
                   tax_relevant, is_active,
                   created_at, created_by, updated_at, updated_by, version
            FROM gl_accounts
            WHERE parent_account_id = $1 AND tenant_id = $2
            ORDER BY account_number ASC
            "#,
        )
        .bind(parent_id.value())
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        rows.into_iter().map(|r| r.to_aggregate()).collect()
    }

    async fn exists_by_account_number(
        &self,
        tenant_id: &str,
        chart_of_accounts_id: AccountId,
        account_number: &AccountNumber,
    ) -> Result<bool, RepositoryError> {
        let row: (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM gl_accounts WHERE chart_of_accounts_id = $1 AND account_number = $2 AND tenant_id = $3)",
        )
        .bind(chart_of_accounts_id.value())
        .bind(account_number.as_str())
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0)
    }

    async fn delete(&self, tenant_id: &str, id: AccountId) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM gl_accounts WHERE id = $1 AND tenant_id = $2")
            .bind(id.value())
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!("总账科目未找到: {}", id)));
        }

        Ok(())
    }
}
