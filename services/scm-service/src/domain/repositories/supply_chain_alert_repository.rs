//! 供应链预警仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{AlertSeverity, AlertType, SupplyChainAlert};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{LocationId, ProductId};

/// 供应链预警查询过滤器
#[derive(Debug, Clone, Default)]
pub struct SupplyChainAlertFilter {
    /// 按产品 ID 过滤
    pub product_id: Option<ProductId>,
    /// 按地点 ID 过滤
    pub location_id: Option<LocationId>,
    /// 按预警类型过滤
    pub alert_type: Option<AlertType>,
    /// 按最小严重程度过滤
    pub min_severity: Option<AlertSeverity>,
    /// 只显示未解决的预警
    pub only_unresolved: bool,
}

impl SupplyChainAlertFilter {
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

    /// 添加预警类型过滤
    pub fn with_alert_type(mut self, alert_type: AlertType) -> Self {
        self.alert_type = Some(alert_type);
        self
    }

    /// 添加最小严重程度过滤
    pub fn with_min_severity(mut self, severity: AlertSeverity) -> Self {
        self.min_severity = Some(severity);
        self
    }

    /// 只显示未解决的预警
    pub fn only_unresolved(mut self) -> Self {
        self.only_unresolved = true;
        self
    }
}

/// 供应链预警仓储接口
///
/// 定义供应链预警聚合根的持久化操作契约。
#[async_trait]
pub trait SupplyChainAlertRepository: Send + Sync {
    /// 保存新的供应链预警
    async fn save(&self, alert: &SupplyChainAlert) -> Result<(), RepositoryError>;

    /// 更新现有供应链预警
    async fn update(&self, alert: &SupplyChainAlert) -> Result<(), RepositoryError>;

    /// 根据 ID 查找供应链预警
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<SupplyChainAlert>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &SupplyChainAlertFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<SupplyChainAlert>, RepositoryError>;

    /// 统计未解决的预警数量
    async fn count_unresolved(&self, tenant_id: &str) -> Result<u64, RepositoryError>;

    /// 删除供应链预警
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
