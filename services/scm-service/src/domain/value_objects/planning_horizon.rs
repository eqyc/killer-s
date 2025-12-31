//! 计划期间值对象

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// 计划期间错误
#[derive(Error, Debug)]
pub enum PlanningHorizonError {
    /// 无效的计划期间
    #[error("无效的计划期间: {0}")]
    Invalid(String),
}

/// 计划期间
///
/// 定义计划的时间范围，用于需求预测和供应计划。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlanningHorizon {
    /// 短期计划（0-3 个月）
    ShortTerm,
    /// 中期计划（3-18 个月）
    MediumTerm,
    /// 长期计划（18+ 个月）
    LongTerm,
}

impl PlanningHorizon {
    /// 获取计划期间的月数范围
    pub fn months_range(&self) -> (u32, Option<u32>) {
        match self {
            Self::ShortTerm => (0, Some(3)),
            Self::MediumTerm => (3, Some(18)),
            Self::LongTerm => (18, None),
        }
    }

    /// 获取计划期间的描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::ShortTerm => "短期计划（0-3个月）",
            Self::MediumTerm => "中期计划（3-18个月）",
            Self::LongTerm => "长期计划（18+个月）",
        }
    }

    /// 从字符串解析
    pub fn from_str(s: &str) -> Result<Self, PlanningHorizonError> {
        match s.to_uppercase().as_str() {
            "SHORT_TERM" | "SHORT" => Ok(Self::ShortTerm),
            "MEDIUM_TERM" | "MEDIUM" => Ok(Self::MediumTerm),
            "LONG_TERM" | "LONG" => Ok(Self::LongTerm),
            _ => Err(PlanningHorizonError::Invalid(s.to_string())),
        }
    }

    /// 转换为字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ShortTerm => "SHORT_TERM",
            Self::MediumTerm => "MEDIUM_TERM",
            Self::LongTerm => "LONG_TERM",
        }
    }
}

impl Default for PlanningHorizon {
    fn default() -> Self {
        Self::MediumTerm
    }
}

impl fmt::Display for PlanningHorizon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_months_range() {
        assert_eq!(PlanningHorizon::ShortTerm.months_range(), (0, Some(3)));
        assert_eq!(PlanningHorizon::MediumTerm.months_range(), (3, Some(18)));
        assert_eq!(PlanningHorizon::LongTerm.months_range(), (18, None));
    }

    #[test]
    fn test_from_str() {
        assert_eq!(
            PlanningHorizon::from_str("SHORT_TERM").unwrap(),
            PlanningHorizon::ShortTerm
        );
        assert_eq!(
            PlanningHorizon::from_str("medium").unwrap(),
            PlanningHorizon::MediumTerm
        );
        assert!(PlanningHorizon::from_str("invalid").is_err());
    }

    #[test]
    fn test_display() {
        assert_eq!(
            format!("{}", PlanningHorizon::ShortTerm),
            "短期计划（0-3个月）"
        );
    }
}
