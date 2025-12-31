//! 物料仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::aggregates::{Material, MaterialType};
use crate::domain::repositories::{Page, Pagination, RepositoryError, Sort};
use crate::domain::value_objects::{MaterialId, MaterialNumber};

/// 物料查询过滤器
#[derive(Debug, Clone, Default)]
pub struct MaterialFilter {
    /// 按物料类型过滤
    pub material_types: Option<Vec<MaterialType>>,
    /// 按物料组过滤
    pub material_group: Option<String>,
    /// 搜索关键词（物料编号或描述）
    pub search_term: Option<String>,
    /// 只显示激活的物料
    pub only_active: bool,
    /// 批次管理标志
    pub batch_management_required: Option<bool>,
}

impl MaterialFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加物料类型过滤
    pub fn with_material_types(mut self, types: Vec<MaterialType>) -> Self {
        self.material_types = Some(types);
        self
    }

    /// 添加搜索关键词
    pub fn with_search(mut self, term: impl Into<String>) -> Self {
        self.search_term = Some(term.into());
        self
    }

    /// 只显示激活的物料
    pub fn only_active(mut self) -> Self {
        self.only_active = true;
        self
    }
}

/// 物料仓储接口
///
/// 定义物料聚合根的持久化操作契约。
#[async_trait]
pub trait MaterialRepository: Send + Sync {
    /// 保存新的物料
    async fn save(&self, material: &Material) -> Result<(), RepositoryError>;

    /// 更新现有物料
    async fn update(&self, material: &Material) -> Result<(), RepositoryError>;

    /// 根据 ID 查找物料
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: MaterialId,
    ) -> Result<Option<Material>, RepositoryError>;

    /// 根据物料编号查找物料
    async fn find_by_material_number(
        &self,
        tenant_id: &str,
        material_number: &MaterialNumber,
    ) -> Result<Option<Material>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &MaterialFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<Material>, RepositoryError>;

    /// 检查物料编号是否已存在
    async fn exists_by_material_number(
        &self,
        tenant_id: &str,
        material_number: &MaterialNumber,
    ) -> Result<bool, RepositoryError>;

    /// 删除物料（逻辑删除）
    async fn delete(&self, tenant_id: &str, id: MaterialId) -> Result<(), RepositoryError>;
}
