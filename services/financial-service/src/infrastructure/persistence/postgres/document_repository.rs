//! 会计凭证仓储 - PostgreSQL 实现
//!
//! 本模块实现会计凭证聚合根的 PostgreSQL 持久化。
//! 支持凭证和行项目的联合查询、复杂过滤、事务管理和乐观锁控制。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::domain::aggregates::{
    AccountingDocument, DebitCredit, DocumentLineItem, DocumentStatus,
};
use crate::domain::repositories::{
    DocumentFilter, DocumentRepository, Page, Pagination, RepositoryError, Sort, SortDirection,
};
use crate::domain::value_objects::{
    AccountNumber, CompanyCode, DocumentNumber, FiscalPeriod, Money,
};

/// PostgreSQL 会计凭证仓储实现
///
/// 使用 sqlx 进行数据库操作，支持：
/// - 事务管理（凭证和行项目的原子性）
/// - 乐观锁控制
/// - 复杂查询和过滤
/// - 凭证编号序列生成
pub struct PostgresDocumentRepository {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresDocumentRepository {
    /// 创建仓储实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 会计凭证数据库行映射结构
#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct AccountingDocumentRow {
    id: Uuid,
    tenant_id: String,
    company_code: String,
    document_number: Option<String>,
    fiscal_year: i32,
    fiscal_period: i32,
    document_date: NaiveDateTime,
    posting_date: NaiveDateTime,
    document_type: String,
    reference: Option<String>,
    header_text: Option<String>,
    currency: String,
    status: String,
    posted_at: Option<NaiveDateTime>,
    posted_by: Option<String>,
    reversal_reason: Option<String>,
    reversed_document_id: Option<Uuid>,
    reversing_document_id: Option<Uuid>,
    created_at: NaiveDateTime,
    created_by: String,
    updated_at: NaiveDateTime,
    updated_by: String,
    version: i64,
}

/// 凭证行项目数据库行映射结构
#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct DocumentLineItemRow {
    id: Uuid,
    document_id: Uuid,
    line_number: i32,
    gl_account: String,
    amount_local_value: Decimal,
    amount_local_currency: String,
    amount_document_value: Option<Decimal>,
    amount_document_currency: Option<String>,
    debit_credit: String,
    exchange_rate: Option<String>,
    business_partner_id: Option<Uuid>,
    business_partner_type: Option<String>,
    cost_center: Option<String>,
    profit_center: Option<String>,
    tax_code: Option<String>,
    tax_amount_value: Option<Decimal>,
    tax_amount_currency: Option<String>,
    payment_terms: Option<String>,
    due_date: Option<NaiveDateTime>,
    clearing_document_id: Option<Uuid>,
    clearing_date: Option<NaiveDateTime>,
    item_text: Option<String>,
    reference_key: Option<String>,
}

impl AccountingDocumentRow {
    /// 将数据库行转换为聚合根（不包含行项目）
    fn to_aggregate_header(self) -> Result<AccountingDocument, RepositoryError> {
        // 解析状态
        let status = match self.status.as_str() {
            "DRAFT" => DocumentStatus::Draft,
            "POSTED" => DocumentStatus::Posted,
            "REVERSED" => DocumentStatus::Reversed,
            "CLEARED" => DocumentStatus::Cleared,
            _ => return Err(RepositoryError::Serialization("无效的凭证状态".into())),
        };

        let company_code = CompanyCode::new(&self.company_code)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let document_number = match self.document_number {
            Some(ref num) => Some(
                DocumentNumber::new(num)
                    .map_err(|e| RepositoryError::Serialization(e.to_string()))?,
            ),
            None => None,
        };

        let fiscal_period = FiscalPeriod::new(self.fiscal_year, self.fiscal_period as u8)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        // 注意：这里返回的凭证没有行项目，需要调用者单独加载
        Ok(AccountingDocument::reconstruct(
            self.id,
            self.tenant_id,
            company_code,
            document_number,
            fiscal_period,
            self.document_date,
            self.posting_date,
            self.document_type,
            self.reference,
            self.header_text,
            self.currency,
            status,
            self.posted_at,
            self.posted_by,
            self.reversal_reason,
            self.reversed_document_id,
            self.reversing_document_id,
            vec![], // 稍后加载行项目
            self.created_at,
            self.created_by,
            self.updated_at,
            self.updated_by,
            self.version,
        ))
    }
}

impl DocumentLineItemRow {
    /// 将数据库行转换为行项目
    fn to_domain(self) -> Result<DocumentLineItem, RepositoryError> {
        let gl_account = AccountNumber::new(&self.gl_account)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let debit_credit = match self.debit_credit.as_str() {
            "DEBIT" => DebitCredit::Debit,
            "CREDIT" => DebitCredit::Credit,
            _ => return Err(RepositoryError::Serialization("无效的借贷方向".into())),
        };

        let amount_local = Money::new(self.amount_local_value, &self.amount_local_currency);

        let amount_document = match (self.amount_document_value, self.amount_document_currency) {
            (Some(val), Some(curr)) => Some(Money::new(val, &curr)),
            _ => None,
        };

        let tax_amount = match (self.tax_amount_value, self.tax_amount_currency) {
            (Some(val), Some(curr)) => Some(Money::new(val, &curr)),
            _ => None,
        };

        Ok(DocumentLineItem::reconstruct(
            self.id,
            self.line_number,
            gl_account,
            amount_local,
            amount_document,
            debit_credit,
            self.exchange_rate,
            self.business_partner_id,
            self.business_partner_type,
            self.cost_center,
            self.profit_center,
            self.tax_code,
            tax_amount,
            self.payment_terms,
            self.due_date,
            self.clearing_document_id,
            self.clearing_date,
            self.item_text,
            self.reference_key,
        ))
    }
}

/// 将凭证状态转换为字符串
fn status_to_string(status: DocumentStatus) -> &'static str {
    match status {
        DocumentStatus::Draft => "DRAFT",
        DocumentStatus::Posted => "POSTED",
        DocumentStatus::Reversed => "REVERSED",
        DocumentStatus::Cleared => "CLEARED",
    }
}

/// 将借贷方向转换为字符串
fn debit_credit_to_string(dc: DebitCredit) -> &'static str {
    match dc {
        DebitCredit::Debit => "DEBIT",
        DebitCredit::Credit => "CREDIT",
    }
}

#[async_trait]
impl DocumentRepository for PostgresDocumentRepository {
    async fn save(&self, document: &AccountingDocument) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        // 插入凭证表头
        self.insert_document_header(&mut tx, document).await?;

        // 插入凭证行项目
        for item in document.line_items() {
            self.insert_line_item(&mut tx, document.id(), item)
                .await?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn update(&self, document: &AccountingDocument) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        let status = status_to_string(document.status());

        // 更新凭证表头（使用乐观锁）
        let result = sqlx::query(
            r#"
            UPDATE accounting_documents
            SET document_number = $1,
                reference = $2,
                header_text = $3,
                status = $4,
                posted_at = $5,
                posted_by = $6,
                reversal_reason = $7,
                reversed_document_id = $8,
                reversing_document_id = $9,
                updated_at = $10,
                updated_by = $11,
                version = version + 1
            WHERE id = $12 AND tenant_id = $13 AND version = $14
            "#,
        )
        .bind(document.document_number().map(|n| n.as_str()))
        .bind(&document.reference)
        .bind(&document.header_text)
        .bind(status)
        .bind(document.posted_at)
        .bind(&document.posted_by)
        .bind(&document.reversal_reason)
        .bind(document.reversed_document_id)
        .bind(document.reversing_document_id)
        .bind(document.updated_at)
        .bind(&document.updated_by)
        .bind(document.id())
        .bind(document.tenant_id())
        .bind(document.version() - 1)
        .execute(&mut *tx)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::VersionConflict {
                expected: document.version() - 1,
                actual: document.version(),
            });
        }

        // 删除旧的行项目
        sqlx::query("DELETE FROM document_line_items WHERE document_id = $1")
            .bind(document.id())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 重新插入行项目
        for item in document.line_items() {
            self.insert_line_item(&mut tx, document.id(), item)
                .await?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<AccountingDocument>, RepositoryError> {
        let row: Option<AccountingDocumentRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, company_code, document_number, fiscal_year, fiscal_period,
                   document_date, posting_date, document_type, reference, header_text,
                   currency, status, posted_at, posted_by,
                   reversal_reason, reversed_document_id, reversing_document_id,
                   created_at, created_by, updated_at, updated_by, version
            FROM accounting_documents
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let mut document = r.to_aggregate_header()?;
                self.load_line_items(&mut document).await?;
                Ok(Some(document))
            }
            None => Ok(None),
        }
    }

    async fn find_by_document_number(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        fiscal_year: i32,
        document_number: &DocumentNumber,
    ) -> Result<Option<AccountingDocument>, RepositoryError> {
        let row: Option<AccountingDocumentRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, company_code, document_number, fiscal_year, fiscal_period,
                   document_date, posting_date, document_type, reference, header_text,
                   currency, status, posted_at, posted_by,
                   reversal_reason, reversed_document_id, reversing_document_id,
                   created_at, created_by, updated_at, updated_by, version
            FROM accounting_documents
            WHERE company_code = $1 AND fiscal_year = $2 AND document_number = $3 AND tenant_id = $4
            "#,
        )
        .bind(company_code.as_str())
        .bind(fiscal_year)
        .bind(document_number.as_str())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let mut document = r.to_aggregate_header()?;
                self.load_line_items(&mut document).await?;
                Ok(Some(document))
            }
            None => Ok(None),
        }
    }

    async fn list(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        filter: &DocumentFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<AccountingDocument>, RepositoryError> {
        // 构建 WHERE 条件
        let mut conditions = vec![
            "tenant_id = $1".to_string(),
            "company_code = $2".to_string(),
        ];
        let mut param_index = 3;

        if filter.fiscal_year.is_some() {
            conditions.push(format!("fiscal_year = ${}", param_index));
            param_index += 1;
        }
        if filter.statuses.is_some() {
            conditions.push(format!("status = ANY(${})", param_index));
            param_index += 1;
        }
        if filter.document_type.is_some() {
            conditions.push(format!("document_type = ${}", param_index));
            param_index += 1;
        }
        if filter.posting_date_from.is_some() {
            conditions.push(format!("posting_date >= ${}", param_index));
            param_index += 1;
        }
        if filter.posting_date_to.is_some() {
            conditions.push(format!("posting_date <= ${}", param_index));
            param_index += 1;
        }
        if filter.gl_account.is_some() {
            conditions.push(format!(
                "EXISTS(SELECT 1 FROM document_line_items WHERE document_id = accounting_documents.id AND gl_account = ${})",
                param_index
            ));
            param_index += 1;
        }
        if filter.business_partner_id.is_some() {
            conditions.push(format!(
                "EXISTS(SELECT 1 FROM document_line_items WHERE document_id = accounting_documents.id AND business_partner_id = ${})",
                param_index
            ));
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
            _ => "posting_date DESC, document_number DESC".to_string(),
        };

        // 查询总数
        let count_query = format!("SELECT COUNT(*) FROM accounting_documents WHERE {}", where_clause);
        let mut count_query_builder = sqlx::query_as::<_, (i64,)>(&count_query)
            .bind(tenant_id)
            .bind(company_code.as_str());

        count_query_builder = self.bind_filter_params(count_query_builder, filter);

        let total_count: (i64,) = count_query_builder
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 查询分页数据
        let data_query = format!(
            r#"
            SELECT id, tenant_id, company_code, document_number, fiscal_year, fiscal_period,
                   document_date, posting_date, document_type, reference, header_text,
                   currency, status, posted_at, posted_by,
                   reversal_reason, reversed_document_id, reversing_document_id,
                   created_at, created_by, updated_at, updated_by, version
            FROM accounting_documents
            WHERE {}
            ORDER BY {}
            LIMIT ${} OFFSET ${}
            "#,
            where_clause,
            order_by,
            param_index,
            param_index + 1
        );

        let mut data_query_builder = sqlx::query_as::<_, AccountingDocumentRow>(&data_query)
            .bind(tenant_id)
            .bind(company_code.as_str());

        data_query_builder = self.bind_filter_params(data_query_builder, filter);
        data_query_builder = data_query_builder
            .bind(pagination.page_size as i64)
            .bind(pagination.offset() as i64);

        let rows: Vec<AccountingDocumentRow> = data_query_builder
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let mut items = Vec::new();
        for row in rows {
            let mut document = row.to_aggregate_header()?;
            self.load_line_items(&mut document).await?;
            items.push(document);
        }

        Ok(Page::new(items, total_count.0 as u64, pagination))
    }

    async fn count(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        filter: &DocumentFilter,
    ) -> Result<u64, RepositoryError> {
        // 构建 WHERE 条件（与 list 方法相同）
        let mut conditions = vec![
            "tenant_id = $1".to_string(),
            "company_code = $2".to_string(),
        ];
        let mut param_index = 3;

        if filter.fiscal_year.is_some() {
            conditions.push(format!("fiscal_year = ${}", param_index));
            param_index += 1;
        }
        if filter.statuses.is_some() {
            conditions.push(format!("status = ANY(${})", param_index));
            param_index += 1;
        }
        if filter.document_type.is_some() {
            conditions.push(format!("document_type = ${}", param_index));
            param_index += 1;
        }
        if filter.posting_date_from.is_some() {
            conditions.push(format!("posting_date >= ${}", param_index));
            param_index += 1;
        }
        if filter.posting_date_to.is_some() {
            conditions.push(format!("posting_date <= ${}", param_index));
            param_index += 1;
        }
        if filter.gl_account.is_some() {
            conditions.push(format!(
                "EXISTS(SELECT 1 FROM document_line_items WHERE document_id = accounting_documents.id AND gl_account = ${})",
                param_index
            ));
            param_index += 1;
        }
        if filter.business_partner_id.is_some() {
            conditions.push(format!(
                "EXISTS(SELECT 1 FROM document_line_items WHERE document_id = accounting_documents.id AND business_partner_id = ${})",
                param_index
            ));
            param_index += 1;
        }

        let where_clause = conditions.join(" AND ");
        let count_query = format!("SELECT COUNT(*) FROM accounting_documents WHERE {}", where_clause);

        let mut count_query_builder = sqlx::query_as::<_, (i64,)>(&count_query)
            .bind(tenant_id)
            .bind(company_code.as_str());

        count_query_builder = self.bind_filter_params(count_query_builder, filter);

        let total_count: (i64,) = count_query_builder
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(total_count.0 as u64)
    }

    async fn next_document_number_sequence(
        &self,
        tenant_id: &str,
        company_code: &CompanyCode,
        fiscal_year: i32,
        document_type: &str,
    ) -> Result<u64, RepositoryError> {
        let row: (i64,) = sqlx::query_as(
            r#"
            INSERT INTO document_number_sequences (tenant_id, company_code, fiscal_year, document_type, next_sequence)
            VALUES ($1, $2, $3, $4, 2)
            ON CONFLICT (tenant_id, company_code, fiscal_year, document_type) DO UPDATE
            SET next_sequence = document_number_sequences.next_sequence + 1,
                updated_at = NOW()
            RETURNING next_sequence - 1
            "#,
        )
        .bind(tenant_id)
        .bind(company_code.as_str())
        .bind(fiscal_year)
        .bind(document_type)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0 as u64)
    }

    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        // 删除行项目
        sqlx::query("DELETE FROM document_line_items WHERE document_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        // 删除凭证
        let result = sqlx::query("DELETE FROM accounting_documents WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!("会计凭证未找到: {}", id)));
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }
}

impl PostgresDocumentRepository {
    /// 插入凭证表头
    async fn insert_document_header(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        document: &AccountingDocument,
    ) -> Result<(), RepositoryError> {
        let status = status_to_string(document.status());

        sqlx::query(
            r#"
            INSERT INTO accounting_documents (
                id, tenant_id, company_code, document_number, fiscal_year, fiscal_period,
                document_date, posting_date, document_type, reference, header_text,
                currency, status, posted_at, posted_by,
                reversal_reason, reversed_document_id, reversing_document_id,
                created_at, created_by, updated_at, updated_by, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
            "#,
        )
        .bind(document.id())
        .bind(document.tenant_id())
        .bind(document.company_code().as_str())
        .bind(document.document_number().map(|n| n.as_str()))
        .bind(document.fiscal_year())
        .bind(document.fiscal_period().period() as i32)
        .bind(document.document_date)
        .bind(document.posting_date)
        .bind(&document.document_type)
        .bind(&document.reference)
        .bind(&document.header_text)
        .bind(&document.currency)
        .bind(status)
        .bind(document.posted_at)
        .bind(&document.posted_by)
        .bind(&document.reversal_reason)
        .bind(document.reversed_document_id)
        .bind(document.reversing_document_id)
        .bind(document.created_at)
        .bind(&document.created_by)
        .bind(document.updated_at)
        .bind(&document.updated_by)
        .bind(document.version())
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                RepositoryError::Duplicate(format!("凭证已存在: {}", document.id()))
            } else {
                RepositoryError::Database(e.to_string())
            }
        })?;

        Ok(())
    }

    /// 插入凭证行项目
    async fn insert_line_item(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        document_id: Uuid,
        item: &DocumentLineItem,
    ) -> Result<(), RepositoryError> {
        let debit_credit = debit_credit_to_string(item.debit_credit());

        sqlx::query(
            r#"
            INSERT INTO document_line_items (
                id, document_id, line_number, gl_account,
                amount_local_value, amount_local_currency,
                amount_document_value, amount_document_currency,
                debit_credit, exchange_rate,
                business_partner_id, business_partner_type,
                cost_center, profit_center,
                tax_code, tax_amount_value, tax_amount_currency,
                payment_terms, due_date,
                clearing_document_id, clearing_date,
                item_text, reference_key
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
            "#,
        )
        .bind(item.id())
        .bind(document_id)
        .bind(item.line_number())
        .bind(item.gl_account().as_str())
        .bind(item.amount_local().amount())
        .bind(item.amount_local().currency())
        .bind(item.amount_document.as_ref().map(|m| m.amount()))
        .bind(item.amount_document.as_ref().map(|m| m.currency()))
        .bind(debit_credit)
        .bind(&item.exchange_rate)
        .bind(item.business_partner_id)
        .bind(&item.business_partner_type)
        .bind(&item.cost_center)
        .bind(&item.profit_center)
        .bind(&item.tax_code)
        .bind(item.tax_amount.as_ref().map(|m| m.amount()))
        .bind(item.tax_amount.as_ref().map(|m| m.currency()))
        .bind(&item.payment_terms)
        .bind(item.due_date)
        .bind(item.clearing_document_id)
        .bind(item.clearing_date)
        .bind(&item.item_text)
        .bind(&item.reference_key)
        .execute(&mut **tx)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    /// 加载凭证的行项目
    async fn load_line_items(&self, document: &mut AccountingDocument) -> Result<(), RepositoryError> {
        let rows: Vec<DocumentLineItemRow> = sqlx::query_as(
            r#"
            SELECT id, document_id, line_number, gl_account,
                   amount_local_value, amount_local_currency,
                   amount_document_value, amount_document_currency,
                   debit_credit, exchange_rate,
                   business_partner_id, business_partner_type,
                   cost_center, profit_center,
                   tax_code, tax_amount_value, tax_amount_currency,
                   payment_terms, due_date,
                   clearing_document_id, clearing_date,
                   item_text, reference_key
            FROM document_line_items
            WHERE document_id = $1
            ORDER BY line_number ASC
            "#,
        )
        .bind(document.id())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let items: Result<Vec<DocumentLineItem>, RepositoryError> =
            rows.into_iter().map(|r| r.to_domain()).collect();

        document.load_line_items(items?);

        Ok(())
    }

    /// 绑定过滤器参数到查询
    fn bind_filter_params<'a, T>(
        &self,
        mut query: sqlx::query::QueryAs<'a, Postgres, T, sqlx::postgres::PgArguments>,
        filter: &'a DocumentFilter,
    ) -> sqlx::query::QueryAs<'a, Postgres, T, sqlx::postgres::PgArguments>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    {
        if let Some(year) = filter.fiscal_year {
            query = query.bind(year);
        }
        if let Some(ref statuses) = filter.statuses {
            let status_strings: Vec<&str> = statuses.iter().map(|s| status_to_string(*s)).collect();
            query = query.bind(status_strings);
        }
        if let Some(ref doc_type) = filter.document_type {
            query = query.bind(doc_type);
        }
        if let Some(from) = filter.posting_date_from {
            query = query.bind(from);
        }
        if let Some(to) = filter.posting_date_to {
            query = query.bind(to);
        }
        if let Some(ref account) = filter.gl_account {
            query = query.bind(account);
        }
        if let Some(partner_id) = filter.business_partner_id {
            query = query.bind(partner_id);
        }

        query
    }
}
