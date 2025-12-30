//! 销售订单行项目实体
//!
//! 订单行项目是销售订单聚合的组成部分，表示订单中的一个物料行。

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{Money, PricingCondition, PricingSummary, Quantity};

/// 行项目错误
#[derive(Error, Debug)]
pub enum SalesOrderItemError {
    /// 数量无效
    #[error("数量无效: {0}")]
    InvalidQuantity(String),
    /// 项目已完成
    #[error("行项目已完成，无法修改")]
    ItemCompleted,
    /// 项目已拒绝
    #[error("行项目已拒绝，无法修改")]
    ItemRejected,
    /// 数量不足
    #[error("可用数量不足: 需要 {required}，可用 {available}")]
    InsufficientQuantity { required: String, available: String },
}

/// 行项目类别
///
/// 区分不同类型的行项目
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ItemCategory {
    /// 标准物料项目
    Standard,
    /// 免费项目
    Free,
    /// 服务项目
    Service,
    /// 文本项目
    Text,
    /// 退货项目
    Return,
    /// 套件头项目
    KitHeader,
    /// 套件组件项目
    KitComponent,
}

impl Default for ItemCategory {
    fn default() -> Self {
        Self::Standard
    }
}

/// 行项目状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ItemStatus {
    /// 未清（初始状态）
    Open,
    /// 已确认（ATP检查通过）
    Confirmed,
    /// 部分交货
    PartiallyDelivered,
    /// 完全交货
    FullyDelivered,
    /// 部分开票
    PartiallyInvoiced,
    /// 完全开票
    FullyInvoiced,
    /// 已完成
    Completed,
    /// 已拒绝
    Rejected,
}

impl Default for ItemStatus {
    fn default() -> Self {
        Self::Open
    }
}

impl ItemStatus {
    /// 是否可修改
    pub fn is_modifiable(&self) -> bool {
        matches!(self, Self::Open | Self::Confirmed)
    }

    /// 是否已关闭
    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Completed | Self::Rejected)
    }
}

/// 计划行
///
/// 表示行项目的交货计划
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleLine {
    /// 计划行号
    pub line_number: i32,
    /// 数量
    pub quantity: Quantity,
    /// 交货日期
    pub delivery_date: NaiveDateTime,
    /// 确认数量（ATP）
    pub confirmed_quantity: Option<Quantity>,
    /// 确认日期
    pub confirmed_date: Option<NaiveDateTime>,
}

impl ScheduleLine {
    /// 创建新的计划行
    pub fn new(line_number: i32, quantity: Quantity, delivery_date: NaiveDateTime) -> Self {
        Self {
            line_number,
            quantity,
            delivery_date,
            confirmed_quantity: None,
            confirmed_date: None,
        }
    }

    /// 设置确认信息
    pub fn confirm(&mut self, quantity: Quantity, date: NaiveDateTime) {
        self.confirmed_quantity = Some(quantity);
        self.confirmed_date = Some(date);
    }
}

/// 销售订单行项目实体
///
/// 表示销售订单中的一个物料行。
/// 行项目属于订单聚合，不能独立存在。
///
/// # 主要功能
/// - 物料数量管理
/// - 交货计划（Schedule Lines）
/// - 行项目定价
/// - 状态跟踪
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderItem {
    // ========== 标识 ==========
    /// 行项目唯一ID
    id: Uuid,
    /// 行号（10, 20, 30...）
    item_number: i32,

    // ========== 类别与状态 ==========
    /// 行项目类别
    category: ItemCategory,
    /// 行项目状态
    status: ItemStatus,

    // ========== 物料信息 ==========
    /// 物料ID（引用物料主数据）
    material_id: Uuid,
    /// 物料编号
    material_number: String,
    /// 物料描述（可覆盖）
    material_description: String,
    /// 客户物料编号
    customer_material_number: Option<String>,

    // ========== 数量 ==========
    /// 订购数量
    ordered_quantity: Quantity,
    /// 确认数量
    confirmed_quantity: Quantity,
    /// 已交货数量
    delivered_quantity: Quantity,
    /// 已开票数量
    invoiced_quantity: Quantity,

    // ========== 定价 ==========
    /// 行项目定价汇总
    pricing: PricingSummary,

    // ========== 交付信息 ==========
    /// 工厂
    plant: String,
    /// 库存地点
    storage_location: Option<String>,
    /// 装运点
    shipping_point: Option<String>,
    /// 请求交货日期
    requested_delivery_date: Option<NaiveDateTime>,
    /// 确认交货日期
    confirmed_delivery_date: Option<NaiveDateTime>,

    // ========== 计划行 ==========
    /// 计划行列表
    schedule_lines: Vec<ScheduleLine>,

    // ========== 拒绝信息 ==========
    /// 拒绝原因代码
    rejection_reason: Option<String>,
    /// 拒绝原因描述
    rejection_reason_text: Option<String>,

    // ========== 层级关系 ==========
    /// 上级项目号（用于BOM展开）
    higher_level_item: Option<i32>,
    /// 参考项目号
    reference_item: Option<i32>,

    // ========== 文本 ==========
    /// 项目备注
    notes: Option<String>,
}

impl SalesOrderItem {
    /// 创建新的行项目
    ///
    /// # 参数
    /// * `item_number` - 行号
    /// * `material_id` - 物料ID
    /// * `material_number` - 物料编号
    /// * `material_description` - 物料描述
    /// * `ordered_quantity` - 订购数量
    /// * `plant` - 工厂
    /// * `currency_code` - 货币代码
    pub fn new(
        item_number: i32,
        material_id: Uuid,
        material_number: impl Into<String>,
        material_description: impl Into<String>,
        ordered_quantity: Quantity,
        plant: impl Into<String>,
        currency_code: &str,
    ) -> Self {
        let unit = ordered_quantity.unit().to_string();
        Self {
            id: Uuid::new_v4(),
            item_number,
            category: ItemCategory::Standard,
            status: ItemStatus::Open,
            material_id,
            material_number: material_number.into(),
            material_description: material_description.into(),
            customer_material_number: None,
            ordered_quantity,
            confirmed_quantity: Quantity::zero(&unit),
            delivered_quantity: Quantity::zero(&unit),
            invoiced_quantity: Quantity::zero(&unit),
            pricing: PricingSummary::new(currency_code),
            plant: plant.into(),
            storage_location: None,
            shipping_point: None,
            requested_delivery_date: None,
            confirmed_delivery_date: None,
            schedule_lines: vec![],
            rejection_reason: None,
            rejection_reason_text: None,
            higher_level_item: None,
            reference_item: None,
            notes: None,
        }
    }

    // ========== 访问器 ==========

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn item_number(&self) -> i32 {
        self.item_number
    }

    pub fn category(&self) -> ItemCategory {
        self.category
    }

    pub fn status(&self) -> ItemStatus {
        self.status
    }

    pub fn material_id(&self) -> Uuid {
        self.material_id
    }

    pub fn material_number(&self) -> &str {
        &self.material_number
    }

    pub fn material_description(&self) -> &str {
        &self.material_description
    }

    pub fn customer_material_number(&self) -> Option<&str> {
        self.customer_material_number.as_deref()
    }

    pub fn ordered_quantity(&self) -> &Quantity {
        &self.ordered_quantity
    }

    pub fn confirmed_quantity(&self) -> &Quantity {
        &self.confirmed_quantity
    }

    pub fn delivered_quantity(&self) -> &Quantity {
        &self.delivered_quantity
    }

    pub fn invoiced_quantity(&self) -> &Quantity {
        &self.invoiced_quantity
    }

    pub fn pricing(&self) -> &PricingSummary {
        &self.pricing
    }

    pub fn plant(&self) -> &str {
        &self.plant
    }

    pub fn storage_location(&self) -> Option<&str> {
        self.storage_location.as_deref()
    }

    pub fn shipping_point(&self) -> Option<&str> {
        self.shipping_point.as_deref()
    }

    pub fn requested_delivery_date(&self) -> Option<NaiveDateTime> {
        self.requested_delivery_date
    }

    pub fn confirmed_delivery_date(&self) -> Option<NaiveDateTime> {
        self.confirmed_delivery_date
    }

    pub fn schedule_lines(&self) -> &[ScheduleLine] {
        &self.schedule_lines
    }

    pub fn rejection_reason(&self) -> Option<&str> {
        self.rejection_reason.as_deref()
    }

    pub fn rejection_reason_text(&self) -> Option<&str> {
        self.rejection_reason_text.as_deref()
    }

    pub fn higher_level_item(&self) -> Option<i32> {
        self.higher_level_item
    }

    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }

    /// 获取净值
    pub fn net_value(&self) -> &Money {
        &self.pricing.net_value
    }

    /// 获取未交货数量
    pub fn open_quantity(&self) -> Quantity {
        self.ordered_quantity
            .subtract(&self.delivered_quantity)
            .unwrap_or_else(|_| Quantity::zero(self.ordered_quantity.unit()))
    }

    /// 获取未开票数量
    pub fn uninvoiced_quantity(&self) -> Quantity {
        self.delivered_quantity
            .subtract(&self.invoiced_quantity)
            .unwrap_or_else(|_| Quantity::zero(self.ordered_quantity.unit()))
    }

    // ========== 修改方法 ==========

    /// 确保可修改
    fn ensure_modifiable(&self) -> Result<(), SalesOrderItemError> {
        if self.status == ItemStatus::Completed {
            return Err(SalesOrderItemError::ItemCompleted);
        }
        if self.status == ItemStatus::Rejected {
            return Err(SalesOrderItemError::ItemRejected);
        }
        Ok(())
    }

    /// 设置类别
    pub fn set_category(&mut self, category: ItemCategory) -> Result<(), SalesOrderItemError> {
        self.ensure_modifiable()?;
        self.category = category;
        Ok(())
    }

    /// 更新数量
    pub fn update_quantity(&mut self, quantity: Quantity) -> Result<(), SalesOrderItemError> {
        self.ensure_modifiable()?;
        if quantity.is_negative() {
            return Err(SalesOrderItemError::InvalidQuantity(
                "数量不能为负".to_string(),
            ));
        }
        self.ordered_quantity = quantity;
        Ok(())
    }

    /// 设置定价
    pub fn set_pricing(&mut self, pricing: PricingSummary) {
        self.pricing = pricing;
    }

    /// 添加定价条件
    pub fn add_pricing_condition(&mut self, condition: PricingCondition) {
        self.pricing.add_condition(condition);
    }

    /// 设置客户物料编号
    pub fn set_customer_material_number(&mut self, number: impl Into<String>) {
        self.customer_material_number = Some(number.into());
    }

    /// 设置库存地点
    pub fn set_storage_location(&mut self, location: impl Into<String>) {
        self.storage_location = Some(location.into());
    }

    /// 设置装运点
    pub fn set_shipping_point(&mut self, point: impl Into<String>) {
        self.shipping_point = Some(point.into());
    }

    /// 设置请求交货日期
    pub fn set_requested_delivery_date(&mut self, date: NaiveDateTime) {
        self.requested_delivery_date = Some(date);
    }

    /// 设置备注
    pub fn set_notes(&mut self, notes: impl Into<String>) {
        self.notes = Some(notes.into());
    }

    /// 设置上级项目
    pub fn set_higher_level_item(&mut self, item_number: i32) {
        self.higher_level_item = Some(item_number);
    }

    // ========== ATP 确认 ==========

    /// 确认可用性（ATP 检查结果）
    pub fn confirm_availability(
        &mut self,
        confirmed_quantity: Quantity,
        confirmed_date: NaiveDateTime,
    ) -> Result<(), SalesOrderItemError> {
        self.ensure_modifiable()?;
        self.confirmed_quantity = confirmed_quantity;
        self.confirmed_delivery_date = Some(confirmed_date);
        self.status = ItemStatus::Confirmed;
        Ok(())
    }

    /// 添加计划行
    pub fn add_schedule_line(&mut self, schedule_line: ScheduleLine) {
        self.schedule_lines.push(schedule_line);
    }

    // ========== 交货处理 ==========

    /// 记录交货
    pub fn record_delivery(&mut self, quantity: Quantity) -> Result<(), SalesOrderItemError> {
        let new_delivered = self.delivered_quantity.add(&quantity).map_err(|e| {
            SalesOrderItemError::InvalidQuantity(e.to_string())
        })?;

        // 检查是否超过订购数量
        if new_delivered.is_greater_or_equal(&self.ordered_quantity).unwrap_or(false)
            || new_delivered.value() > self.ordered_quantity.value()
        {
            if new_delivered.value() > self.ordered_quantity.value() {
                return Err(SalesOrderItemError::InsufficientQuantity {
                    required: quantity.to_string(),
                    available: self.open_quantity().to_string(),
                });
            }
        }

        self.delivered_quantity = new_delivered;

        // 更新状态
        if self
            .delivered_quantity
            .is_greater_or_equal(&self.ordered_quantity)
            .unwrap_or(false)
        {
            self.status = ItemStatus::FullyDelivered;
        } else if self.delivered_quantity.is_positive() {
            self.status = ItemStatus::PartiallyDelivered;
        }

        Ok(())
    }

    // ========== 开票处理 ==========

    /// 记录开票
    pub fn record_invoice(&mut self, quantity: Quantity) -> Result<(), SalesOrderItemError> {
        let new_invoiced = self.invoiced_quantity.add(&quantity).map_err(|e| {
            SalesOrderItemError::InvalidQuantity(e.to_string())
        })?;

        // 检查是否超过交货数量
        if new_invoiced.value() > self.delivered_quantity.value() {
            return Err(SalesOrderItemError::InsufficientQuantity {
                required: quantity.to_string(),
                available: self.uninvoiced_quantity().to_string(),
            });
        }

        self.invoiced_quantity = new_invoiced;

        // 更新状态
        if self
            .invoiced_quantity
            .is_greater_or_equal(&self.delivered_quantity)
            .unwrap_or(false)
        {
            self.status = ItemStatus::FullyInvoiced;
        } else if self.invoiced_quantity.is_positive() {
            self.status = ItemStatus::PartiallyInvoiced;
        }

        Ok(())
    }

    // ========== 拒绝处理 ==========

    /// 拒绝行项目
    pub fn reject(
        &mut self,
        reason_code: impl Into<String>,
        reason_text: impl Into<String>,
    ) -> Result<(), SalesOrderItemError> {
        self.ensure_modifiable()?;
        self.rejection_reason = Some(reason_code.into());
        self.rejection_reason_text = Some(reason_text.into());
        self.status = ItemStatus::Rejected;
        Ok(())
    }

    // ========== 完成处理 ==========

    /// 标记为完成
    pub fn complete(&mut self) {
        if !self.status.is_closed() {
            self.status = ItemStatus::Completed;
        }
    }

    // ========== 重建方法 ==========

    /// 从持久化存储重建（简化版本，仅限仓储层使用）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        item_number: i32,
        material_id: Uuid,
        material_number: String,
        material_description: String,
        ordered_quantity: Quantity,
        plant: String,
        currency_code: &str,
    ) -> Self {
        let unit = ordered_quantity.unit().to_string();
        Self {
            id,
            item_number,
            category: ItemCategory::Standard,
            status: ItemStatus::Open,
            material_id,
            material_number,
            material_description,
            customer_material_number: None,
            ordered_quantity,
            confirmed_quantity: Quantity::zero(&unit),
            delivered_quantity: Quantity::zero(&unit),
            invoiced_quantity: Quantity::zero(&unit),
            pricing: PricingSummary::new(currency_code),
            plant,
            storage_location: None,
            shipping_point: None,
            requested_delivery_date: None,
            confirmed_delivery_date: None,
            schedule_lines: vec![],
            rejection_reason: None,
            rejection_reason_text: None,
            higher_level_item: None,
            reference_item: None,
            notes: None,
        }
    }

    /// 获取拒绝信息（代码和文本）
    pub fn rejection_info(&self) -> Option<RejectionReason> {
        match (&self.rejection_reason, &self.rejection_reason_text) {
            (Some(code), Some(text)) => Some(RejectionReason {
                code: code.clone(),
                text: text.clone(),
            }),
            _ => None,
        }
    }
}

/// 拒绝原因
#[derive(Debug, Clone)]
pub struct RejectionReason {
    /// 原因代码
    pub code: String,
    /// 原因文本
    pub text: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_item() -> SalesOrderItem {
        SalesOrderItem::new(
            10,
            Uuid::new_v4(),
            "MAT-001",
            "测试物料",
            Quantity::new(dec!(100), "EA"),
            "1000",
            "CNY",
        )
    }

    #[test]
    fn test_new_item() {
        let item = create_test_item();
        assert_eq!(item.item_number(), 10);
        assert_eq!(item.material_number(), "MAT-001");
        assert_eq!(item.status(), ItemStatus::Open);
        assert_eq!(item.ordered_quantity().value(), dec!(100));
    }

    #[test]
    fn test_update_quantity() {
        let mut item = create_test_item();
        item.update_quantity(Quantity::new(dec!(200), "EA")).unwrap();
        assert_eq!(item.ordered_quantity().value(), dec!(200));
    }

    #[test]
    fn test_confirm_availability() {
        let mut item = create_test_item();
        let confirmed_date = chrono::Utc::now().naive_utc();
        item.confirm_availability(Quantity::new(dec!(100), "EA"), confirmed_date)
            .unwrap();
        assert_eq!(item.status(), ItemStatus::Confirmed);
        assert_eq!(item.confirmed_quantity().value(), dec!(100));
    }

    #[test]
    fn test_record_delivery() {
        let mut item = create_test_item();
        item.record_delivery(Quantity::new(dec!(50), "EA")).unwrap();
        assert_eq!(item.delivered_quantity().value(), dec!(50));
        assert_eq!(item.status(), ItemStatus::PartiallyDelivered);
    }

    #[test]
    fn test_full_delivery() {
        let mut item = create_test_item();
        item.record_delivery(Quantity::new(dec!(100), "EA")).unwrap();
        assert_eq!(item.status(), ItemStatus::FullyDelivered);
    }

    #[test]
    fn test_reject_item() {
        let mut item = create_test_item();
        item.reject("REJ01", "客户取消").unwrap();
        assert_eq!(item.status(), ItemStatus::Rejected);
        assert_eq!(item.rejection_reason(), Some("REJ01"));
    }

    #[test]
    fn test_rejected_item_cannot_be_modified() {
        let mut item = create_test_item();
        item.reject("REJ01", "客户取消").unwrap();
        let result = item.update_quantity(Quantity::new(dec!(200), "EA"));
        assert!(result.is_err());
    }

    #[test]
    fn test_open_quantity() {
        let mut item = create_test_item();
        item.record_delivery(Quantity::new(dec!(30), "EA")).unwrap();
        assert_eq!(item.open_quantity().value(), dec!(70));
    }
}
