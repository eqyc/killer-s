//! 仓库服务值对象模块
//!
//! 值对象是领域驱动设计中的重要概念，用于封装业务概念和规则。
//! 值对象具有以下特征：
//! - 不可变性：创建后不能修改
//! - 值相等性：通过值而非引用比较相等性
//! - 无副作用：方法不改变对象状态
//! - 自验证：在构造时验证业务规则

pub mod delivery_number;
pub mod hu_number;
pub mod quantity;
pub mod storage_bin_code;
pub mod warehouse_id;
pub mod warehouse_number;

pub use delivery_number::{DeliveryNumber, DeliveryNumberError};
pub use hu_number::{HUNumber, HUNumberError};
pub use quantity::{Quantity, QuantityError};
pub use storage_bin_code::{StorageBinCode, StorageBinCodeError};
pub use warehouse_id::WarehouseId;
pub use warehouse_number::{WarehouseNumber, WarehouseNumberError};
