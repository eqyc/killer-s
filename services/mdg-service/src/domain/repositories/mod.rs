//! 仓储接口模块
//!
//! 本模块定义了 MDG 服务的数据访问契约（Repository Pattern）。
//! 仓储模式是领域驱动设计（DDD）中的重要模式，用于：
//! - 封装数据访问逻辑
//! - 提供类似集合的接口操作聚合根
//! - 实现领域层与基础设施层的解耦
//!
//! 具体实现位于 infrastructure 层（如 PostgreSQL、Redis 等）。

use async_trait::async_trait;
use thiserror::Error;

use crate::domain::aggregates::{BusinessPartner, BusinessPartnerCategory, BusinessPartnerStatus};
use crate::domain::entities::RoleType;
use crate::domain::value_objects::{BpNumber, BusinessPartnerId};

/// 仓储错误类型
///
/// 定义仓储操作中可能发生的各种错误
#[derive(Error, Debug)]
pub enum RepositoryError {
    /// 实体未找到错误
    #[error("实体未找到: {0}")]
    NotFound(String),

    /// 重复实体错误（违反唯一约束）
    #[error("实体重复: {0}")]
    Duplicate(String),

    /// 乐观锁版本冲突错误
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

/// 业务伙伴查询过滤器
///
/// 用于构建业务伙伴列表查询的过滤条件。
/// 支持按类别、状态、角色类型、行业、国家等多维度过滤。
#[derive(Debug, Clone, Default)]
pub struct BusinessPartnerFilter {
    /// 按业务伙伴类别过滤（组织/个人）
    pub categories: Option<Vec<BusinessPartnerCategory>>,
    /// 按状态过滤（活跃/冻结/归档）
    pub statuses: Option<Vec<BusinessPartnerStatus>>,
    /// 按角色类型过滤（客户/供应商/员工等）
    pub role_types: Option<Vec<RoleType>>,
    /// 按行业代码过滤
    pub industry_code: Option<String>,
    /// 按国家代码过滤
    pub country_code: Option<String>,
    /// 全文搜索关键词
    pub search_term: Option<String>,
}

impl BusinessPartnerFilter {
    /// 创建空的过滤器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加类别过滤条件
    pub fn with_categories(mut self, categories: Vec<BusinessPartnerCategory>) -> Self {
        self.categories = Some(categories);
        self
    }

    /// 添加状态过滤条件
    pub fn with_statuses(mut self, statuses: Vec<BusinessPartnerStatus>) -> Self {
        self.statuses = Some(statuses);
        self
    }

    /// 添加角色类型过滤条件
    pub fn with_role_types(mut self, role_types: Vec<RoleType>) -> Self {
        self.role_types = Some(role_types);
        self
    }

    /// 添加行业过滤条件
    pub fn with_industry(mut self, code: impl Into<String>) -> Self {
        self.industry_code = Some(code.into());
        self
    }

    /// 添加国家过滤条件
    pub fn with_country(mut self, code: impl Into<String>) -> Self {
        self.country_code = Some(code.into());
        self
    }

    /// 添加搜索关键词
    pub fn with_search(mut self, term: impl Into<String>) -> Self {
        self.search_term = Some(term.into());
        self
    }
}

/// 分页参数
///
/// 用于控制查询结果的分页行为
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
    ///
    /// # 参数
    /// * `page` - 页码，最小为 1
    /// * `page_size` - 每页大小，范围为 1-100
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
///
/// 封装分页查询返回的数据和元信息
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
    ///
    /// # 参数
    /// * `items` - 当前页的数据
    /// * `total_count` - 总记录数
    /// * `pagination` - 分页参数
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
    /// 升序（A-Z, 0-9）
    Ascending,
    /// 降序（Z-A, 9-0）
    Descending,
}

/// 排序规则
///
/// 指定查询结果的排序字段和方向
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

/// 业务伙伴仓储接口
///
/// 定义业务伙伴聚合根的持久化操作契约。
/// 遵循仓储模式（Repository Pattern），提供类似集合的接口。
///
/// # 实现说明
/// - 所有方法都是异步的，支持高并发场景
/// - 实现必须是线程安全的（Send + Sync）
/// - 支持多租户隔离
#[async_trait]
pub trait BusinessPartnerRepository: Send + Sync {
    /// 保存新的业务伙伴
    ///
    /// # 参数
    /// * `bp` - 要保存的业务伙伴聚合根
    ///
    /// # 错误
    /// - `Duplicate` - 如果 BP 编号已存在
    /// - `Database` - 数据库操作失败
    async fn save(&self, bp: &BusinessPartner) -> Result<(), RepositoryError>;

    /// 更新现有业务伙伴
    ///
    /// # 参数
    /// * `bp` - 要更新的业务伙伴聚合根
    ///
    /// # 错误
    /// - `NotFound` - 业务伙伴不存在
    /// - `VersionConflict` - 乐观锁冲突
    async fn update(&self, bp: &BusinessPartner) -> Result<(), RepositoryError>;

    /// 根据 ID 查找业务伙伴
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    /// * `id` - 业务伙伴 ID
    ///
    /// # 返回
    /// 找到返回 `Some(BusinessPartner)`，未找到返回 `None`
    async fn find_by_id(
        &self,
        tenant_id: &str,
        id: BusinessPartnerId,
    ) -> Result<Option<BusinessPartner>, RepositoryError>;

    /// 根据 BP 编号查找业务伙伴
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    /// * `bp_number` - 业务伙伴编号
    ///
    /// # 返回
    /// 找到返回 `Some(BusinessPartner)`，未找到返回 `None`
    async fn find_by_bp_number(
        &self,
        tenant_id: &str,
        bp_number: &BpNumber,
    ) -> Result<Option<BusinessPartner>, RepositoryError>;

    /// 列表查询（支持过滤、分页、排序）
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    /// * `filter` - 过滤条件
    /// * `pagination` - 分页参数
    /// * `sort` - 排序规则（可选）
    ///
    /// # 返回
    /// 分页的业务伙伴列表
    async fn list(
        &self,
        tenant_id: &str,
        filter: &BusinessPartnerFilter,
        pagination: &Pagination,
        sort: Option<&[Sort]>,
    ) -> Result<Page<BusinessPartner>, RepositoryError>;

    /// 统计符合条件的记录数
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    /// * `filter` - 过滤条件
    async fn count(
        &self,
        tenant_id: &str,
        filter: &BusinessPartnerFilter,
    ) -> Result<u64, RepositoryError>;

    /// 检查 BP 编号是否已存在
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    /// * `bp_number` - 要检查的 BP 编号
    async fn exists_by_bp_number(
        &self,
        tenant_id: &str,
        bp_number: &BpNumber,
    ) -> Result<bool, RepositoryError>;

    /// 物理删除业务伙伴
    ///
    /// ⚠️ 警告：此操作不可恢复，建议使用归档状态代替
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    /// * `id` - 业务伙伴 ID
    async fn delete(
        &self,
        tenant_id: &str,
        id: BusinessPartnerId,
    ) -> Result<(), RepositoryError>;

    /// 获取下一个序列号（用于 BP 编号生成）
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    async fn next_sequence(&self, tenant_id: &str) -> Result<u64, RepositoryError>;
}

/// 业务伙伴编号生成器接口
///
/// 负责生成唯一的、符合规则的业务伙伴编号。
/// 编号格式：`BP-{租户前缀}-{序列号}`
#[async_trait]
pub trait BpNumberGenerator: Send + Sync {
    /// 为指定租户生成下一个 BP 编号
    ///
    /// # 参数
    /// * `tenant_id` - 租户标识符
    ///
    /// # 返回
    /// 新生成的唯一 BP 编号
    async fn generate(&self, tenant_id: &str) -> Result<BpNumber, RepositoryError>;
}
