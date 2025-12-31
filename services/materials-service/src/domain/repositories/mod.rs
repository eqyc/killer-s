//! 仓储接口模块
//!
//! 本模块定义了 Materials 服务的数据访问契约（Repository Pattern）。
//! 仓储模式是领域驱动设计（DDD）中的重要模式，用于：
//! - 封装数据访问逻辑
//! - 提供类似集合的接口操作聚合根
//! - 实现领域层与基础设施层的解耦
//!
//! 具体实现位于 infrastructure 层（如 PostgreSQL、Redis 等）。

use async_trait::async_trait;
use thiserror::Error;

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

mod material_repository;
mod vendor_repository;
mod purchase_order_repository;
mod purchase_requisition_repository;
mod goods_movement_repository;

pub use material_repository::*;
pub use vendor_repository::*;
pub use purchase_order_repository::*;
pub use purchase_requisition_repository::*;
pub use goods_movement_repository::*;
