//! 功能开关
//!
//! 动态控制服务特性的启用/禁用。

/// 功能开关配置
///
/// 用于控制服务中各项特性的启用状态。
#[derive(Debug, Default, Clone)]
pub struct FeatureFlags {
    /// 启用投影重建
    pub enable_projection_rebuilds: bool,

    /// 启用异步验证
    pub enable_async_validation: bool,
}
