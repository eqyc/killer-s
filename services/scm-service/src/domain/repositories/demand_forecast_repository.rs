//! 需求预测仓储接口

use async_trait::async_trait;

use crate::domain::aggregates::{DemandForecast, ForecastModel};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{ForecastId, LocationId, ProductId};

/// 需求预测查询过滤器
#[derive(Debug, Clone, Default)]
pub struct DemandForecastFilter {
    /// 按产品 ID 过滤
    pub product_id: Option<ProductId>,
    /// 按地点 ID 过滤
    pub location_id: Option<LocationId>,
    /// 按预测模型过滤
    pub forecast_model: Option<ForecastModel>,
    /// 只显示激活的预测
    pub only_active: bool,
}

impl DemandForecastFilter {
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

    /// 只显示激活的预测
    pub fn only_active(mut self) -> Self {
        self.only_active = true;
        self
    }
}

/// 需求预测仓储接口
///
/// 定义需求预测聚合根的持久化操作契约。
#[async_trait]
pub trait DemandForecastRepository: Send + Sync {
    /// 保存新的需求预测
    async fn save(&self, forecast: &DemandForecast) -> Result<(), RepositoryError>;

    /// 更新现有需求预测
    async fn update(&self, forecast: &DemandForecast) -> Result<(), RepositoryError>;

    /// 根据 ID 查找需求预测
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: ForecastId,
    ) -> Result<Option<DemandForecast>, RepositoryError>;

    /// 根据产品和地点查找需求预测
    async fn find_by_product_and_location(
        &self,
        tenant_id: &str,
        product_id: &ProductId,
        location_id: &LocationId,
    ) -> Result<Option<DemandForecast>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &DemandForecastFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<DemandForecast>, RepositoryError>;

    /// 删除需求预测
    async fn delete(&self, tenant_id: &str, id: ForecastId) -> Result<(), RepositoryError>;
}
