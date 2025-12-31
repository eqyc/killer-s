//! 计划订单仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{PlannedOrder, PlannedOrderStatus, PlannedOrderType};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{LocationId, ProductId};

/// 计划订单查询过滤器
#[derive(Debug, Clone, Default)]
pub struct PlannedOrderFilter {
    /// 按产品 ID 过滤
    pub product_id: Option<ProductId>,
    /// 按工厂代码过滤
    pub plant_code: Option<LocationId>,
    /// 按订单类型过滤
    pub order_type: Option<PlannedOrderType>,
    /// 按状态过滤
    pub status: Option<PlannedOrderStatus>,
}

impl PlannedOrderFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加产品过滤
    pub fn with_product(mut self, product_id: ProductId) -> Self {
        self.product_id = Some(product_id);
        self
    }

    /// 添加工厂过滤
    pub fn with_plant(mut self, plant_code: LocationId) -> Self {
        self.plant_code = Some(plant_code);
        self
    }

    /// 添加订单类型过滤
    pub fn with_order_type(mut self, order_type: PlannedOrderType) -> Self {
        self.order_type = Some(order_type);
        self
    }

    /// 添加状态过滤
    pub fn with_status(mut self, status: PlannedOrderStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// 计划订单仓储接口
///
/// 定义计划订单聚合根的持久化操作契约。
#[async_trait]
pub trait PlannedOrderRepository: Send + Sync {
    /// 保存新的计划订单
    async fn save(&self, order: &PlannedOrder) -> Result<(), RepositoryError>;

    /// 更新现有计划订单
    async fn update(&self, order: &PlannedOrder) -> Result<(), RepositoryError>;

    /// 根据 ID 查找计划订单
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<PlannedOrder>, RepositoryError>;

    /// 根据订单编号查找计划订单
    async fn find_by_order_number(
        &self,
        tenant_id: &str,
        order_number: &str,
    ) -> Result<Option<PlannedOrder>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &PlannedOrderFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<PlannedOrder>, RepositoryError>;

    /// 检查订单编号是否已存在
    async fn exists_by_order_number(
        &self,
        tenant_id: &str,
        order_number: &str,
    ) -> Result<bool, RepositoryError>;

    /// 删除计划订单
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
