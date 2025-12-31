//! 货物移动仓储接口

use async_trait::async_trait;
use chrono::NaiveDateTime;
use uuid::Uuid;

use crate::domain::aggregates::{GoodsMovement, MovementType};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{MaterialId, PlantCode};

/// 货物移动查询过滤器
#[derive(Debug, Clone, Default)]
pub struct GoodsMovementFilter {
    /// 按物料过滤
    pub material_id: Option<MaterialId>,
    /// 按工厂过滤
    pub plant_code: Option<PlantCode>,
    /// 按移动类型过滤
    pub movement_type: Option<MovementType>,
    /// 日期范围过滤（起始日期）
    pub from_date: Option<NaiveDateTime>,
    /// 日期范围过滤（结束日期）
    pub to_date: Option<NaiveDateTime>,
}

/// 货物移动仓储接口
#[async_trait]
pub trait GoodsMovementRepository: Send + Sync {
    /// 保存新的货物移动
    async fn save(&self, movement: &GoodsMovement) -> Result<(), RepositoryError>;

    /// 根据 ID 查找货物移动
    async fn find_by_id(&self, tenant_id: &str, id: Uuid) -> Result<Option<GoodsMovement>, RepositoryError>;

    /// 根据凭证编号查找货物移动
    async fn find_by_document_number(
        &self,
        tenant_id: &str,
        document_number: &str,
        fiscal_year: i32,
    ) -> Result<Vec<GoodsMovement>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        filter: &GoodsMovementFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<GoodsMovement>, RepositoryError>;
}
