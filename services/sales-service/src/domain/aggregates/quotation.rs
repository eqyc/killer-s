//! 报价单聚合根
//!
//! 报价单是销售前置文档，用于向客户提供产品/服务的价格报价。
//! 报价单可以转换为销售订单。

use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::domain::value_objects::{
    Money, OrderPartner, PartnerFunction, PricingSummary, Quantity,
};

/// 报价单ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuotationId(Uuid);

impl QuotationId {
    /// 生成新的报价单ID
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// 获取内部UUID
    pub fn inner(&self) -> Uuid {
        self.0
    }
}

impl Default for QuotationId {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Uuid> for QuotationId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl std::fmt::Display for QuotationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 报价单编号
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct QuotationNumber(String);

impl QuotationNumber {
    /// 创建报价单编号
    pub fn new(number: impl Into<String>) -> Self {
        Self(number.into())
    }

    /// 获取编号字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for QuotationNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 报价单状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotationStatus {
    /// 草稿
    Draft,
    /// 已发送给客户
    Sent,
    /// 客户已接受
    Accepted,
    /// 客户已拒绝
    Rejected,
    /// 已过期
    Expired,
    /// 已转换为订单
    Converted,
}

impl Default for QuotationStatus {
    fn default() -> Self {
        Self::Draft
    }
}

/// 报价单行项目
#[derive(Debug, Clone)]
pub struct QuotationItem {
    /// 行项目ID
    pub id: Uuid,
    /// 行项目号
    pub item_number: i32,
    /// 物料ID
    pub material_id: Uuid,
    /// 物料编号
    pub material_number: String,
    /// 物料描述
    pub material_description: String,
    /// 数量
    pub quantity: Quantity,
    /// 定价
    pub pricing: PricingSummary,
    /// 交货日期
    pub delivery_date: Option<NaiveDateTime>,
}

impl QuotationItem {
    /// 创建新的报价单行项目
    pub fn new(
        item_number: i32,
        material_id: Uuid,
        material_number: String,
        material_description: String,
        quantity: Quantity,
        currency: &str,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            item_number,
            material_id,
            material_number,
            material_description,
            quantity,
            pricing: PricingSummary::new(currency),
            delivery_date: None,
        }
    }

    /// 设置交货日期
    pub fn with_delivery_date(mut self, date: NaiveDateTime) -> Self {
        self.delivery_date = Some(date);
        self
    }

    /// 设置定价
    pub fn with_pricing(mut self, pricing: PricingSummary) -> Self {
        self.pricing = pricing;
        self
    }
}

/// 报价单聚合根
#[derive(Debug, Clone)]
pub struct Quotation {
    /// 报价单ID
    id: QuotationId,
    /// 报价单编号
    quotation_number: QuotationNumber,
    /// 状态
    status: QuotationStatus,
    /// 租户ID
    tenant_id: String,
    /// 销售组织
    sales_organization: String,
    /// 分销渠道
    distribution_channel: String,
    /// 产品组
    division: String,
    /// 售达方
    sold_to_party: Option<OrderPartner>,
    /// 送达方
    ship_to_party: Option<OrderPartner>,
    /// 有效期开始
    valid_from: NaiveDateTime,
    /// 有效期结束
    valid_to: NaiveDateTime,
    /// 行项目
    items: Vec<QuotationItem>,
    /// 抬头定价
    pricing: PricingSummary,
    /// 货币代码
    currency_code: String,
    /// 关联询价单ID
    inquiry_id: Option<String>,
    /// 客户参考号
    customer_reference: Option<String>,
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 更新时间
    updated_at: NaiveDateTime,
    /// 更新人
    updated_by: String,
    /// 版本号（乐观锁）
    version: i64,
    /// 转换后的订单ID
    converted_order_id: Option<Uuid>,
}

impl Quotation {
    /// 创建新的报价单
    pub fn new(
        quotation_number: QuotationNumber,
        tenant_id: String,
        sales_organization: String,
        distribution_channel: String,
        division: String,
        currency_code: String,
        valid_from: NaiveDateTime,
        valid_to: NaiveDateTime,
        created_by: String,
    ) -> Self {
        let now = Utc::now().naive_utc();
        Self {
            id: QuotationId::new(),
            quotation_number,
            status: QuotationStatus::Draft,
            tenant_id,
            sales_organization,
            distribution_channel,
            division,
            sold_to_party: None,
            ship_to_party: None,
            valid_from,
            valid_to,
            items: Vec::new(),
            pricing: PricingSummary::new(&currency_code),
            currency_code,
            inquiry_id: None,
            customer_reference: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
            converted_order_id: None,
        }
    }

    // ========== Getters ==========

    pub fn id(&self) -> QuotationId {
        self.id
    }

    pub fn quotation_number(&self) -> &QuotationNumber {
        &self.quotation_number
    }

    pub fn status(&self) -> QuotationStatus {
        self.status
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn sales_organization(&self) -> &str {
        &self.sales_organization
    }

    pub fn distribution_channel(&self) -> &str {
        &self.distribution_channel
    }

    pub fn division(&self) -> &str {
        &self.division
    }

    pub fn sold_to_party(&self) -> Option<&OrderPartner> {
        self.sold_to_party.as_ref()
    }

    pub fn ship_to_party(&self) -> Option<&OrderPartner> {
        self.ship_to_party.as_ref()
    }

    pub fn valid_from(&self) -> NaiveDateTime {
        self.valid_from
    }

    pub fn valid_to(&self) -> NaiveDateTime {
        self.valid_to
    }

    pub fn items(&self) -> &[QuotationItem] {
        &self.items
    }

    pub fn pricing(&self) -> &PricingSummary {
        &self.pricing
    }

    pub fn currency_code(&self) -> &str {
        &self.currency_code
    }

    pub fn inquiry_id(&self) -> Option<&str> {
        self.inquiry_id.as_deref()
    }

    pub fn customer_reference(&self) -> Option<&str> {
        self.customer_reference.as_deref()
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn created_by(&self) -> &str {
        &self.created_by
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    pub fn updated_by(&self) -> &str {
        &self.updated_by
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn converted_order_id(&self) -> Option<Uuid> {
        self.converted_order_id
    }

    // ========== 业务方法 ==========

    /// 设置售达方
    pub fn set_sold_to_party(&mut self, partner_id: Uuid, name: String, updated_by: &str) {
        self.sold_to_party = Some(OrderPartner::new(
            PartnerFunction::SoldTo,
            partner_id,
            "", // bp_number 暂时为空
            name,
        ));
        self.touch(updated_by);
    }

    /// 设置送达方
    pub fn set_ship_to_party(&mut self, partner_id: Uuid, name: String, updated_by: &str) {
        self.ship_to_party = Some(OrderPartner::new(
            PartnerFunction::ShipTo,
            partner_id,
            "", // bp_number 暂时为空
            name,
        ));
        self.touch(updated_by);
    }

    /// 设置客户参考号
    pub fn set_customer_reference(&mut self, reference: String, updated_by: &str) {
        self.customer_reference = Some(reference);
        self.touch(updated_by);
    }

    /// 更新有效期
    pub fn update_validity(
        &mut self,
        valid_from: NaiveDateTime,
        valid_to: NaiveDateTime,
        updated_by: &str,
    ) -> Result<(), String> {
        if valid_from >= valid_to {
            return Err("有效期开始日期必须早于结束日期".to_string());
        }
        self.valid_from = valid_from;
        self.valid_to = valid_to;
        self.touch(updated_by);
        Ok(())
    }

    /// 设置关联询价单
    pub fn set_inquiry_id(&mut self, inquiry_id: String, updated_by: &str) {
        self.inquiry_id = Some(inquiry_id);
        self.touch(updated_by);
    }

    /// 添加行项目
    pub fn add_item(&mut self, item: QuotationItem, updated_by: &str) {
        self.items.push(item);
        self.recalculate_pricing();
        self.touch(updated_by);
    }

    /// 移除行项目
    pub fn remove_item(&mut self, item_id: Uuid, updated_by: &str) -> Option<QuotationItem> {
        if let Some(pos) = self.items.iter().position(|i| i.id == item_id) {
            let item = self.items.remove(pos);
            self.recalculate_pricing();
            self.touch(updated_by);
            Some(item)
        } else {
            None
        }
    }

    /// 发送报价单给客户
    pub fn send(&mut self, updated_by: &str) -> Result<(), &'static str> {
        if self.status != QuotationStatus::Draft {
            return Err("只有草稿状态的报价单可以发送");
        }
        if self.items.is_empty() {
            return Err("报价单必须包含至少一个行项目");
        }
        if self.sold_to_party.is_none() {
            return Err("报价单必须指定售达方");
        }
        self.status = QuotationStatus::Sent;
        self.touch(updated_by);
        Ok(())
    }

    /// 客户接受报价
    pub fn accept(&mut self, updated_by: &str) -> Result<(), &'static str> {
        if self.status != QuotationStatus::Sent {
            return Err("只有已发送状态的报价单可以被接受");
        }
        // 检查是否过期
        let now = Utc::now().naive_utc();
        if now > self.valid_to {
            self.status = QuotationStatus::Expired;
            self.touch(updated_by);
            return Err("报价单已过期");
        }
        self.status = QuotationStatus::Accepted;
        self.touch(updated_by);
        Ok(())
    }

    /// 客户拒绝报价
    pub fn reject(&mut self, updated_by: &str) -> Result<(), &'static str> {
        if self.status != QuotationStatus::Sent {
            return Err("只有已发送状态的报价单可以被拒绝");
        }
        self.status = QuotationStatus::Rejected;
        self.touch(updated_by);
        Ok(())
    }

    /// 转换为销售订单
    pub fn convert_to_order(&mut self, order_id: Uuid, updated_by: &str) -> Result<(), &'static str> {
        if self.status != QuotationStatus::Accepted {
            return Err("只有已接受状态的报价单可以转换为订单");
        }
        self.status = QuotationStatus::Converted;
        self.converted_order_id = Some(order_id);
        self.touch(updated_by);
        Ok(())
    }

    /// 检查报价单是否已过期
    pub fn is_expired(&self) -> bool {
        let now = Utc::now().naive_utc();
        now > self.valid_to
    }

    /// 检查报价单是否可编辑
    pub fn is_editable(&self) -> bool {
        self.status == QuotationStatus::Draft
    }

    // ========== 私有方法 ==========

    /// 更新修改时间和版本
    fn touch(&mut self, updated_by: &str) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.to_string();
        self.version += 1;
    }

    /// 重新计算抬头定价
    fn recalculate_pricing(&mut self) {
        let mut net_value = Decimal::ZERO;
        let mut gross_value = Decimal::ZERO;
        let mut tax_amount = Decimal::ZERO;
        let mut discount_amount = Decimal::ZERO;

        for item in &self.items {
            net_value += item.pricing.net_value.amount();
            gross_value += item.pricing.gross_value.amount();
            tax_amount += item.pricing.tax_amount.amount();
            discount_amount += item.pricing.discount_amount.amount();
        }

        self.pricing.net_value = Money::new(net_value, &self.currency_code);
        self.pricing.gross_value = Money::new(gross_value, &self.currency_code);
        self.pricing.tax_amount = Money::new(tax_amount, &self.currency_code);
        self.pricing.discount_amount = Money::new(discount_amount, &self.currency_code);
    }
}
