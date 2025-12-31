//! 仓储接口模块
//!
//! 本模块定义了 Warehouse 服务的数据访问契约（Repository Pattern）。
//! 仓储模式是领域驱动设计（DDD）中的重要模式，用于：
//! - 封装数据访问逻辑
//! - 提供类似集合的接口操作聚合根
//! - 实现领域层与基础设施层的解耦
//!
//! 具体实现位于 infrastructure 层（如 PostgreSQL、Redis 等）。

use async_trait::async_trait;
use thiserror::Error;
use uuid::Uuid;

use crate::domain::aggregates::{
    DeliveryStatus, HandlingUnit, InboundDelivery, OutboundDelivery, Warehouse, WarehouseOrder,
    WarehouseTaskStatus,
};
use crate::domain::value_objects::{DeliveryNumber, HUNumber, WarehouseId, WarehouseNumber};

/// 仓储错误类型
#[derive(Error, Debug)]
pub enum RepositoryError {
    /// 实体未找到
    #[error("实体未找到: {0}")]
    NotFound(String),

    /// 重复实体（违反唯一约束）
    #[error("实体重复: {0}")]
    Duplicate(String),

    /// 乐观锁版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },

    /// 数据库操作错误
    #[error("数据库错误: {0}")]
    Database(String),

    /// 数据库连接错误
    #[error("连接错误: {0}")]
    Connection(String),

    /// 序列化/反序列化错误
    #[error("序列化错误: {0}")]
    Serialization(String),
}

/// 分页参数
#[derive(Debug, Clone)]
pub struct Pagination {
    /// 当前页码（从 1 开始）
    pub page: u32,
    /// 每页记录数
    pub page_size: u32,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

impl Pagination {
    /// 创建分页参数
    pub fn new(page: u32, page_size: u32) -> Self {
        Self {
            page: page.max(1),
            page_size: page_size.clamp(1, 100),
        }
    }

    /// 计算数据库查询的偏移量
    pub fn offset(&self) -> u32 {
        (self.page - 1) * self.page_size
    }
}

/// 分页结果
#[derive(Debug, Clone)]
pub struct Page<T> {
    /// 当前页的数据项
    pub items: Vec<T>,
    /// 总记录数
    pub total_count: u64,
    /// 总页数
    pub total_pages: u32,
    /// 当前页码
    pub current_page: u32,
    /// 每页大小
    pub page_size: u32,
}

impl<T> Page<T> {
    /// 从查询结果创建分页响应
    pub fn new(items: Vec<T>, total_count: u64, pagination: &Pagination) -> Self {
        let total_pages = ((total_count as f64) / (pagination.page_size as f64)).ceil() as u32;
        Self {
            items,
            total_count,
            total_pages,
            current_page: pagination.page,
            page_size: pagination.page_size,
        }
    }

    /// 创建空的分页结果
    pub fn empty() -> Self {
        Self {
            items: vec![],
            total_count: 0,
            total_pages: 0,
            current_page: 1,
            page_size: 20,
        }
    }
}

/// 仓库仓储接口
///
/// 定义仓库聚合根的持久化操作契约。
#[async_trait]
pub trait WarehouseRepository: Send + Sync {
    /// 保存新的仓库
    async fn save(&self, warehouse: &Warehouse) -> Result<(), RepositoryError>;

    /// 更新现有仓库
    async fn update(&self, warehouse: &Warehouse) -> Result<(), RepositoryError>;

    /// 根据ID查找仓库
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: WarehouseId,
    ) -> Result<Option<Warehouse>, RepositoryError>;

    /// 根据仓库编号查找仓库
    async fn find_by_warehouse_number(
        &self,
        tenant_id: &str,
        warehouse_number: &WarehouseNumber,
    ) -> Result<Option<Warehouse>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        pagination: &Pagination,
    ) -> Result<Page<Warehouse>, RepositoryError>;

    /// 检查仓库编号是否已存在
    async fn exists_by_warehouse_number(
        &self,
        tenant_id: &str,
        warehouse_number: &WarehouseNumber,
    ) -> Result<bool, RepositoryError>;

    /// 删除仓库
    async fn delete(&self, tenant_id: &str, id: WarehouseId) -> Result<(), RepositoryError>;
}

/// 处理单元仓储接口
///
/// 定义处理单元聚合根的持久化操作契约。
#[async_trait]
pub trait HandlingUnitRepository: Send + Sync {
    /// 保存新的处理单元
    async fn save(&self, hu: &HandlingUnit) -> Result<(), RepositoryError>;

    /// 更新现有处理单元
    async fn update(&self, hu: &HandlingUnit) -> Result<(), RepositoryError>;

    /// 根据ID查找处理单元
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<HandlingUnit>, RepositoryError>;

    /// 根据HU编号查找处理单元
    async fn find_by_hu_number(
        &self,
        tenant_id: &str,
        hu_number: &HUNumber,
    ) -> Result<Option<HandlingUnit>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        warehouse_number: Option<&WarehouseNumber>,
        pagination: &Pagination,
    ) -> Result<Page<HandlingUnit>, RepositoryError>;

    /// 删除处理单元
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}

/// 入库交货仓储接口
///
/// 定义入库交货聚合根的持久化操作契约。
#[async_trait]
pub trait InboundDeliveryRepository: Send + Sync {
    /// 保存新的入库交货
    async fn save(&self, delivery: &InboundDelivery) -> Result<(), RepositoryError>;

    /// 更新现有入库交货
    async fn update(&self, delivery: &InboundDelivery) -> Result<(), RepositoryError>;

    /// 根据ID查找入库交货
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<InboundDelivery>, RepositoryError>;

    /// 根据交货单号查找入库交货
    async fn find_by_delivery_number(
        &self,
        tenant_id: &str,
        delivery_number: &DeliveryNumber,
    ) -> Result<Option<InboundDelivery>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        status: Option<DeliveryStatus>,
        pagination: &Pagination,
    ) -> Result<Page<InboundDelivery>, RepositoryError>;

    /// 根据供应商查询
    async fn find_by_vendor(
        &self,
        tenant_id: &str,
        vendor_id: Uuid,
        pagination: &Pagination,
    ) -> Result<Page<InboundDelivery>, RepositoryError>;

    /// 删除入库交货
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}

/// 出库交货仓储接口
///
/// 定义出库交货聚合根的持久化操作契约。
#[async_trait]
pub trait OutboundDeliveryRepository: Send + Sync {
    /// 保存新的出库交货
    async fn save(&self, delivery: &OutboundDelivery) -> Result<(), RepositoryError>;

    /// 更新现有出库交货
    async fn update(&self, delivery: &OutboundDelivery) -> Result<(), RepositoryError>;

    /// 根据ID查找出库交货
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<OutboundDelivery>, RepositoryError>;

    /// 根据交货单号查找出库交货
    async fn find_by_delivery_number(
        &self,
        tenant_id: &str,
        delivery_number: &DeliveryNumber,
    ) -> Result<Option<OutboundDelivery>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        status: Option<DeliveryStatus>,
        pagination: &Pagination,
    ) -> Result<Page<OutboundDelivery>, RepositoryError>;

    /// 根据客户查询
    async fn find_by_customer(
        &self,
        tenant_id: &str,
        customer_id: Uuid,
        pagination: &Pagination,
    ) -> Result<Page<OutboundDelivery>, RepositoryError>;

    /// 删除出库交货
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}

/// 仓库订单仓储接口
///
/// 定义仓库订单聚合根的持久化操作契约。
#[async_trait]
pub trait WarehouseOrderRepository: Send + Sync {
    /// 保存新的仓库订单
    async fn save(&self, order: &WarehouseOrder) -> Result<(), RepositoryError>;

    /// 更新现有仓库订单
    async fn update(&self, order: &WarehouseOrder) -> Result<(), RepositoryError>;

    /// 根据ID查找仓库订单
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: Uuid,
    ) -> Result<Option<WarehouseOrder>, RepositoryError>;

    /// 根据订单编号查找仓库订单
    async fn find_by_wo_number(
        &self,
        tenant_id: &str,
        wo_number: &str,
    ) -> Result<Option<WarehouseOrder>, RepositoryError>;

    /// 列表查询
    async fn list(
        &self,
        tenant_id: &str,
        status: Option<WarehouseTaskStatus>,
        pagination: &Pagination,
    ) -> Result<Page<WarehouseOrder>, RepositoryError>;

    /// 根据参考单据查询
    async fn find_by_reference(
        &self,
        tenant_id: &str,
        reference_document: &str,
        pagination: &Pagination,
    ) -> Result<Page<WarehouseOrder>, RepositoryError>;

    /// 删除仓库订单
    async fn delete(&self, tenant_id: &str, id: Uuid) -> Result<(), RepositoryError>;
}
