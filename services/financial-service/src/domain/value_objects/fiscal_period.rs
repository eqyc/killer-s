//! 会计期间值对象
//!
//! 用于表示会计年度和期间。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 会计期间错误
#[derive(Error, Debug)]
pub enum FiscalPeriodError {
    /// 会计年度无效
    #[error("会计年度无效: {0}，必须在 1900-2999 之间")]
    InvalidYear(i32),
    /// 会计期间无效
    #[error("会计期间无效: {0}，必须在 1-16 之间")]
    InvalidPeriod(i32),
}

/// 会计期间值对象
///
/// 表示会计年度和期间的组合。
/// - 期间 1-12 为常规期间
/// - 期间 13-16 为特殊期间（用于年末调整）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FiscalPeriod {
    /// 会计年度（4 位数字）
    year: i32,
    /// 会计期间（1-16）
    period: i32,
}

impl FiscalPeriod {
    /// 常规期间最小值
    pub const REGULAR_PERIOD_MIN: i32 = 1;
    /// 常规期间最大值
    pub const REGULAR_PERIOD_MAX: i32 = 12;
    /// 特殊期间最小值
    pub const SPECIAL_PERIOD_MIN: i32 = 13;
    /// 特殊期间最大值
    pub const SPECIAL_PERIOD_MAX: i32 = 16;
    /// 最小会计年度
    pub const MIN_YEAR: i32 = 1900;
    /// 最大会计年度
    pub const MAX_YEAR: i32 = 2999;

    /// 创建新的会计期间
    ///
    /// # 参数
    /// * `year` - 会计年度（1900-2999）
    /// * `period` - 会计期间（1-16）
    ///
    /// # 错误
    /// - 如果年度不在有效范围内，返回 `InvalidYear` 错误
    /// - 如果期间不在有效范围内，返回 `InvalidPeriod` 错误
    pub fn new(year: i32, period: i32) -> Result<Self, FiscalPeriodError> {
        if year < Self::MIN_YEAR || year > Self::MAX_YEAR {
            return Err(FiscalPeriodError::InvalidYear(year));
        }

        if period < Self::REGULAR_PERIOD_MIN || period > Self::SPECIAL_PERIOD_MAX {
            return Err(FiscalPeriodError::InvalidPeriod(period));
        }

        Ok(Self { year, period })
    }

    /// 获取会计年度
    pub fn year(&self) -> i32 {
        self.year
    }

    /// 获取会计期间
    pub fn period(&self) -> i32 {
        self.period
    }

    /// 判断是否为常规期间
    pub fn is_regular_period(&self) -> bool {
        self.period >= Self::REGULAR_PERIOD_MIN && self.period <= Self::REGULAR_PERIOD_MAX
    }

    /// 判断是否为特殊期间
    pub fn is_special_period(&self) -> bool {
        self.period >= Self::SPECIAL_PERIOD_MIN && self.period <= Self::SPECIAL_PERIOD_MAX
    }

    /// 获取下一个期间
    ///
    /// # 返回
    /// 如果当前是常规期间的最后一个月，返回下一年的第一个期间
    /// 如果当前是特殊期间，返回 None
    pub fn next(&self) -> Option<Self> {
        if self.is_special_period() {
            return None;
        }

        if self.period == Self::REGULAR_PERIOD_MAX {
            Self::new(self.year + 1, 1).ok()
        } else {
            Self::new(self.year, self.period + 1).ok()
        }
    }

    /// 获取上一个期间
    ///
    /// # 返回
    /// 如果当前是第一个期间，返回上一年的最后一个期间
    /// 如果当前是特殊期间，返回 None
    pub fn prev(&self) -> Option<Self> {
        if self.is_special_period() {
            return None;
        }

        if self.period == Self::REGULAR_PERIOD_MIN {
            Self::new(self.year - 1, Self::REGULAR_PERIOD_MAX).ok()
        } else {
            Self::new(self.year, self.period - 1).ok()
        }
    }

    /// 格式化为字符串（YYYY/PP）
    pub fn to_string_formatted(&self) -> String {
        format!("{:04}/{:02}", self.year, self.period)
    }
}

impl fmt::Display for FiscalPeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}/{:02}", self.year, self.period)
    }
}

impl PartialOrd for FiscalPeriod {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FiscalPeriod {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.year.cmp(&other.year) {
            std::cmp::Ordering::Equal => self.period.cmp(&other.period),
            ordering => ordering,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let period = FiscalPeriod::new(2024, 1).unwrap();
        assert_eq!(period.year(), 2024);
        assert_eq!(period.period(), 1);
    }

    #[test]
    fn test_new_invalid_year() {
        let result = FiscalPeriod::new(1800, 1);
        assert!(matches!(result, Err(FiscalPeriodError::InvalidYear(_))));
    }

    #[test]
    fn test_new_invalid_period() {
        let result = FiscalPeriod::new(2024, 17);
        assert!(matches!(result, Err(FiscalPeriodError::InvalidPeriod(_))));
    }

    #[test]
    fn test_is_regular_period() {
        let regular = FiscalPeriod::new(2024, 6).unwrap();
        assert!(regular.is_regular_period());
        assert!(!regular.is_special_period());
    }

    #[test]
    fn test_is_special_period() {
        let special = FiscalPeriod::new(2024, 13).unwrap();
        assert!(special.is_special_period());
        assert!(!special.is_regular_period());
    }

    #[test]
    fn test_next() {
        let period = FiscalPeriod::new(2024, 6).unwrap();
        let next = period.next().unwrap();
        assert_eq!(next.year(), 2024);
        assert_eq!(next.period(), 7);

        let last_period = FiscalPeriod::new(2024, 12).unwrap();
        let next_year = last_period.next().unwrap();
        assert_eq!(next_year.year(), 2025);
        assert_eq!(next_year.period(), 1);

        let special = FiscalPeriod::new(2024, 13).unwrap();
        assert!(special.next().is_none());
    }

    #[test]
    fn test_prev() {
        let period = FiscalPeriod::new(2024, 6).unwrap();
        let prev = period.prev().unwrap();
        assert_eq!(prev.year(), 2024);
        assert_eq!(prev.period(), 5);

        let first_period = FiscalPeriod::new(2024, 1).unwrap();
        let prev_year = first_period.prev().unwrap();
        assert_eq!(prev_year.year(), 2023);
        assert_eq!(prev_year.period(), 12);
    }

    #[test]
    fn test_ordering() {
        let p1 = FiscalPeriod::new(2024, 1).unwrap();
        let p2 = FiscalPeriod::new(2024, 2).unwrap();
        let p3 = FiscalPeriod::new(2025, 1).unwrap();

        assert!(p1 < p2);
        assert!(p2 < p3);
        assert!(p1 < p3);
    }

    #[test]
    fn test_display() {
        let period = FiscalPeriod::new(2024, 6).unwrap();
        assert_eq!(format!("{}", period), "2024/06");
    }

    #[test]
    fn test_serialization() {
        let period = FiscalPeriod::new(2024, 6).unwrap();
        let json = serde_json::to_string(&period).unwrap();
        let deserialized: FiscalPeriod = serde_json::from_str(&json).unwrap();
        assert_eq!(period, deserialized);
    }
}
