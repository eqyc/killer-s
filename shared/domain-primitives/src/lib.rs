//! 领域基元库
//!
//! 提供企业应用中常用的领域原语类型，
//! 包括货币、数量、时间段等值对象。
//!
//! # 模块
//! - [`entity_id`] - 实体标识
//! - [`error`] - 领域错误
//! - [`money`] - 货币金额
//! - [`period`] - 时间段
//! - [`quantity`] - 数量单位

/// 实体标识模块
pub mod entity_id;

/// 领域错误模块
pub mod error;

/// 货币金额模块
pub mod money;

/// 时间段模块
pub mod period;

/// 数量单位模块
pub mod quantity;

pub use entity_id::EntityId;
pub use error::DomainError;
pub use money::Money;
pub use period::Period;
pub use quantity::Quantity;
