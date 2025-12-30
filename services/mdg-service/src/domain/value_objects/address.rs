//! 地址值对象
//!
//! 表示业务伙伴的地址信息，包括账单地址、发货地址、注册地址等。
//! 遵循 ISO 3166-1 alpha-2 国家代码标准。

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// 地址类型枚举
///
/// 定义不同用途的地址类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AddressType {
    /// 账单地址 - 用于发票和财务文档
    Billing,
    /// 发货地址 - 用于商品配送
    Shipping,
    /// 注册地址 - 法定注册地址
    Registered,
    /// 通讯地址 - 用于日常通信
    Correspondence,
}

impl Default for AddressType {
    fn default() -> Self {
        Self::Correspondence
    }
}

/// 地址值对象
///
/// 不可变值对象，包含完整的地址信息。
/// 使用构建器模式进行创建和配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// 地址唯一标识符
    id: Uuid,
    /// 地址类型
    address_type: AddressType,
    /// 街道名称
    street: String,
    /// 门牌号
    house_number: String,
    /// 邮政编码
    postal_code: String,
    /// 城市
    city: String,
    /// 省/州/地区（可选）
    region: Option<String>,
    /// 国家代码（ISO 3166-1 alpha-2）
    country_code: String,
    /// 是否为默认地址
    is_default: bool,
    /// 生效开始日期
    valid_from: Option<NaiveDateTime>,
    /// 生效结束日期
    valid_to: Option<NaiveDateTime>,
}

/// 地址验证错误
#[derive(Error, Debug)]
pub enum AddressError {
    #[error("国家代码必须是2个字符（ISO 3166-1 alpha-2）")]
    InvalidCountryCode,
    #[error("城市不能为空")]
    EmptyCity,
    #[error("邮政编码不能为空")]
    EmptyPostalCode,
    #[error("无效的有效期：开始日期晚于结束日期")]
    InvalidValidityPeriod,
}

impl Address {
    /// 创建新地址
    ///
    /// # 参数
    /// * `street` - 街道名称
    /// * `house_number` - 门牌号
    /// * `postal_code` - 邮政编码
    /// * `city` - 城市
    /// * `country_code` - ISO 3166-1 alpha-2 国家代码
    ///
    /// # 返回
    /// 成功返回 `Address`，失败返回 `AddressError`
    pub fn new(
        street: impl Into<String>,
        house_number: impl Into<String>,
        postal_code: impl Into<String>,
        city: impl Into<String>,
        country_code: impl Into<String>,
    ) -> Result<Self, AddressError> {
        let city = city.into();
        let postal_code = postal_code.into();
        let country_code = country_code.into();

        // 验证必填字段
        if city.trim().is_empty() {
            return Err(AddressError::EmptyCity);
        }
        if postal_code.trim().is_empty() {
            return Err(AddressError::EmptyPostalCode);
        }
        if country_code.len() != 2 {
            return Err(AddressError::InvalidCountryCode);
        }

        Ok(Self {
            id: Uuid::new_v4(),
            address_type: AddressType::default(),
            street: street.into(),
            house_number: house_number.into(),
            postal_code,
            city,
            region: None,
            country_code: country_code.to_uppercase(),
            is_default: false,
            valid_from: None,
            valid_to: None,
        })
    }

    // ========== 访问器方法 ==========

    /// 获取地址ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// 获取地址类型
    pub fn address_type(&self) -> AddressType {
        self.address_type
    }

    /// 获取街道名称
    pub fn street(&self) -> &str {
        &self.street
    }

    /// 获取门牌号
    pub fn house_number(&self) -> &str {
        &self.house_number
    }

    /// 获取邮政编码
    pub fn postal_code(&self) -> &str {
        &self.postal_code
    }

    /// 获取城市
    pub fn city(&self) -> &str {
        &self.city
    }

    /// 获取省/州/地区
    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// 获取国家代码
    pub fn country_code(&self) -> &str {
        &self.country_code
    }

    /// 是否为默认地址
    pub fn is_default(&self) -> bool {
        self.is_default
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

    /// 设置地址类型
    pub fn with_type(mut self, address_type: AddressType) -> Self {
        self.address_type = address_type;
        self
    }

    /// 设置省/州/地区
    pub fn with_region(mut self, region: impl Into<String>) -> Self {
        self.region = Some(region.into());
        self
    }

    /// 设置是否为默认地址
    pub fn with_default(mut self, is_default: bool) -> Self {
        self.is_default = is_default;
        self
    }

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
    ) -> Result<Self, AddressError> {
        if let (Some(from), Some(to)) = (valid_from, valid_to) {
            if from > to {
                return Err(AddressError::InvalidValidityPeriod);
            }
        }
        self.valid_from = valid_from;
        self.valid_to = valid_to;
        Ok(self)
    }

    /// 检查地址在指定日期是否有效
    ///
    /// # 参数
    /// * `date` - 要检查的日期
    ///
    /// # 返回
    /// 如果地址在该日期有效返回 `true`
    pub fn is_valid_at(&self, date: NaiveDateTime) -> bool {
        let after_start = self.valid_from.map_or(true, |from| date >= from);
        let before_end = self.valid_to.map_or(true, |to| date <= to);
        after_start && before_end
    }

    /// 格式化为单行字符串
    ///
    /// # 返回
    /// 格式化的地址字符串，例如：`"Main Street 123, 10001 New York, NY, US"`
    pub fn format_single_line(&self) -> String {
        let mut parts = vec![];
        if !self.street.is_empty() {
            parts.push(format!("{} {}", self.street, self.house_number));
        }
        parts.push(format!("{} {}", self.postal_code, self.city));
        if let Some(ref region) = self.region {
            parts.push(region.clone());
        }
        parts.push(self.country_code.clone());
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_address() {
        let addr = Address::new("Main Street", "123", "10001", "New York", "US").unwrap();
        assert_eq!(addr.city(), "New York");
        assert_eq!(addr.country_code(), "US");
    }

    #[test]
    fn test_invalid_country_code() {
        let result = Address::new("Street", "1", "12345", "City", "USA");
        assert!(matches!(result, Err(AddressError::InvalidCountryCode)));
    }

    #[test]
    fn test_format_single_line() {
        let addr = Address::new("Main Street", "123", "10001", "New York", "US")
            .unwrap()
            .with_region("NY");
        assert_eq!(
            addr.format_single_line(),
            "Main Street 123, 10001 New York, NY, US"
        );
    }
}
