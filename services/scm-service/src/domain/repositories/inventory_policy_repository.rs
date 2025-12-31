//! 库存策略仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{InventoryPolicy, InventoryPolicyType};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{LocationId, ProductId};

/// 库存策略查询过滤器
#[derive(Debug, Clone, Default)]
pub struct InventoryPolicyFilter {
    /// 按产品 ID 过滤
    pub product_id: Option<ProductId>,
    /// 按地点 ID 过滤
    pub location_id: Option<LocationId>,
    /// 按策略类型过滤
    pub policy_type: Option<InventoryPolicyType>,
    /// 只显示激活的策略
    pub only_active: bool,
}

impl InventoryPolicyFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加产品过滤
    pub fn with_product(mut self, product_id: ProductId) -> Self {
        self.product_id = Some(product_id);
        self
    }

    /// 添加地点过滤
    pub fn with_location(mut self, location_id: LocationId) -> Self {
        self.location_id = Some(location_id);
        self
    }

    /// 只显示激活的策略
    pub fn only_active(mut self) -> Self {
        self.only_active = true;
        self
    }
}

/// 库存策略仓储接口
///
/// 定义库存策略聚合根的持久化操作契约。
#[async_trait]
pub trait InventoryPolicyRepository: Send + Sync {
    /// 保存新的库存策略
    async fn save(&self, policy: &InventoryPolicy) -> Result<(), RepositoryError>;

    /// 更新现有库存策略
    async fn update(&self, policy: &InventoryPolicy) -> Result<(), RepositoryError>;

    /// 根据 ID 查找库存策略
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<InventoryPolicy>, RepositoryError>;

    /// 根据产品和地点查找库存策略
    async fn find_by_product_and_location(
        &self,
        tenant_id: &str,
        product_id: &ProductId,
        location_id: &LocationId,
    ) -> Result<Option<InventoryPolicy>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &InventoryPolicyFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<InventoryPolicy>, RepositoryError>;

    /// 删除库存策略
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
