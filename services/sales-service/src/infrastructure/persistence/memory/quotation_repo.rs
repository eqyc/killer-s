//! 报价单仓储 - 内存实现
//!
//! 本模块提供基于内存的报价单仓储实现，用于开发和测试。

use std::collections::HashMap;
use std::sync::RwLock;
use async_trait::async_trait;

use crate::domain::aggregates::{Quotation, QuotationId, QuotationNumber};
use crate::domain::repositories::{
    Page, Pagination, QuotationFilter, QuotationNumberGenerator, QuotationRepository,
    RepositoryError, Sort,
};

/// 内存报价单仓储
///
/// 使用 HashMap 存储报价单，适用于开发和测试环境。
/// 生产环境应使用 PostgreSQL 实现。
pub struct InMemoryQuotationRepository {
    /// 存储：tenant_id -> (quotation_id -> Quotation)
    store: RwLock<HashMap<String, HashMap<QuotationId, Quotation>>>,
}

impl InMemoryQuotationRepository {
    /// 创建新的内存仓储实例
    pub fn new() -> Self {
        Self {
            store: RwLock::new(HashMap::new()),
        }
    }
}

impl Default for InMemoryQuotationRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QuotationRepository for InMemoryQuotationRepository {
    async fn save(&self, quotation: &Quotation) -> Result<(), RepositoryError> {
        let mut store = self.store.write().map_err(|e| {
            RepositoryError::Database(format!("获取写锁失败: {}", e))
        })?;

        let tenant_store = store
            .entry(quotation.tenant_id().to_string())
            .or_insert_with(HashMap::new);

        if tenant_store.contains_key(&quotation.id()) {
            return Err(RepositoryError::Duplicate(format!(
                "报价单已存在: {}",
                quotation.id()
            )));
        }

        tenant_store.insert(quotation.id(), quotation.clone());
        Ok(())
    }

    async fn update(&self, quotation: &Quotation) -> Result<(), RepositoryError> {
        let mut store = self.store.write().map_err(|e| {
            RepositoryError::Database(format!("获取写锁失败: {}", e))
        })?;

        let tenant_store = store
            .get_mut(quotation.tenant_id())
            .ok_or_else(|| RepositoryError::NotFound(format!("租户不存在: {}", quotation.tenant_id())))?;

        if !tenant_store.contains_key(&quotation.id()) {
            return Err(RepositoryError::NotFound(format!(
                "报价单不存在: {}",
                quotation.id()
            )));
        }

        tenant_store.insert(quotation.id(), quotation.clone());
        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: QuotationId,
    ) -> Result<Option<Quotation>, RepositoryError> {
        let store = self.store.read().map_err(|e| {
            RepositoryError::Database(format!("获取读锁失败: {}", e))
        })?;

        Ok(store
            .get(tenant_id)
            .and_then(|tenant_store| tenant_store.get(&id).cloned()))
    }

    async fn find_by_number(
        &self,
        tenant_id: &str,
        number: &QuotationNumber,
    ) -> Result<Option<Quotation>, RepositoryError> {
        let store = self.store.read().map_err(|e| {
            RepositoryError::Database(format!("获取读锁失败: {}", e))
        })?;

        Ok(store.get(tenant_id).and_then(|tenant_store| {
            tenant_store
                .values()
                .find(|q| q.quotation_number().as_str() == number.as_str())
                .cloned()
        }))
    }

    async fn list(
        &self,
        tenant_id: &str,
        filter: &QuotationFilter,
        pagination: &Pagination,
        _sort: Option<&[Sort]>,
    ) -> Result<Page<Quotation>, RepositoryError> {
        let store = self.store.read().map_err(|e| {
            RepositoryError::Database(format!("获取读锁失败: {}", e))
        })?;

        let tenant_store = match store.get(tenant_id) {
            Some(s) => s,
            None => return Ok(Page::empty()),
        };

        // 应用过滤器
        let filtered: Vec<Quotation> = tenant_store
            .values()
            .filter(|q| {
                // 状态过滤
                if let Some(ref statuses) = filter.statuses {
                    if !statuses.contains(&q.status()) {
                        return false;
                    }
                }
                // 销售组织过滤
                if let Some(ref org) = filter.sales_organization {
                    if q.sales_organization() != org {
                        return false;
                    }
                }
                // 售达方过滤
                if let Some(party_id) = filter.sold_to_party_id {
                    if let Some(sold_to) = q.sold_to_party() {
                        if sold_to.business_partner_id() != party_id {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                // 有效期过滤
                if let Some(from) = filter.valid_from {
                    if q.valid_from() < from {
                        return false;
                    }
                }
                if let Some(to) = filter.valid_to {
                    if q.valid_to() > to {
                        return false;
                    }
                }
                // 客户参考号过滤
                if let Some(ref customer_ref) = filter.customer_reference {
                    if let Some(ref q_ref) = q.customer_reference() {
                        if !q_ref.contains(customer_ref) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        let total_count = filtered.len() as u64;

        // 分页
        let start = pagination.offset() as usize;
        let end = (start + pagination.page_size as usize).min(filtered.len());
        let items = if start < filtered.len() {
            filtered[start..end].to_vec()
        } else {
            vec![]
        };

        Ok(Page::new(items, total_count, pagination))
    }

    async fn count(
        &self,
        tenant_id: &str,
        filter: &QuotationFilter,
    ) -> Result<u64, RepositoryError> {
        let page = self
            .list(tenant_id, filter, &Pagination::new(1, 1000), None)
            .await?;
        Ok(page.total_count)
    }

    async fn next_sequence(&self, _tenant_id: &str, _year: u16) -> Result<u32, RepositoryError> {
        // 内存实现不需要序列
        Ok(1)
    }
}

/// 内存报价单编号生成器
///
/// 使用原子计数器生成报价单编号，适用于开发和测试环境。
pub struct InMemoryQuotationNumberGenerator {
    /// 计数器：tenant_id -> next_sequence
    counter: RwLock<HashMap<String, u32>>,
}

impl InMemoryQuotationNumberGenerator {
    /// 创建新的编号生成器实例
    pub fn new() -> Self {
        Self {
            counter: RwLock::new(HashMap::new()),
        }
    }
}

impl Default for InMemoryQuotationNumberGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QuotationNumberGenerator for InMemoryQuotationNumberGenerator {
    async fn generate(&self, tenant_id: &str) -> Result<QuotationNumber, RepositoryError> {
        let mut counter = self.counter.write().map_err(|e| {
            RepositoryError::Database(format!("获取写锁失败: {}", e))
        })?;

        let seq = counter.entry(tenant_id.to_string()).or_insert(0);
        *seq += 1;

        let year = chrono::Utc::now().format("%Y").to_string();
        let number = format!("QT-{}-{:06}", year, seq);

        Ok(QuotationNumber::new(number))
    }
}
