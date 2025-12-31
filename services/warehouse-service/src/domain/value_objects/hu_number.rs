//! 处理单元编号值对象
//!
//! 封装处理单元(Handling Unit)的唯一编号。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 处理单元编号错误
#[derive(Error, Debug)]
pub enum HUNumberError {
    /// 编号为空
    #[error("处理单元编号不能为空")]
    Empty,
    /// 编号过长
    #[error("处理单元编号长度不能超过 {max} 个字符，当前为 {actual} 个字符")]
    TooLong { max: usize, actual: usize },
}

/// 处理单元编号值对象
///
/// HU（Handling Unit）是物流中的基本包装单位，如托盘、纸箱、容器等。
/// HU编号用于唯一标识一个处理单元。
///
/// # 示例
/// ```
/// use warehouse_service::domain::value_objects::HUNumber;
///
/// let hu = HUNumber::new("HU000001").unwrap();
/// assert_eq!(hu.value(), "HU000001");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HUNumber(String);

impl HUNumber {
    /// 最大长度
    pub const MAX_LENGTH: usize = 20;

    /// 创建新的处理单元编号
    ///
    /// # 参数
    /// * `number` - 编号字符串
    ///
    /// # 错误
    /// - 如果编号为空，返回 `Empty`
    /// - 如果编号过长，返回 `TooLong`
    pub fn new(number: impl Into<String>) -> Result<Self, HUNumberError> {
        let number = number.into();

        if number.is_empty() {
            return Err(HUNumberError::Empty);
        }

        if number.len() > Self::MAX_LENGTH {
            return Err(HUNumberError::TooLong {
                max: Self::MAX_LENGTH,
                actual: number.len(),
            });
        }

        Ok(Self(number))
    }

    /// 生成新的处理单元编号
    ///
    /// 格式: HU{timestamp}{random}
    pub fn generate() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let random = uuid::Uuid::new_v4().as_u128() % 10000;
        Self(format!("HU{}{:04}", timestamp, random))
    }

    /// 获取编号值
    pub fn value(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HUNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for HUNumber {
    type Err = HUNumberError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let hu = HUNumber::new("HU000001").unwrap();
        assert_eq!(hu.value(), "HU000001");
    }

    #[test]
    fn test_new_empty() {
        let result = HUNumber::new("");
        assert!(matches!(result, Err(HUNumberError::Empty)));
    }

    #[test]
    fn test_new_too_long() {
        let long_number = "HU".to_string() + &"0".repeat(20);
        let result = HUNumber::new(long_number);
        assert!(matches!(result, Err(HUNumberError::TooLong { .. })));
    }

    #[test]
    fn test_generate() {
        let hu1 = HUNumber::generate();
        let hu2 = HUNumber::generate();
        // 生成的编号应该不同
        assert_ne!(hu1, hu2);
        // 应该以 HU 开头
        assert!(hu1.value().starts_with("HU"));
    }

    #[test]
    fn test_serialization() {
        let hu = HUNumber::new("HU123456").unwrap();
        let json = serde_json::to_string(&hu).unwrap();
        let deserialized: HUNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(hu, deserialized);
    }
}
