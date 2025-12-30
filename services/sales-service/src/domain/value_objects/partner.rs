//! 销售订单合作伙伴值对象
//!
//! 封装销售订单中的各类合作伙伴信息。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 合作伙伴功能类型
///
/// 定义业务伙伴在销售订单中扮演的角色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PartnerFunction {
    /// 售达方（Sold-to Party）- 订购客户
    SoldTo,
    /// 送达方（Ship-to Party）- 收货地点
    ShipTo,
    /// 票据方（Bill-to Party）- 发票接收方
    BillTo,
    /// 付款方（Payer）- 付款责任方
    Payer,
    /// 联系人
    Contact,
}

impl PartnerFunction {
    /// 获取功能代码
    pub fn code(&self) -> &'static str {
        match self {
            Self::SoldTo => "SP",
            Self::ShipTo => "SH",
            Self::BillTo => "BP",
            Self::Payer => "PY",
            Self::Contact => "CP",
        }
    }

    /// 获取功能描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::SoldTo => "售达方",
            Self::ShipTo => "送达方",
            Self::BillTo => "票据方",
            Self::Payer => "付款方",
            Self::Contact => "联系人",
        }
    }

    /// 从代码解析
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_uppercase().as_str() {
            "SP" => Some(Self::SoldTo),
            "SH" => Some(Self::ShipTo),
            "BP" => Some(Self::BillTo),
            "PY" => Some(Self::Payer),
            "CP" => Some(Self::Contact),
            _ => None,
        }
    }
}

impl std::fmt::Display for PartnerFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.description())
    }
}

/// 地址信息
///
/// 合作伙伴的地址详情
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnerAddress {
    /// 街道
    pub street: String,
    /// 门牌号
    pub house_number: Option<String>,
    /// 邮政编码
    pub postal_code: String,
    /// 城市
    pub city: String,
    /// 地区/省份
    pub region: Option<String>,
    /// 国家代码（ISO 3166-1 alpha-2）
    pub country_code: String,
}

impl PartnerAddress {
    /// 创建新地址
    pub fn new(
        street: impl Into<String>,
        postal_code: impl Into<String>,
        city: impl Into<String>,
        country_code: impl Into<String>,
    ) -> Self {
        Self {
            street: street.into(),
            house_number: None,
            postal_code: postal_code.into(),
            city: city.into(),
            region: None,
            country_code: country_code.into().to_uppercase(),
        }
    }

    /// 设置门牌号
    pub fn with_house_number(mut self, number: impl Into<String>) -> Self {
        self.house_number = Some(number.into());
        self
    }

    /// 设置地区
    pub fn with_region(mut self, region: impl Into<String>) -> Self {
        self.region = Some(region.into());
        self
    }

    /// 格式化为单行地址
    pub fn to_single_line(&self) -> String {
        let mut parts = vec![self.street.clone()];
        if let Some(ref num) = self.house_number {
            parts.push(num.clone());
        }
        parts.push(format!("{} {}", self.postal_code, self.city));
        if let Some(ref region) = self.region {
            parts.push(region.clone());
        }
        parts.push(self.country_code.clone());
        parts.join(", ")
    }
}

/// 联系信息
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnerContact {
    /// 电话
    pub phone: Option<String>,
    /// 手机
    pub mobile: Option<String>,
    /// 邮箱
    pub email: Option<String>,
    /// 传真
    pub fax: Option<String>,
}

impl PartnerContact {
    /// 创建空的联系信息
    pub fn new() -> Self {
        Self {
            phone: None,
            mobile: None,
            email: None,
            fax: None,
        }
    }

    /// 设置电话
    pub fn with_phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// 设置手机
    pub fn with_mobile(mut self, mobile: impl Into<String>) -> Self {
        self.mobile = Some(mobile.into());
        self
    }

    /// 设置邮箱
    pub fn with_email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// 设置传真
    pub fn with_fax(mut self, fax: impl Into<String>) -> Self {
        self.fax = Some(fax.into());
        self
    }
}

impl Default for PartnerContact {
    fn default() -> Self {
        Self::new()
    }
}

/// 销售订单合作伙伴
///
/// 表示销售订单中的一个合作伙伴（如客户、收货方等）。
/// 包含从主数据复制的信息，以及可能的覆盖值。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderPartner {
    /// 合作伙伴功能
    partner_function: PartnerFunction,
    /// 业务伙伴ID（引用 MDG 服务）
    business_partner_id: Uuid,
    /// 业务伙伴编号
    bp_number: String,
    /// 名称
    name: String,
    /// 地址（可覆盖）
    address: Option<PartnerAddress>,
    /// 联系信息
    contact: Option<PartnerContact>,
}

impl OrderPartner {
    /// 创建新的订单合作伙伴
    ///
    /// # 参数
    /// * `function` - 合作伙伴功能
    /// * `business_partner_id` - 业务伙伴ID
    /// * `bp_number` - 业务伙伴编号
    /// * `name` - 名称
    pub fn new(
        function: PartnerFunction,
        business_partner_id: Uuid,
        bp_number: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            partner_function: function,
            business_partner_id,
            bp_number: bp_number.into(),
            name: name.into(),
            address: None,
            contact: None,
        }
    }

    // ========== 访问器 ==========

    /// 获取合作伙伴功能
    pub fn partner_function(&self) -> PartnerFunction {
        self.partner_function
    }

    /// 获取业务伙伴ID
    pub fn business_partner_id(&self) -> Uuid {
        self.business_partner_id
    }

    /// 获取业务伙伴编号
    pub fn bp_number(&self) -> &str {
        &self.bp_number
    }

    /// 获取名称
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 获取地址
    pub fn address(&self) -> Option<&PartnerAddress> {
        self.address.as_ref()
    }

    /// 获取联系信息
    pub fn contact(&self) -> Option<&PartnerContact> {
        self.contact.as_ref()
    }

    // ========== 构建器方法 ==========

    /// 设置地址
    pub fn with_address(mut self, address: PartnerAddress) -> Self {
        self.address = Some(address);
        self
    }

    /// 设置联系信息
    pub fn with_contact(mut self, contact: PartnerContact) -> Self {
        self.contact = Some(contact);
        self
    }

    /// 更新地址（覆盖原有地址）
    pub fn override_address(&mut self, address: PartnerAddress) {
        self.address = Some(address);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_partner_function_code() {
        assert_eq!(PartnerFunction::SoldTo.code(), "SP");
        assert_eq!(PartnerFunction::ShipTo.code(), "SH");
        assert_eq!(PartnerFunction::BillTo.code(), "BP");
        assert_eq!(PartnerFunction::Payer.code(), "PY");
    }

    #[test]
    fn test_partner_function_from_code() {
        assert_eq!(PartnerFunction::from_code("SP"), Some(PartnerFunction::SoldTo));
        assert_eq!(PartnerFunction::from_code("sh"), Some(PartnerFunction::ShipTo));
        assert_eq!(PartnerFunction::from_code("XX"), None);
    }

    #[test]
    fn test_address_single_line() {
        let address = PartnerAddress::new("中关村大街1号", "100080", "北京", "CN")
            .with_region("北京市");
        let line = address.to_single_line();
        assert!(line.contains("中关村大街1号"));
        assert!(line.contains("100080 北京"));
        assert!(line.contains("CN"));
    }

    #[test]
    fn test_order_partner() {
        let partner = OrderPartner::new(
            PartnerFunction::SoldTo,
            Uuid::new_v4(),
            "BP-001-000001",
            "测试客户公司",
        );
        assert_eq!(partner.partner_function(), PartnerFunction::SoldTo);
        assert_eq!(partner.name(), "测试客户公司");
    }

    #[test]
    fn test_partner_with_address() {
        let address = PartnerAddress::new("测试街道", "100000", "北京", "CN");
        let partner = OrderPartner::new(
            PartnerFunction::ShipTo,
            Uuid::new_v4(),
            "BP-001-000002",
            "收货地点",
        )
        .with_address(address);

        assert!(partner.address().is_some());
    }

    #[test]
    fn test_serialization() {
        let partner = OrderPartner::new(
            PartnerFunction::SoldTo,
            Uuid::new_v4(),
            "BP-001-000001",
            "测试客户",
        );
        let json = serde_json::to_string(&partner).unwrap();
        let deserialized: OrderPartner = serde_json::from_str(&json).unwrap();
        assert_eq!(partner.name(), deserialized.name());
    }
}
