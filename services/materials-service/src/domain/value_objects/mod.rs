//! 领域值对象模块
//!
//! 值对象是领域驱动设计（DDD）中的核心概念之一。
//! 值对象的特点：
//! - 不可变（Immutable）
//! - 通过值相等性比较（而非引用）
//! - 没有独立的生命周期
//! - 可以自由替换
//!
//! 本模块包含以下值对象：
//! - `MaterialId` - 物料 ID
//! - `MaterialNumber` - 物料编号
//! - `PlantCode` - 工厂代码
//! - `StorageLocation` - 存储地点
//! - `Quantity` - 数量和计量单位
//! - `Money` - 货币金额（高精度）

mod material_id;
mod material_number;
mod plant_code;
mod storage_location;
mod quantity;
mod money;

pub use material_id::*;
pub use material_number::*;
pub use plant_code::*;
pub use storage_location::*;
pub use quantity::*;
pub use money::*;
