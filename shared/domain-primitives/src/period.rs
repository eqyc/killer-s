//! 时间段值对象
//!
//! 提供时间段表示，支持开放式结束日期。

use crate::error::DomainError;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

/// 时间段
///
/// 不可变值对象，表示一个时间范围。
/// 支持开放式结束（无结束日期）。
///
/// # 示例
/// ```ignore
/// let validity = Period::new(start_date, Some(end_date))?;
/// let open_ended = Period::new(start_date, None)?;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    /// 开始时间
    start: NaiveDateTime,
    /// 结束时间（可选，None 表示开放式）
    end: Option<NaiveDateTime>,
}

impl Period {
    /// 创建时间段
    ///
    /// # 参数
    /// * `start` - 开始时间
    /// * `end` - 结束时间（可选）
    ///
    /// # 错误
    /// 如果结束时间早于开始时间，返回 `InvalidPeriod` 错误。
    pub fn new(start: NaiveDateTime, end: Option<NaiveDateTime>) -> Result<Self, DomainError> {
        if let Some(e) = end
            && start > e
        {
            return Err(DomainError::InvalidPeriod {
                start: start.to_string(),
                end: e.to_string(),
            });
        }
        Ok(Self { start, end })
    }

    /// 检查日期是否在时间段内
    ///
    /// # 参数
    /// * `date` - 要检查的日期
    pub fn contains(&self, date: NaiveDateTime) -> bool {
        if date < self.start {
            return false;
        }
        match self.end {
            Some(end_date) => date <= end_date,
            None => true,
        }
    }
}

/// 单元测试
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_period_validation() {
        let start = NaiveDate::from_ymd_opt(2023, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let end = NaiveDate::from_ymd_opt(2022, 12, 31)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert!(Period::new(start, Some(end)).is_err());
    }

    #[test]
    fn test_period_contains() {
        let start = NaiveDate::from_ymd_opt(2023, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let end = NaiveDate::from_ymd_opt(2023, 1, 31)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let period = Period::new(start, Some(end)).unwrap();

        let mid = NaiveDate::from_ymd_opt(2023, 1, 15)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert!(period.contains(mid));
    }
}
