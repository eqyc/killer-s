//! 税务信息值对象
//!
//! 表示业务伙伴的税务登记信息，支持多种税种（增值税、消费税等）。
//! 支持按国家/地区管理税务信息。

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// 税务信息值对象
///
/// 不可变值对象，包含完整的税务登记信息。
/// 使用构建器模式进行创建和配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxInfo {
    /// 税务信息唯一标识符
    id: Uuid,
    /// 税种类型（VAT、GST 等）
    tax_type: String,
    /// 税务登记号
    tax_number: String,
    /// 登记国家代码（ISO 3166-1 alpha-2）
    country_code: String,
    /// 生效开始日期
    valid_from: Option<NaiveDateTime>,
    /// 生效结束日期
    valid_to: Option<NaiveDateTime>,
}

/// 税务信息验证错误
#[derive(Error, Debug)]
pub enum TaxInfoError {
    #[error("税种类型不能为空")]
    EmptyTaxType,
    #[error("税务登记号不能为空")]
    EmptyTaxNumber,
    #[error("国家代码必须是2个字符（ISO 3166-1 alpha-2）")]
    InvalidCountryCode,
    #[error("无效的有效期：开始日期晚于结束日期")]
    InvalidValidityPeriod,
}

impl TaxInfo {
    /// 创建新的税务信息
    ///
    /// # 参数
    /// * `tax_type` - 税种类型（如 VAT、GST、增值税）
    /// * `tax_number` - 税务登记号
    /// * `country_code` - ISO 3166-1 alpha-2 国家代码
    ///
    /// # 返回
    /// 成功返回 `TaxInfo`，失败返回 `TaxInfoError`
    pub fn new(
        tax_type: impl Into<String>,
        tax_number: impl Into<String>,
        country_code: impl Into<String>,
    ) -> Result<Self, TaxInfoError> {
        let tax_type = tax_type.into();
        let tax_number = tax_number.into();
        let country_code = country_code.into();

        // 验证必填字段
        if tax_type.trim().is_empty() {
            return Err(TaxInfoError::EmptyTaxType);
        }
        if tax_number.trim().is_empty() {
            return Err(TaxInfoError::EmptyTaxNumber);
        }
        if country_code.len() != 2 {
            return Err(TaxInfoError::InvalidCountryCode);
        }

        Ok(Self {
            id: Uuid::new_v4(),
            tax_type,
            tax_number,
            country_code: country_code.to_uppercase(),
            valid_from: None,
            valid_to: None,
        })
    }

    /// 创建增值税（VAT）税务信息
    ///
    /// # 参数
    /// * `tax_number` - 增值税登记号
    /// * `country_code` - 国家代码
    pub fn vat(tax_number: impl Into<String>, country_code: impl Into<String>) -> Result<Self, TaxInfoError> {
        Self::new("VAT", tax_number, country_code)
    }

    /// 创建商品及服务税（GST）税务信息
    ///
    /// # 参数
    /// * `tax_number` - GST 登记号
    /// * `country_code` - 国家代码
    pub fn gst(tax_number: impl Into<String>, country_code: impl Into<String>) -> Result<Self, TaxInfoError> {
        Self::new("GST", tax_number, country_code)
    }

    // ========== 访问器方法 ==========

    /// 获取税务信息ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// 获取税种类型
    pub fn tax_type(&self) -> &str {
        &self.tax_type
    }

    /// 获取税务登记号
    pub fn tax_number(&self) -> &str {
        &self.tax_number
    }

    /// 获取国家代码
    pub fn country_code(&self) -> &str {
        &self.country_code
    }

    /// 获取生效开始日期
    pub fn valid_from(&self) -> Option<NaiveDateTime> {
        self.valid_from
    }

    /// 获取生效结束日期
    pub fn valid_to(&self) -> Option<NaiveDateTime> {
        self.valid_to
    }

    // ========== 构建器方法 ==========

    /// 设置有效期
    ///
    /// # 参数
    /// * `valid_from` - 生效开始日期
    /// * `valid_to` - 生效结束日期
    ///
    /// # 错误
    /// 如果开始日期晚于结束日期，返回 `InvalidValidityPeriod` 错误
    pub fn with_validity(
        mut self,
        valid_from: Option<NaiveDateTime>,
        valid_to: Option<NaiveDateTime>,
    ) -> Result<Self, TaxInfoError> {
        if let (Some(from), Some(to)) = (valid_from, valid_to) {
            if from > to {
                return Err(TaxInfoError::InvalidValidityPeriod);
            }
        }
        self.valid_from = valid_from;
        self.valid_to = valid_to;
        Ok(self)
    }

    /// 检查税务信息在指定日期是否有效
    ///
    /// # 参数
    /// * `date` - 要检查的日期
    ///
    /// # 返回
    /// 如果税务信息在该日期有效返回 `true`
    pub fn is_valid_at(&self, date: NaiveDateTime) -> bool {
        let after_start = self.valid_from.map_or(true, |from| date >= from);
        let before_end = self.valid_to.map_or(true, |to| date <= to);
        after_start && before_end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_vat() {
        let tax = TaxInfo::vat("DE123456789", "DE").unwrap();
        assert_eq!(tax.tax_type(), "VAT");
        assert_eq!(tax.country_code(), "DE");
    }

    #[test]
    fn test_create_gst() {
        let tax = TaxInfo::gst("27AABCU9603R1ZM", "IN").unwrap();
        assert_eq!(tax.tax_type(), "GST");
        assert_eq!(tax.country_code(), "IN");
    }

    #[test]
    fn test_invalid_country_code() {
        let result = TaxInfo::vat("123", "DEU");
        assert!(matches!(result, Err(TaxInfoError::InvalidCountryCode)));
    }
}
