//! 质量管理服务
//!
//! 提供质量检验、质量计划、不合格品处理等质量管理功能
//! 采用 DDD 分层架构设计

/// API 接口层 - 提供 REST 和 gRPC 接口
pub mod api;
/// 应用服务层 - 处理业务用例和编排
pub mod application;
/// 配置模块 - 服务配置和功能开关
pub mod config;
/// 领域层 - 核心业务逻辑
pub mod domain;
/// 基础设施层 - 外部依赖和技术实现
pub mod infrastructure;
