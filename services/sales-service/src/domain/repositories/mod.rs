//! 仓储接口模块
//!
//! 本模块定义了 Sales 服务的数据访问契约（Repository Pattern）。
//! 仓储模式是领域驱动设计（DDD）中的重要模式，用于：
//! - 封装数据访问逻辑
//! - 提供类似集合的接口操作聚合根
//! - 实现领域层与基础设施层的解耦
//!
//! 具体实现位于 infrastructure 层（如 PostgreSQL、Redis 等）。

use async_trait::async_trait;
use thiserror::Error;

use crate::domain::aggregates::{SalesOrder, SalesOrderStatus, SalesOrderType};
use crate::domain::value_objects::{OrderNumber, SalesOrderId};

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

/// 销售订单查询过滤器
#[derive(Debug, Clone, Default)]
pub struct SalesOrderFilter {
    /// 按订单类型过滤
    pub order_types: Option<Vec<SalesOrderType>>,
    /// 按订单状态过滤
    pub statuses: Option<Vec<SalesOrderStatus>>,
    /// 按销售组织过滤
    pub sales_organization: Option<String>,
    /// 按售达方ID过滤
    pub sold_to_party_id: Option<uuid::Uuid>,
    /// 按物料ID过滤
    pub material_id: Option<uuid::Uuid>,
    /// 订单日期起始
    pub order_date_from: Option<chrono::NaiveDateTime>,
    /// 订单日期结束
    pub order_date_to: Option<chrono::NaiveDateTime>,
    /// 交货日期起始
    pub delivery_date_from: Option<chrono::NaiveDateTime>,
    /// 交货日期结束
    pub delivery_date_to: Option<chrono::NaiveDateTime>,
    /// 客户参考号
    pub customer_reference: Option<String>,
    /// 全文搜索关键词
    pub search_term: Option<String>,
}

impl SalesOrderFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加订单类型过滤
    pub fn with_order_types(mut self, types: Vec<SalesOrderType>) -> Self {
        self.order_types = Some(types);
        self
    }

    /// 添加状态过滤
    pub fn with_statuses(mut self, statuses: Vec<SalesOrderStatus>) -> Self {
        self.statuses = Some(statuses);
        self
    }

    /// 添加销售组织过滤
    pub fn with_sales_organization(mut self, org: impl Into<String>) -> Self {
        self.sales_organization = Some(org.into());
        self
    }

    /// 添加售达方过滤
    pub fn with_sold_to_party(mut self, party_id: uuid::Uuid) -> Self {
        self.sold_to_party_id = Some(party_id);
        self
    }

    /// 添加订单日期范围过滤
    pub fn with_order_date_range(
        mut self,
        from: Option<chrono::NaiveDateTime>,
        to: Option<chrono::NaiveDateTime>,
    ) -> Self {
        self.order_date_from = from;
        self.order_date_to = to;
        self
    }

    /// 添加搜索关键词
    pub fn with_search(mut self, term: impl Into<String>) -> Self {
        self.search_term = Some(term.into());
        self
    }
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

/// 排序方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// 升序
    Ascending,
    /// 降序
    Descending,
}

/// 排序规则
#[derive(Debug, Clone)]
pub struct Sort {
    /// 排序字段名
    pub field: String,
    /// 排序方向
    pub direction: SortDirection,
}

impl Sort {
    /// 创建升序排序规则
    pub fn asc(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            direction: SortDirection::Ascending,
        }
    }

    /// 创建降序排序规则
    pub fn desc(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            direction: SortDirection::Descending,
        }
    }
}

/// 销售订单仓储接口
///
/// 定义销售订单聚合根的持久化操作契约。
#[async_trait]
pub trait SalesOrderRepository: Send + Sync {
    /// 保存新的销售订单
    async fn save(&self, order: &SalesOrder) -> Result<(), RepositoryError>;

    /// 更新现有销售订单
    async fn update(&self, order: &SalesOrder) -> Result<(), RepositoryError>;

    /// 根据ID查找销售订单
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: SalesOrderId,
    ) -> Result<Option<SalesOrder>, RepositoryError>;

    /// 根据订单编号查找销售订单
    async fn find_by_order_number(
        &self,
        tenant_id: &str,
        order_number: &OrderNumber,
    ) -> Result<Option<SalesOrder>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    async fn list(
        &self,
        tenant_id: &str,
        filter: &SalesOrderFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<SalesOrder>, RepositoryError>;

    /// 统计符合条件的记录数
    async fn count(
        &self,
        tenant_id: &str,
        filter: &SalesOrderFilter,
    ) -> Result<u64, RepositoryError>;

    /// 检查订单编号是否已存在
    async fn exists_by_order_number(
        &self,
        tenant_id: &str,
        order_number: &OrderNumber,
    ) -> Result<bool, RepositoryError>;

    /// 物理删除销售订单
    ///
    /// ⚠️ 警告：此操作不可恢复，建议使用取消状态代替
    async fn delete(
        &self,
        tenant_id: &str,
        id: SalesOrderId,
    ) -> Result<(), RepositoryError>;

    /// 获取下一个序列号（用于订单编号生成）
    async fn next_sequence(&self, tenant_id: &str, year: u16) -> Result<u32, RepositoryError>;
}

/// 订单编号生成器接口
#[async_trait]
pub trait OrderNumberGenerator: Send + Sync {
    /// 为指定租户生成下一个订单编号
    async fn generate(&self, tenant_id: &str) -> Result<OrderNumber, RepositoryError>;
}

mod quotation_repository;
pub use quotation_repository::*;
