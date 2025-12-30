//! 国际贸易条款值对象
//!
//! 封装 Incoterms（国际贸易术语解释通则）信息。

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Incoterms 错误
#[derive(Error, Debug)]
pub enum IncotermsError {
    /// 无效的 Incoterms 代码
    #[error("无效的 Incoterms 代码: {0}")]
    InvalidCode(String),
    /// 无效的版本
    #[error("无效的 Incoterms 版本: {0}")]
    InvalidVersion(i32),
}

/// Incoterms 代码
///
/// 国际商会（ICC）发布的国际贸易术语
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IncotermsCode {
    /// 工厂交货（Ex Works）
    Exw,
    /// 货交承运人（Free Carrier）
    Fca,
    /// 运费付至（Carriage Paid To）
    Cpt,
    /// 运费及保险费付至（Carriage and Insurance Paid To）
    Cip,
    /// 目的地交货（Delivered at Place）
    Dap,
    /// 卸货地点交货（Delivered at Place Unloaded）
    Dpu,
    /// 完税后交货（Delivered Duty Paid）
    Ddp,
    /// 船边交货（Free Alongside Ship）- 仅海运
    Fas,
    /// 船上交货（Free on Board）- 仅海运
    Fob,
    /// 成本加运费（Cost and Freight）- 仅海运
    Cfr,
    /// 成本、保险费加运费（Cost, Insurance and Freight）- 仅海运
    Cif,
}

impl IncotermsCode {
    /// 获取代码字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Exw => "EXW",
            Self::Fca => "FCA",
            Self::Cpt => "CPT",
            Self::Cip => "CIP",
            Self::Dap => "DAP",
            Self::Dpu => "DPU",
            Self::Ddp => "DDP",
            Self::Fas => "FAS",
            Self::Fob => "FOB",
            Self::Cfr => "CFR",
            Self::Cif => "CIF",
        }
    }

    /// 获取完整描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::Exw => "工厂交货",
            Self::Fca => "货交承运人",
            Self::Cpt => "运费付至",
            Self::Cip => "运费及保险费付至",
            Self::Dap => "目的地交货",
            Self::Dpu => "卸货地点交货",
            Self::Ddp => "完税后交货",
            Self::Fas => "船边交货",
            Self::Fob => "船上交货",
            Self::Cfr => "成本加运费",
            Self::Cif => "成本、保险费加运费",
        }
    }

    /// 获取英文全称
    pub fn full_name(&self) -> &'static str {
        match self {
            Self::Exw => "Ex Works",
            Self::Fca => "Free Carrier",
            Self::Cpt => "Carriage Paid To",
            Self::Cip => "Carriage and Insurance Paid To",
            Self::Dap => "Delivered at Place",
            Self::Dpu => "Delivered at Place Unloaded",
            Self::Ddp => "Delivered Duty Paid",
            Self::Fas => "Free Alongside Ship",
            Self::Fob => "Free on Board",
            Self::Cfr => "Cost and Freight",
            Self::Cif => "Cost, Insurance and Freight",
        }
    }

    /// 是否仅适用于海运
    pub fn is_sea_only(&self) -> bool {
        matches!(self, Self::Fas | Self::Fob | Self::Cfr | Self::Cif)
    }

    /// 从字符串解析
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "EXW" => Some(Self::Exw),
            "FCA" => Some(Self::Fca),
            "CPT" => Some(Self::Cpt),
            "CIP" => Some(Self::Cip),
            "DAP" => Some(Self::Dap),
            "DPU" => Some(Self::Dpu),
            "DDP" => Some(Self::Ddp),
            "FAS" => Some(Self::Fas),
            "FOB" => Some(Self::Fob),
            "CFR" => Some(Self::Cfr),
            "CIF" => Some(Self::Cif),
            _ => None,
        }
    }

    /// 获取所有代码
    pub fn all() -> &'static [Self] {
        &[
            Self::Exw,
            Self::Fca,
            Self::Cpt,
            Self::Cip,
            Self::Dap,
            Self::Dpu,
            Self::Ddp,
            Self::Fas,
            Self::Fob,
            Self::Cfr,
            Self::Cif,
        ]
    }
}

impl fmt::Display for IncotermsCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Incoterms 版本
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IncotermsVersion {
    /// 2010 版
    V2010,
    /// 2020 版（最新）
    V2020,
}

impl IncotermsVersion {
    /// 获取年份
    pub fn year(&self) -> i32 {
        match self {
            Self::V2010 => 2010,
            Self::V2020 => 2020,
        }
    }

    /// 从年份创建
    pub fn from_year(year: i32) -> Result<Self, IncotermsError> {
        match year {
            2010 => Ok(Self::V2010),
            2020 => Ok(Self::V2020),
            _ => Err(IncotermsError::InvalidVersion(year)),
        }
    }
}

impl Default for IncotermsVersion {
    fn default() -> Self {
        Self::V2020
    }
}

impl fmt::Display for IncotermsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Incoterms {}", self.year())
    }
}

/// 国际贸易条款值对象
///
/// 封装完整的 Incoterms 信息，包括代码、地点和版本。
///
/// # 示例
/// ```
/// use sales_service::domain::value_objects::{Incoterms, IncotermsCode, IncotermsVersion};
///
/// let incoterms = Incoterms::new(IncotermsCode::Fob, "上海港");
/// println!("{}", incoterms);  // FOB 上海港 (Incoterms 2020)
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Incoterms {
    /// Incoterms 代码
    code: IncotermsCode,
    /// 指定地点
    location: String,
    /// 版本
    version: IncotermsVersion,
}

impl Incoterms {
    /// 创建新的 Incoterms（默认 2020 版）
    ///
    /// # 参数
    /// * `code` - Incoterms 代码
    /// * `location` - 指定地点
    pub fn new(code: IncotermsCode, location: impl Into<String>) -> Self {
        Self {
            code,
            location: location.into(),
            version: IncotermsVersion::default(),
        }
    }

    /// 创建指定版本的 Incoterms
    ///
    /// # 参数
    /// * `code` - Incoterms 代码
    /// * `location` - 指定地点
    /// * `version` - 版本
    pub fn with_version(
        code: IncotermsCode,
        location: impl Into<String>,
        version: IncotermsVersion,
    ) -> Self {
        Self {
            code,
            location: location.into(),
            version,
        }
    }

    /// 从字符串解析（格式：代码 地点）
    pub fn parse(s: &str) -> Result<Self, IncotermsError> {
        let parts: Vec<&str> = s.splitn(2, ' ').collect();
        if parts.is_empty() {
            return Err(IncotermsError::InvalidCode(s.to_string()));
        }

        let code = IncotermsCode::from_str(parts[0])
            .ok_or_else(|| IncotermsError::InvalidCode(parts[0].to_string()))?;

        let location = if parts.len() > 1 { parts[1] } else { "" };

        Ok(Self::new(code, location))
    }

    // ========== 访问器 ==========

    /// 获取代码
    pub fn code(&self) -> IncotermsCode {
        self.code
    }

    /// 获取地点
    pub fn location(&self) -> &str {
        &self.location
    }

    /// 获取版本
    pub fn version(&self) -> IncotermsVersion {
        self.version
    }

    /// 是否仅适用于海运
    pub fn is_sea_only(&self) -> bool {
        self.code.is_sea_only()
    }

    /// 格式化为标准表示
    pub fn to_standard_string(&self) -> String {
        format!("{} {}", self.code.as_str(), self.location)
    }
}

impl fmt::Display for Incoterms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} ({})",
            self.code.as_str(),
            self.location,
            self.version
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_incoterms_code() {
        assert_eq!(IncotermsCode::Fob.as_str(), "FOB");
        assert_eq!(IncotermsCode::Fob.description(), "船上交货");
        assert!(IncotermsCode::Fob.is_sea_only());
        assert!(!IncotermsCode::Fca.is_sea_only());
    }

    #[test]
    fn test_incoterms_code_from_str() {
        assert_eq!(IncotermsCode::from_str("FOB"), Some(IncotermsCode::Fob));
        assert_eq!(IncotermsCode::from_str("fob"), Some(IncotermsCode::Fob));
        assert_eq!(IncotermsCode::from_str("XXX"), None);
    }

    #[test]
    fn test_incoterms_version() {
        assert_eq!(IncotermsVersion::V2020.year(), 2020);
        assert_eq!(IncotermsVersion::from_year(2020).unwrap(), IncotermsVersion::V2020);
        assert!(IncotermsVersion::from_year(2000).is_err());
    }

    #[test]
    fn test_incoterms_new() {
        let incoterms = Incoterms::new(IncotermsCode::Fob, "上海港");
        assert_eq!(incoterms.code(), IncotermsCode::Fob);
        assert_eq!(incoterms.location(), "上海港");
        assert_eq!(incoterms.version(), IncotermsVersion::V2020);
    }

    #[test]
    fn test_incoterms_parse() {
        let incoterms = Incoterms::parse("FOB Shanghai").unwrap();
        assert_eq!(incoterms.code(), IncotermsCode::Fob);
        assert_eq!(incoterms.location(), "Shanghai");
    }

    #[test]
    fn test_incoterms_display() {
        let incoterms = Incoterms::new(IncotermsCode::Cif, "深圳港");
        let display = format!("{}", incoterms);
        assert!(display.contains("CIF"));
        assert!(display.contains("深圳港"));
        assert!(display.contains("2020"));
    }

    #[test]
    fn test_serialization() {
        let incoterms = Incoterms::new(IncotermsCode::Dap, "北京");
        let json = serde_json::to_string(&incoterms).unwrap();
        let deserialized: Incoterms = serde_json::from_str(&json).unwrap();
        assert_eq!(incoterms, deserialized);
    }
}
