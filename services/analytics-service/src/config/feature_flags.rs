//! 功能开关
//!
//! 动态控制服务特性的启用/禁用，
//! 支持灰度发布和 A/B 测试。

/// 功能开关配置
///
/// 用于控制服务中各项特性的启用状态，
/// 支持运行时动态调整。
///
/// # 使用场景
/// - 新功能灰度发布
/// - 性能敏感操作的开关控制
/// - A/B 测试特性切换
#[derive(Debug, Default, Clone)]
pub struct FeatureFlags {
    /// 启用投影重建
    ///
    /// 当设置为 `true` 时，允许触发 CQRS 读模型的完整重建。
    /// 这是一个资源密集型操作，生产环境谨慎使用。
    pub enable_projection_rebuilds: bool,

    /// 启用异步验证
    ///
    /// 当设置为 `true` 时，数据验证将异步执行，
    /// 可提高写入吞吐量，但可能延迟错误发现。
    pub enable_async_validation: bool,
}
