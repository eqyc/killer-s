//! 销售订单仓储 - PostgreSQL 实现
//!
//! 本模块实现销售订单聚合根的 PostgreSQL 持久化。
//! 支持完整的 CRUD 操作、分页查询和乐观锁控制。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::aggregates::{SalesOrder, SalesOrderStatus, SalesOrderType};
use crate::domain::entities::SalesOrderItem;
use crate::domain::repositories::{
    Page, Pagination, RepositoryError, SalesOrderFilter, SalesOrderRepository, Sort,
    SortDirection,
};
use crate::domain::value_objects::{
    OrderNumber, OrderPartner, PartnerFunction, Quantity, SalesOrderId,
};

/// PostgreSQL 销售订单仓储实现
///
/// 使用 sqlx 进行数据库操作，支持：
/// - 事务管理
/// - 乐观锁控制
/// - JSON 类型存储（定价、信用检查等复杂数据）
pub struct PostgresSalesOrderRepository {
    /// 数据库连接池
    pool: PgPool,
}

impl PostgresSalesOrderRepository {
    /// 创建仓储实例
    ///
    /// # 参数
    /// * `pool` - PostgreSQL 连接池
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 销售订单数据库行映射结构
#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct SalesOrderRow {
    id: Uuid,
    tenant_id: String,
    order_number: String,
    order_type: String,
    status: String,
    sales_organization: String,
    distribution_channel: String,
    division: String,
    currency_code: String,
    order_date: NaiveDateTime,
    pricing_date: NaiveDateTime,
    requested_delivery_date: Option<NaiveDateTime>,
    payment_terms: Option<String>,
    incoterms_code: Option<String>,
    incoterms_location: Option<String>,
    customer_reference: Option<String>,
    notes: Option<String>,
    pricing_data: Option<serde_json::Value>,
    credit_check_data: Option<serde_json::Value>,
    created_at: NaiveDateTime,
    created_by: String,
    updated_at: NaiveDateTime,
    updated_by: String,
    version: i64,
}

/// 销售订单行项目数据库行映射结构
#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct SalesOrderItemRow {
    id: Uuid,
    order_id: Uuid,
    item_number: i32,
    category: String,
    status: String,
    material_id: Uuid,
    material_number: String,
    material_description: String,
    plant: String,
    storage_location: Option<String>,
    ordered_quantity: String,  // 使用 String 避免 sqlx 的 Decimal 兼容问题
    ordered_unit: String,
    confirmed_quantity: Option<String>,
    delivered_quantity: Option<String>,
    invoiced_quantity: Option<String>,
    pricing_data: Option<serde_json::Value>,
    requested_delivery_date: Option<NaiveDateTime>,
    confirmed_delivery_date: Option<NaiveDateTime>,
    rejection_reason_code: Option<String>,
    rejection_reason_text: Option<String>,
}

/// 合作伙伴数据库行映射结构
#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct OrderPartnerRow {
    id: Uuid,
    order_id: Uuid,
    partner_function: String,
    business_partner_id: Uuid,
    bp_number: String,
    name: String,
}

impl SalesOrderRow {
    /// 将数据库行转换为聚合根
    fn to_aggregate(self) -> Result<SalesOrder, RepositoryError> {
        // 解析订单类型
        let order_type = match self.order_type.as_str() {
            "STANDARD" => SalesOrderType::Standard,
            "RUSH" => SalesOrderType::Rush,
            "CASH" => SalesOrderType::Cash,
            "FREE_OF_CHARGE" => SalesOrderType::FreeOfCharge,
            "CONSIGNMENT" => SalesOrderType::Consignment,
            "RETURN" => SalesOrderType::Return,
            "CREDIT_MEMO" => SalesOrderType::CreditMemo,
            "DEBIT_MEMO" => SalesOrderType::DebitMemo,
            "SCHEDULING_AGREEMENT" => SalesOrderType::SchedulingAgreement,
            _ => return Err(RepositoryError::Serialization("无效的订单类型".into())),
        };

        // 解析状态
        let status = match self.status.as_str() {
            "DRAFT" => SalesOrderStatus::Draft,
            "SUBMITTED" => SalesOrderStatus::Submitted,
            "PENDING_APPROVAL" => SalesOrderStatus::PendingApproval,
            "APPROVED" => SalesOrderStatus::Approved,
            "REJECTED" => SalesOrderStatus::Rejected,
            "PROCESSING" => SalesOrderStatus::Processing,
            "PARTIALLY_DELIVERED" => SalesOrderStatus::PartiallyDelivered,
            "FULLY_DELIVERED" => SalesOrderStatus::FullyDelivered,
            "PARTIALLY_INVOICED" => SalesOrderStatus::PartiallyInvoiced,
            "FULLY_INVOICED" => SalesOrderStatus::FullyInvoiced,
            "COMPLETED" => SalesOrderStatus::Completed,
            "CANCELLED" => SalesOrderStatus::Cancelled,
            _ => return Err(RepositoryError::Serialization("无效的订单状态".into())),
        };

        let id = SalesOrderId::from_uuid(self.id);
        let order_number = OrderNumber::parse(&self.order_number)
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        // 重建销售订单聚合根
        Ok(SalesOrder::reconstitute(
            id,
            order_number,
            self.tenant_id,
            order_type,
            status,
            self.sales_organization,
            self.distribution_channel,
            self.division,
            self.currency_code,
            self.order_date,
            self.pricing_date,
            self.created_at,
            self.created_by,
            self.updated_at,
            self.updated_by,
            self.version,
        ))
    }
}

fn order_type_to_string(order_type: SalesOrderType) -> &'static str {
    match order_type {
        SalesOrderType::Standard => "STANDARD",
        SalesOrderType::Rush => "RUSH",
        SalesOrderType::Cash => "CASH",
        SalesOrderType::FreeOfCharge => "FREE_OF_CHARGE",
        SalesOrderType::Consignment => "CONSIGNMENT",
        SalesOrderType::Return => "RETURN",
        SalesOrderType::CreditMemo => "CREDIT_MEMO",
        SalesOrderType::DebitMemo => "DEBIT_MEMO",
        SalesOrderType::SchedulingAgreement => "SCHEDULING_AGREEMENT",
    }
}

fn status_to_string(status: SalesOrderStatus) -> &'static str {
    match status {
        SalesOrderStatus::Draft => "DRAFT",
        SalesOrderStatus::Submitted => "SUBMITTED",
        SalesOrderStatus::PendingApproval => "PENDING_APPROVAL",
        SalesOrderStatus::Approved => "APPROVED",
        SalesOrderStatus::Rejected => "REJECTED",
        SalesOrderStatus::Processing => "PROCESSING",
        SalesOrderStatus::PartiallyDelivered => "PARTIALLY_DELIVERED",
        SalesOrderStatus::FullyDelivered => "FULLY_DELIVERED",
        SalesOrderStatus::PartiallyInvoiced => "PARTIALLY_INVOICED",
        SalesOrderStatus::FullyInvoiced => "FULLY_INVOICED",
        SalesOrderStatus::Completed => "COMPLETED",
        SalesOrderStatus::Cancelled => "CANCELLED",
    }
}

#[async_trait]
impl SalesOrderRepository for PostgresSalesOrderRepository {
    async fn save(&self, order: &SalesOrder) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        let order_type = order_type_to_string(order.order_type());
        let status = status_to_string(order.status());

        let pricing_data = serde_json::to_value(order.pricing())
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let credit_check_data = serde_json::to_value(order.credit_check())
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let incoterms_code = order.incoterms().map(|i| i.code().as_str().to_string());
        let incoterms_location = order.incoterms().map(|i| i.location().to_string());

        // Insert main order record
        sqlx::query(
            r#"
            INSERT INTO sales_orders (
                id, tenant_id, order_number, order_type, status,
                sales_organization, distribution_channel, division,
                currency_code, order_date, pricing_date,
                requested_delivery_date, payment_terms,
                incoterms_code, incoterms_location,
                customer_reference, notes,
                pricing_data, credit_check_data,
                created_at, created_by, updated_at, updated_by, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24)
            "#,
        )
        .bind(order.id().value())
        .bind(order.tenant_id())
        .bind(order.order_number().to_string())
        .bind(order_type)
        .bind(status)
        .bind(order.sales_organization())
        .bind(order.distribution_channel())
        .bind(order.division())
        .bind(order.currency_code())
        .bind(order.order_date())
        .bind(order.pricing_date())
        .bind(order.requested_delivery_date())
        .bind(order.payment_terms())
        .bind(&incoterms_code)
        .bind(&incoterms_location)
        .bind(order.customer_reference())
        .bind::<Option<&str>>(None) // notes - using None for now
        .bind(&pricing_data)
        .bind(&credit_check_data)
        .bind(order.created_at())
        .bind("system")
        .bind(order.updated_at())
        .bind("system")
        .bind(order.version())
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                RepositoryError::Duplicate(order.id().to_string())
            } else {
                RepositoryError::Database(e.to_string())
            }
        })?;

        // Insert partners
        if let Some(sold_to) = order.sold_to_party() {
            self.insert_partner(&mut tx, order.id(), sold_to).await?;
        }
        if let Some(ship_to) = order.ship_to_party() {
            self.insert_partner(&mut tx, order.id(), ship_to).await?;
        }
        if let Some(bill_to) = order.bill_to_party() {
            self.insert_partner(&mut tx, order.id(), bill_to).await?;
        }
        if let Some(payer) = order.payer() {
            self.insert_partner(&mut tx, order.id(), payer).await?;
        }

        // Insert items
        for item in order.items() {
            self.insert_item(&mut tx, order.id(), item).await?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn update(&self, order: &SalesOrder) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| RepositoryError::Connection(e.to_string()))?;

        let status = status_to_string(order.status());

        let pricing_data = serde_json::to_value(order.pricing())
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let credit_check_data = serde_json::to_value(order.credit_check())
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        let incoterms_code = order.incoterms().map(|i| i.code().as_str().to_string());
        let incoterms_location = order.incoterms().map(|i| i.location().to_string());

        // Update main order record with optimistic locking
        let result = sqlx::query(
            r#"
            UPDATE sales_orders
            SET status = $1,
                requested_delivery_date = $2,
                payment_terms = $3,
                incoterms_code = $4,
                incoterms_location = $5,
                customer_reference = $6,
                pricing_data = $7,
                credit_check_data = $8,
                updated_at = $9,
                updated_by = $10,
                version = version + 1
            WHERE id = $11 AND tenant_id = $12 AND version = $13
            "#,
        )
        .bind(status)
        .bind(order.requested_delivery_date())
        .bind(order.payment_terms())
        .bind(&incoterms_code)
        .bind(&incoterms_location)
        .bind(order.customer_reference())
        .bind(&pricing_data)
        .bind(&credit_check_data)
        .bind(order.updated_at())
        .bind("system")
        .bind(order.id().value())
        .bind(order.tenant_id())
        .bind(order.version() - 1)
        .execute(&mut *tx)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::VersionConflict {
                expected: order.version() - 1,
                actual: order.version(),
            });
        }

        // Delete and re-insert partners
        sqlx::query("DELETE FROM sales_order_partners WHERE order_id = $1")
            .bind(order.id().value())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if let Some(sold_to) = order.sold_to_party() {
            self.insert_partner(&mut tx, order.id(), sold_to).await?;
        }
        if let Some(ship_to) = order.ship_to_party() {
            self.insert_partner(&mut tx, order.id(), ship_to).await?;
        }
        if let Some(bill_to) = order.bill_to_party() {
            self.insert_partner(&mut tx, order.id(), bill_to).await?;
        }
        if let Some(payer) = order.payer() {
            self.insert_partner(&mut tx, order.id(), payer).await?;
        }

        // Delete and re-insert items
        sqlx::query("DELETE FROM sales_order_items WHERE order_id = $1")
            .bind(order.id().value())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        for item in order.items() {
            self.insert_item(&mut tx, order.id(), item).await?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: SalesOrderId,
    ) -> Result<Option<SalesOrder>, RepositoryError> {
        let row: Option<SalesOrderRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, order_number, order_type, status,
                   sales_organization, distribution_channel, division,
                   currency_code, order_date, pricing_date,
                   requested_delivery_date, payment_terms,
                   incoterms_code, incoterms_location,
                   customer_reference, notes,
                   pricing_data, credit_check_data,
                   created_at, created_by, updated_at, updated_by, version
            FROM sales_orders
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id.value())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(row) => {
                let mut order = row.to_aggregate()?;
                self.load_related_data(&mut order).await?;
                Ok(Some(order))
            }
            None => Ok(None),
        }
    }

    async fn find_by_order_number(
        &self,
        tenant_id: &str,
        order_number: &OrderNumber,
    ) -> Result<Option<SalesOrder>, RepositoryError> {
        let row: Option<SalesOrderRow> = sqlx::query_as(
            r#"
            SELECT id, tenant_id, order_number, order_type, status,
                   sales_organization, distribution_channel, division,
                   currency_code, order_date, pricing_date,
                   requested_delivery_date, payment_terms,
                   incoterms_code, incoterms_location,
                   customer_reference, notes,
                   pricing_data, credit_check_data,
                   created_at, created_by, updated_at, updated_by, version
            FROM sales_orders
            WHERE order_number = $1 AND tenant_id = $2
            "#,
        )
        .bind(order_number.to_string())
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(row) => {
                let mut order = row.to_aggregate()?;
                self.load_related_data(&mut order).await?;
                Ok(Some(order))
            }
            None => Ok(None),
        }
    }

    async fn list(
        &self,
        tenant_id: &str,
        filter: &SalesOrderFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<SalesOrder>, RepositoryError> {
        // Build WHERE clause
        let mut conditions = vec!["tenant_id = $1".to_string()];
        let mut param_index = 2;

        if filter.order_types.is_some() {
            conditions.push(format!("order_type = ANY(${})", param_index));
            param_index += 1;
        }
        if filter.statuses.is_some() {
            conditions.push(format!("status = ANY(${})", param_index));
            param_index += 1;
        }
        if filter.sales_organization.is_some() {
            conditions.push(format!("sales_organization = ${}", param_index));
            param_index += 1;
        }
        if filter.order_date_from.is_some() {
            conditions.push(format!("order_date >= ${}", param_index));
            param_index += 1;
        }
        if filter.order_date_to.is_some() {
            conditions.push(format!("order_date <= ${}", param_index));
            param_index += 1;
        }
        if filter.customer_reference.is_some() {
            conditions.push(format!("customer_reference = ${}", param_index));
            param_index += 1;
        }

        let where_clause = conditions.join(" AND ");

        // Build ORDER BY clause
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
            SELECT id, tenant_id, order_number, order_type, status,
                   sales_organization, distribution_channel, division,
                   currency_code, order_date, pricing_date,
                   requested_delivery_date, payment_terms,
                   incoterms_code, incoterms_location,
                   customer_reference, notes,
                   pricing_data, credit_check_data,
                   created_at, created_by, updated_at, updated_by, version
            FROM sales_orders
            WHERE {}
            ORDER BY {}
            LIMIT ${} OFFSET ${}
            "#,
            where_clause,
            order_by,
            param_index,
            param_index + 1
        );

        // Build query with dynamic bindings
        let mut query_builder = sqlx::query_as::<_, SalesOrderRow>(&query).bind(tenant_id);

        if let Some(ref types) = filter.order_types {
            let type_strings: Vec<&str> = types.iter().map(|t| order_type_to_string(*t)).collect();
            query_builder = query_builder.bind(type_strings);
        }
        if let Some(ref statuses) = filter.statuses {
            let status_strings: Vec<&str> = statuses.iter().map(|s| status_to_string(*s)).collect();
            query_builder = query_builder.bind(status_strings);
        }
        if let Some(ref org) = filter.sales_organization {
            query_builder = query_builder.bind(org);
        }
        if let Some(from) = filter.order_date_from {
            query_builder = query_builder.bind(from);
        }
        if let Some(to) = filter.order_date_to {
            query_builder = query_builder.bind(to);
        }
        if let Some(ref cust_ref) = filter.customer_reference {
            query_builder = query_builder.bind(cust_ref);
        }

        query_builder = query_builder
            .bind(pagination.page_size as i64)
            .bind(pagination.offset() as i64);

        let rows: Vec<SalesOrderRow> = query_builder
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total_count = self.count(tenant_id, filter).await?;

        let items: Result<Vec<SalesOrder>, RepositoryError> =
            rows.into_iter().map(|row| row.to_aggregate()).collect();

        Ok(Page::new(items?, total_count, pagination))
    }

    async fn count(
        &self,
        tenant_id: &str,
        _filter: &SalesOrderFilter,
    ) -> Result<u64, RepositoryError> {
        let row: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM sales_orders WHERE tenant_id = $1")
                .bind(tenant_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0 as u64)
    }

    async fn exists_by_order_number(
        &self,
        tenant_id: &str,
        order_number: &OrderNumber,
    ) -> Result<bool, RepositoryError> {
        let row: (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM sales_orders WHERE order_number = $1 AND tenant_id = $2)",
        )
        .bind(order_number.to_string())
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0)
    }

    async fn delete(&self, tenant_id: &str, id: SalesOrderId) -> Result<(), RepositoryError> {
        let result =
            sqlx::query("DELETE FROM sales_orders WHERE id = $1 AND tenant_id = $2")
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

    async fn next_sequence(&self, tenant_id: &str, year: u16) -> Result<u32, RepositoryError> {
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
        .bind(year as i32)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(row.0 as u32)
    }
}

impl PostgresSalesOrderRepository {
    /// 插入合作伙伴记录
    async fn insert_partner(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        order_id: SalesOrderId,
        partner: &OrderPartner,
    ) -> Result<(), RepositoryError> {
        let partner_function = match partner.partner_function() {
            PartnerFunction::SoldTo => "SOLD_TO",
            PartnerFunction::ShipTo => "SHIP_TO",
            PartnerFunction::BillTo => "BILL_TO",
            PartnerFunction::Payer => "PAYER",
            _ => "OTHER",
        };

        sqlx::query(
            r#"
            INSERT INTO sales_order_partners (
                id, order_id, partner_function,
                business_partner_id, bp_number, name
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(order_id.value())
        .bind(partner_function)
        .bind(partner.business_partner_id())
        .bind(partner.bp_number())
        .bind(partner.name())
        .execute(&mut **tx)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    /// 插入行项目记录
    async fn insert_item(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        order_id: SalesOrderId,
        item: &SalesOrderItem,
    ) -> Result<(), RepositoryError> {
        let category = format!("{:?}", item.category()).to_uppercase();
        let status = format!("{:?}", item.status()).to_uppercase();

        let pricing_data = serde_json::to_value(item.pricing())
            .map_err(|e| RepositoryError::Serialization(e.to_string()))?;

        sqlx::query(
            r#"
            INSERT INTO sales_order_items (
                id, order_id, item_number, category, status,
                material_id, material_number, material_description,
                plant, storage_location,
                ordered_quantity, ordered_unit,
                confirmed_quantity, delivered_quantity, invoiced_quantity,
                pricing_data,
                requested_delivery_date, confirmed_delivery_date,
                rejection_reason_code, rejection_reason_text
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
            "#,
        )
        .bind(item.id())
        .bind(order_id.value())
        .bind(item.item_number())
        .bind(&category)
        .bind(&status)
        .bind(item.material_id())
        .bind(item.material_number())
        .bind(item.material_description())
        .bind(item.plant())
        .bind(item.storage_location())
        .bind(item.ordered_quantity().value().to_string())
        .bind(item.ordered_quantity().unit())
        .bind(Some(item.confirmed_quantity().value().to_string()))
        .bind(Some(item.delivered_quantity().value().to_string()))
        .bind(Some(item.invoiced_quantity().value().to_string()))
        .bind(&pricing_data)
        .bind(item.requested_delivery_date())
        .bind(item.confirmed_delivery_date())
        .bind(item.rejection_info().map(|r| r.code.clone()))
        .bind(item.rejection_info().map(|r| r.text.clone()))
        .execute(&mut **tx)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    /// 加载订单的关联数据（合作伙伴、行项目）
    async fn load_related_data(&self, order: &mut SalesOrder) -> Result<(), RepositoryError> {
        // Load partners
        let partners: Vec<OrderPartnerRow> = sqlx::query_as(
            r#"
            SELECT id, order_id, partner_function, business_partner_id, bp_number, name
            FROM sales_order_partners
            WHERE order_id = $1
            "#,
        )
        .bind(order.id().value())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let mut sold_to = None;
        let mut ship_to = None;
        let mut bill_to = None;
        let mut payer = None;

        for p in partners {
            let function = match p.partner_function.as_str() {
                "SOLD_TO" => PartnerFunction::SoldTo,
                "SHIP_TO" => PartnerFunction::ShipTo,
                "BILL_TO" => PartnerFunction::BillTo,
                "PAYER" => PartnerFunction::Payer,
                _ => continue,
            };

            let partner = OrderPartner::new(function, p.business_partner_id, &p.bp_number, &p.name);

            match function {
                PartnerFunction::SoldTo => sold_to = Some(partner),
                PartnerFunction::ShipTo => ship_to = Some(partner),
                PartnerFunction::BillTo => bill_to = Some(partner),
                PartnerFunction::Payer => payer = Some(partner),
                _ => {}
            }
        }

        order.load_partners(sold_to, ship_to, bill_to, payer);

        // Load items
        let items: Vec<SalesOrderItemRow> = sqlx::query_as(
            r#"
            SELECT id, order_id, item_number, category, status,
                   material_id, material_number, material_description,
                   plant, storage_location,
                   ordered_quantity, ordered_unit,
                   confirmed_quantity, delivered_quantity, invoiced_quantity,
                   pricing_data,
                   requested_delivery_date, confirmed_delivery_date,
                   rejection_reason_code, rejection_reason_text
            FROM sales_order_items
            WHERE order_id = $1
            ORDER BY item_number
            "#,
        )
        .bind(order.id().value())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let domain_items: Result<Vec<SalesOrderItem>, RepositoryError> = items
            .into_iter()
            .map(|row| {
                let ordered_qty: Decimal = row
                    .ordered_quantity
                    .parse()
                    .map_err(|e| RepositoryError::Serialization(format!("解析数量失败: {}", e)))?;
                let quantity = Quantity::new(ordered_qty, &row.ordered_unit);
                Ok(SalesOrderItem::reconstitute(
                    row.id,
                    row.item_number,
                    row.material_id,
                    row.material_number,
                    row.material_description,
                    quantity,
                    row.plant,
                    order.currency_code(),
                ))
            })
            .collect();

        order.load_items(domain_items?);

        Ok(())
    }
}
