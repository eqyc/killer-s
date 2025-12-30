//! 数量值对象
//!
//! 提供带单位的数量表示。

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;

/// 数量
///
/// 不可变值对象，表示带单位的数量。
/// 用于物料数量、重量、体积等业务场景。
///
/// # 示例
/// ```ignore
/// let weight = Quantity::new(dec!(10.5), "kg");
/// let volume = Quantity::new(dec!(100), "L");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    /// 数值
    value: Decimal,
    /// 单位代码
    unit: &'static str,
}

impl Quantity {
    /// 创建数量
    ///
    /// # 参数
    /// * `value` - 数值
    /// * `unit` - 单位代码（如 "kg", "L", "EA"）
    pub fn new(value: Decimal, unit: &'static str) -> Self {
        Self { value, unit }
    }

    /// 获取数值
    pub fn value(&self) -> Decimal {
        self.value
    }

    /// 获取单位代码
    pub fn unit(&self) -> &str {
        self.unit
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit)
    }
}

/// 单元测试
#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_quantity_creation() {
        let q = Quantity::new(dec!(10.5), "kg");
        assert_eq!(q.value(), dec!(10.5));
        assert_eq!(q.unit(), "kg");
    }
}
