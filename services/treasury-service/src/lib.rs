//! 资金管理服务库
//!
//! 提供资金账户管理、现金流跟踪、付款处理等核心功能

/// API 接口层
pub mod api;
/// 应用服务层
pub mod application;
/// 配置管理
pub mod config;
/// 领域模型层
pub mod domain;
/// 基础设施层
pub mod infrastructure;
