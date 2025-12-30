//! 销售订单聚合根
//!
//! 销售订单管理的核心聚合。
//! 封装了销售订单管理的所有业务规则和不变式。
//!
//! # 主要功能
//! - 创建和管理销售订单
//! - 管理订单行项目
//! - 订单状态流转
//! - 定价管理
//! - 信用检查
//! - 领域事件发布

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::entities::{SalesOrderItem, SalesOrderItemError};
use crate::domain::events::*;
use crate::domain::value_objects::{
    Incoterms, Money, OrderNumber, OrderPartner, PartnerFunction, PricingSummary, Quantity,
    SalesOrderId,
};

/// 销售订单错误
#[derive(Error, Debug)]
pub enum SalesOrderError {
    /// 订单状态无效
    #[error("订单状态无效: {0}")]
    InvalidStatus(String),
    /// 无效的状态转换
    #[error("无效的状态转换: 从 {from:?} 到 {to:?}")]
    InvalidStatusTransition {
        from: SalesOrderStatus,
        to: SalesOrderStatus,
    },
    /// 订单已锁定
    #[error("订单已锁定，无法修改")]
    OrderLocked,
    /// 订单已取消
    #[error("订单已取消")]
    OrderCancelled,
    /// 订单已完成
    #[error("订单已完成")]
    OrderCompleted,
    /// 行项目未找到
    #[error("行项目未找到: {0}")]
    ItemNotFound(String),
    /// 行项目错误
    #[error("行项目错误: {0}")]
    ItemError(#[from] SalesOrderItemError),
    /// 无行项目
    #[error("订单必须至少有一个行项目")]
    NoItems,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 售达方未设置
    #[error("售达方未设置")]
    SoldToPartyNotSet,
    /// 信用冻结
    #[error("订单被信用检查冻结")]
    CreditBlocked,
    /// 交货冻结
    #[error("订单被交货冻结: {0}")]
    DeliveryBlocked(String),
    /// 开票冻结
    #[error("订单被开票冻结: {0}")]
    BillingBlocked(String),
}

/// 销售订单类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SalesOrderType {
    /// 标准订单
    Standard,
    /// 紧急订单
    Rush,
    /// 现金销售
    Cash,
    /// 免费订单
    FreeOfCharge,
    /// 寄售订单
    Consignment,
    /// 退货订单
    Return,
    /// 贷项凭证请求
    CreditMemo,
    /// 借项凭证请求
    DebitMemo,
    /// 计划协议
    SchedulingAgreement,
}

impl Default for SalesOrderType {
    fn default() -> Self {
        Self::Standard
    }
}

impl SalesOrderType {
    /// 获取类型代码
    pub fn code(&self) -> &'static str {
        match self {
            Self::Standard => "OR",
            Self::Rush => "SO",
            Self::Cash => "BV",
            Self::FreeOfCharge => "FD",
            Self::Consignment => "KB",
            Self::Return => "RE",
            Self::CreditMemo => "CR",
            Self::DebitMemo => "DR",
            Self::SchedulingAgreement => "DS",
        }
    }

    /// 获取类型描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::Standard => "标准订单",
            Self::Rush => "紧急订单",
            Self::Cash => "现金销售",
            Self::FreeOfCharge => "免费订单",
            Self::Consignment => "寄售订单",
            Self::Return => "退货订单",
            Self::CreditMemo => "贷项凭证请求",
            Self::DebitMemo => "借项凭证请求",
            Self::SchedulingAgreement => "计划协议",
        }
    }

    /// 是否需要定价
    pub fn requires_pricing(&self) -> bool {
        !matches!(self, Self::FreeOfCharge)
    }

    /// 是否需要信用检查
    pub fn requires_credit_check(&self) -> bool {
        matches!(self, Self::Standard | Self::Rush | Self::Cash)
    }
}

/// 销售订单状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SalesOrderStatus {
    /// 草稿
    Draft,
    /// 已提交
    Submitted,
    /// 待审批
    PendingApproval,
    /// 已审批
    Approved,
    /// 已拒绝
    Rejected,
    /// 处理中
    Processing,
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
    /// 已取消
    Cancelled,
}

impl Default for SalesOrderStatus {
    fn default() -> Self {
        Self::Draft
    }
}

impl SalesOrderStatus {
    /// 是否可修改
    pub fn is_modifiable(&self) -> bool {
        matches!(self, Self::Draft | Self::Submitted | Self::PendingApproval)
    }

    /// 是否已关闭
    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled)
    }

    /// 是否可取消
    pub fn is_cancellable(&self) -> bool {
        !matches!(
            self,
            Self::FullyDelivered
                | Self::PartiallyInvoiced
                | Self::FullyInvoiced
                | Self::Completed
                | Self::Cancelled
        )
    }
}

/// 信用检查状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CreditCheckStatus {
    /// 未检查
    NotChecked,
    /// 通过
    Passed,
    /// 冻结
    Blocked,
    /// 手动放行
    ManuallyReleased,
}

impl Default for CreditCheckStatus {
    fn default() -> Self {
        Self::NotChecked
    }
}

/// 信用检查结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreditCheckResult {
    /// 检查状态
    pub status: CreditCheckStatus,
    /// 信用额度
    pub credit_limit: Option<Money>,
    /// 信用敞口
    pub credit_exposure: Option<Money>,
    /// 可用信用
    pub available_credit: Option<Money>,
    /// 检查时间
    pub checked_at: Option<NaiveDateTime>,
    /// 检查人
    pub checked_by: Option<String>,
    /// 放行原因
    pub release_reason: Option<String>,
}

/// 销售订单聚合根
///
/// 销售服务的核心聚合，管理销售订单的完整生命周期。
///
/// # 不变式
/// - 订单必须有售达方
/// - 已关闭的订单不可修改
/// - 状态转换必须遵循业务规则
/// - 行项目号必须唯一
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrder {
    // ========== 标识 ==========
    /// 订单唯一ID
    id: SalesOrderId,
    /// 订单编号
    order_number: OrderNumber,
    /// 租户ID
    tenant_id: String,

    // ========== 类型与状态 ==========
    /// 订单类型
    order_type: SalesOrderType,
    /// 订单状态
    status: SalesOrderStatus,

    // ========== 组织数据 ==========
    /// 销售组织
    sales_organization: String,
    /// 分销渠道
    distribution_channel: String,
    /// 产品组
    division: String,
    /// 销售办事处
    sales_office: Option<String>,
    /// 销售组
    sales_group: Option<String>,

    // ========== 合作伙伴 ==========
    /// 售达方
    sold_to_party: Option<OrderPartner>,
    /// 送达方
    ship_to_party: Option<OrderPartner>,
    /// 票据方
    bill_to_party: Option<OrderPartner>,
    /// 付款方
    payer: Option<OrderPartner>,

    // ========== 行项目 ==========
    /// 订单行项目
    items: Vec<SalesOrderItem>,
    /// 下一个行项目号
    next_item_number: i32,

    // ========== 日期 ==========
    /// 订单日期
    order_date: NaiveDateTime,
    /// 请求交货日期
    requested_delivery_date: Option<NaiveDateTime>,
    /// 定价日期
    pricing_date: NaiveDateTime,

    // ========== 定价 ==========
    /// 订单定价汇总
    pricing: PricingSummary,
    /// 货币代码
    currency_code: String,
    /// 付款条件
    payment_terms: Option<String>,
    /// 国际贸易条款
    incoterms: Option<Incoterms>,

    // ========== 交付 ==========
    /// 装运条件
    shipping_condition: Option<String>,
    /// 交货冻结
    delivery_block: Option<String>,
    /// 开票冻结
    billing_block: Option<String>,

    // ========== 信用检查 ==========
    /// 信用检查结果
    credit_check: CreditCheckResult,

    // ========== 参考 ==========
    /// 关联报价单ID
    quotation_id: Option<Uuid>,
    /// 关联合同ID
    contract_id: Option<Uuid>,
    /// 客户参考号
    customer_reference: Option<String>,
    /// 外部参考号
    external_reference: Option<String>,

    // ========== 文本 ==========
    /// 订单备注
    notes: Option<String>,

    // ========== 审计 ==========
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 更新时间
    updated_at: NaiveDateTime,
    /// 更新人
    updated_by: String,

    // ========== 版本控制 ==========
    /// 乐观锁版本号
    version: i64,

    // ========== 领域事件 ==========
    /// 未提交的领域事件
    #[serde(skip)]
    uncommitted_events: Vec<SalesOrderEvent>,
}

impl SalesOrder {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的销售订单
    ///
    /// # 参数
    /// * `order_number` - 订单编号
    /// * `tenant_id` - 租户ID
    /// * `order_type` - 订单类型
    /// * `sales_organization` - 销售组织
    /// * `distribution_channel` - 分销渠道
    /// * `division` - 产品组
    /// * `currency_code` - 货币代码
    /// * `created_by` - 创建人
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        order_number: OrderNumber,
        tenant_id: impl Into<String>,
        order_type: SalesOrderType,
        sales_organization: impl Into<String>,
        distribution_channel: impl Into<String>,
        division: impl Into<String>,
        currency_code: impl Into<String>,
        created_by: impl Into<String>,
    ) -> Self {
        let now = Utc::now().naive_utc();
        let id = SalesOrderId::new();
        let tenant_id = tenant_id.into();
        let created_by = created_by.into();
        let currency_code = currency_code.into();

        let mut order = Self {
            id,
            order_number: order_number.clone(),
            tenant_id: tenant_id.clone(),
            order_type,
            status: SalesOrderStatus::Draft,
            sales_organization: sales_organization.into(),
            distribution_channel: distribution_channel.into(),
            division: division.into(),
            sales_office: None,
            sales_group: None,
            sold_to_party: None,
            ship_to_party: None,
            bill_to_party: None,
            payer: None,
            items: vec![],
            next_item_number: 10,
            order_date: now,
            requested_delivery_date: None,
            pricing_date: now,
            pricing: PricingSummary::new(&currency_code),
            currency_code: currency_code.clone(),
            payment_terms: None,
            incoterms: None,
            shipping_condition: None,
            delivery_block: None,
            billing_block: None,
            credit_check: CreditCheckResult::default(),
            quotation_id: None,
            contract_id: None,
            customer_reference: None,
            external_reference: None,
            notes: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by.clone(),
            version: 1,
            uncommitted_events: vec![],
        };

        // 发布创建事件
        order.uncommitted_events.push(SalesOrderEvent::Created(
            SalesOrderCreatedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id,
                order_id: id,
                order_number,
                order_type,
                sales_organization: order.sales_organization.clone(),
                currency_code,
                created_by,
            },
        ));

        order
    }

    // =========================================================================
    // 访问器方法
    // =========================================================================

    pub fn id(&self) -> SalesOrderId {
        self.id
    }

    pub fn order_number(&self) -> &OrderNumber {
        &self.order_number
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn order_type(&self) -> SalesOrderType {
        self.order_type
    }

    pub fn status(&self) -> SalesOrderStatus {
        self.status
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

    pub fn bill_to_party(&self) -> Option<&OrderPartner> {
        self.bill_to_party.as_ref()
    }

    pub fn payer(&self) -> Option<&OrderPartner> {
        self.payer.as_ref()
    }

    pub fn items(&self) -> &[SalesOrderItem] {
        &self.items
    }

    pub fn order_date(&self) -> NaiveDateTime {
        self.order_date
    }

    pub fn requested_delivery_date(&self) -> Option<NaiveDateTime> {
        self.requested_delivery_date
    }

    pub fn pricing_date(&self) -> NaiveDateTime {
        self.pricing_date
    }

    pub fn pricing(&self) -> &PricingSummary {
        &self.pricing
    }

    pub fn currency_code(&self) -> &str {
        &self.currency_code
    }

    pub fn payment_terms(&self) -> Option<&str> {
        self.payment_terms.as_deref()
    }

    pub fn incoterms(&self) -> Option<&Incoterms> {
        self.incoterms.as_ref()
    }

    pub fn credit_check(&self) -> &CreditCheckResult {
        &self.credit_check
    }

    pub fn customer_reference(&self) -> Option<&str> {
        self.customer_reference.as_deref()
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    /// 获取净值
    pub fn net_value(&self) -> &Money {
        &self.pricing.net_value
    }

    /// 获取行项目数量
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    /// 根据ID查找行项目
    pub fn find_item(&self, item_id: Uuid) -> Option<&SalesOrderItem> {
        self.items.iter().find(|i| i.id() == item_id)
    }

    /// 根据行号查找行项目
    pub fn find_item_by_number(&self, item_number: i32) -> Option<&SalesOrderItem> {
        self.items.iter().find(|i| i.item_number() == item_number)
    }

    /// 获取并清空未提交的领域事件
    pub fn take_uncommitted_events(&mut self) -> Vec<SalesOrderEvent> {
        std::mem::take(&mut self.uncommitted_events)
    }

    // =========================================================================
    // 状态管理
    // =========================================================================

    /// 确保订单可修改
    fn ensure_modifiable(&self) -> Result<(), SalesOrderError> {
        if self.status == SalesOrderStatus::Cancelled {
            return Err(SalesOrderError::OrderCancelled);
        }
        if self.status == SalesOrderStatus::Completed {
            return Err(SalesOrderError::OrderCompleted);
        }
        if !self.status.is_modifiable() {
            return Err(SalesOrderError::InvalidStatus(format!(
                "订单状态 {:?} 不可修改",
                self.status
            )));
        }
        Ok(())
    }

    /// 更新时间戳
    fn touch(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    // =========================================================================
    // 合作伙伴管理
    // =========================================================================

    /// 设置售达方
    pub fn set_sold_to_party(
        &mut self,
        partner: OrderPartner,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.sold_to_party = Some(partner);

        // 如果送达方未设置，默认使用售达方
        if self.ship_to_party.is_none() {
            if let Some(ref sold_to) = self.sold_to_party {
                self.ship_to_party = Some(OrderPartner::new(
                    PartnerFunction::ShipTo,
                    sold_to.business_partner_id(),
                    sold_to.bp_number(),
                    sold_to.name(),
                ));
            }
        }

        self.touch(updated_by);
        Ok(())
    }

    /// 设置送达方
    pub fn set_ship_to_party(
        &mut self,
        partner: OrderPartner,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.ship_to_party = Some(partner);
        self.touch(updated_by);
        Ok(())
    }

    /// 设置票据方
    pub fn set_bill_to_party(
        &mut self,
        partner: OrderPartner,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.bill_to_party = Some(partner);
        self.touch(updated_by);
        Ok(())
    }

    /// 设置付款方
    pub fn set_payer(
        &mut self,
        partner: OrderPartner,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.payer = Some(partner);
        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 行项目管理
    // =========================================================================

    /// 添加行项目
    pub fn add_item(
        &mut self,
        material_id: Uuid,
        material_number: impl Into<String>,
        material_description: impl Into<String>,
        quantity: Quantity,
        plant: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Result<&SalesOrderItem, SalesOrderError> {
        self.ensure_modifiable()?;

        let item_number = self.next_item_number;
        self.next_item_number += 10;

        let item = SalesOrderItem::new(
            item_number,
            material_id,
            material_number,
            material_description,
            quantity,
            plant,
            &self.currency_code,
        );

        let now = Utc::now().naive_utc();
        let updated_by = updated_by.into();

        self.uncommitted_events.push(SalesOrderEvent::ItemAdded(
            SalesOrderItemAddedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                item_id: item.id(),
                item_number,
                material_id,
                quantity: item.ordered_quantity().clone(),
            },
        ));

        self.items.push(item);
        self.touch(updated_by);

        Ok(self.items.last().unwrap())
    }

    /// 移除行项目
    pub fn remove_item(
        &mut self,
        item_id: Uuid,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;

        let idx = self
            .items
            .iter()
            .position(|i| i.id() == item_id)
            .ok_or_else(|| SalesOrderError::ItemNotFound(item_id.to_string()))?;

        self.items.remove(idx);
        self.touch(updated_by);
        Ok(())
    }

    /// 更新行项目数量
    pub fn update_item_quantity(
        &mut self,
        item_id: Uuid,
        quantity: Quantity,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;

        let item = self
            .items
            .iter_mut()
            .find(|i| i.id() == item_id)
            .ok_or_else(|| SalesOrderError::ItemNotFound(item_id.to_string()))?;

        item.update_quantity(quantity)?;
        self.touch(updated_by);
        Ok(())
    }

    /// 拒绝行项目
    pub fn reject_item(
        &mut self,
        item_id: Uuid,
        reason_code: impl Into<String>,
        reason_text: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        let item = self
            .items
            .iter_mut()
            .find(|i| i.id() == item_id)
            .ok_or_else(|| SalesOrderError::ItemNotFound(item_id.to_string()))?;

        let reason_code = reason_code.into();
        item.reject(&reason_code, reason_text)?;

        let now = Utc::now().naive_utc();
        self.uncommitted_events.push(SalesOrderEvent::ItemRejected(
            SalesOrderItemRejectedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                item_id,
                rejection_reason: reason_code,
            },
        ));

        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 定价管理
    // =========================================================================

    /// 设置订单定价
    pub fn set_pricing(&mut self, pricing: PricingSummary) {
        self.pricing = pricing;
    }

    /// 设置付款条件
    pub fn set_payment_terms(
        &mut self,
        terms: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.payment_terms = Some(terms.into());
        self.touch(updated_by);
        Ok(())
    }

    /// 设置国际贸易条款
    pub fn set_incoterms(
        &mut self,
        incoterms: Incoterms,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.incoterms = Some(incoterms);
        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 日期管理
    // =========================================================================

    /// 设置请求交货日期
    pub fn set_requested_delivery_date(
        &mut self,
        date: NaiveDateTime,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.requested_delivery_date = Some(date);
        self.touch(updated_by);
        Ok(())
    }

    /// 设置定价日期
    pub fn set_pricing_date(
        &mut self,
        date: NaiveDateTime,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.pricing_date = date;
        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 信用检查
    // =========================================================================

    /// 记录信用检查结果
    pub fn record_credit_check(
        &mut self,
        result: CreditCheckResult,
        updated_by: impl Into<String>,
    ) {
        let now = Utc::now().naive_utc();
        self.credit_check = result.clone();

        self.uncommitted_events.push(SalesOrderEvent::CreditChecked(
            CreditCheckPerformedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                status: result.status,
                credit_limit: result.credit_limit,
                available_credit: result.available_credit,
            },
        ));

        self.touch(updated_by);
    }

    /// 手动放行信用冻结
    pub fn release_credit_block(
        &mut self,
        reason: impl Into<String>,
        released_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        if self.credit_check.status != CreditCheckStatus::Blocked {
            return Ok(());
        }

        let reason = reason.into();
        let released_by = released_by.into();
        let now = Utc::now().naive_utc();

        self.credit_check.status = CreditCheckStatus::ManuallyReleased;
        self.credit_check.release_reason = Some(reason.clone());
        self.credit_check.checked_at = Some(now);
        self.credit_check.checked_by = Some(released_by.clone());

        self.uncommitted_events.push(SalesOrderEvent::CreditReleased(
            CreditBlockReleasedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                released_by,
                reason,
            },
        ));

        self.touch("system");
        Ok(())
    }

    // =========================================================================
    // 状态流转
    // =========================================================================

    /// 提交订单
    pub fn submit(&mut self, submitted_by: impl Into<String>) -> Result<(), SalesOrderError> {
        if self.status != SalesOrderStatus::Draft {
            return Err(SalesOrderError::InvalidStatusTransition {
                from: self.status,
                to: SalesOrderStatus::Submitted,
            });
        }

        // 验证订单
        if self.sold_to_party.is_none() {
            return Err(SalesOrderError::SoldToPartyNotSet);
        }
        if self.items.is_empty() {
            return Err(SalesOrderError::NoItems);
        }

        let old_status = self.status;
        self.status = SalesOrderStatus::Submitted;

        let now = Utc::now().naive_utc();
        self.uncommitted_events.push(SalesOrderEvent::StatusChanged(
            SalesOrderStatusChangedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                order_number: self.order_number.clone(),
                old_status,
                new_status: self.status,
                reason: "订单提交".to_string(),
                changed_by: submitted_by.into(),
            },
        ));

        self.touch("system");
        Ok(())
    }

    /// 审批订单
    pub fn approve(
        &mut self,
        comment: Option<String>,
        approved_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        if !matches!(
            self.status,
            SalesOrderStatus::Submitted | SalesOrderStatus::PendingApproval
        ) {
            return Err(SalesOrderError::InvalidStatusTransition {
                from: self.status,
                to: SalesOrderStatus::Approved,
            });
        }

        // 检查信用是否被冻结
        if self.credit_check.status == CreditCheckStatus::Blocked {
            return Err(SalesOrderError::CreditBlocked);
        }

        let old_status = self.status;
        let approved_by = approved_by.into();
        self.status = SalesOrderStatus::Approved;

        let now = Utc::now().naive_utc();
        self.uncommitted_events.push(SalesOrderEvent::Approved(
            SalesOrderApprovedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                order_number: self.order_number.clone(),
                approved_by: approved_by.clone(),
                comment,
            },
        ));

        self.uncommitted_events.push(SalesOrderEvent::StatusChanged(
            SalesOrderStatusChangedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                order_number: self.order_number.clone(),
                old_status,
                new_status: self.status,
                reason: "订单审批通过".to_string(),
                changed_by: approved_by,
            },
        ));

        self.touch("system");
        Ok(())
    }

    /// 拒绝订单
    pub fn reject(
        &mut self,
        reason: impl Into<String>,
        rejected_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        if !matches!(
            self.status,
            SalesOrderStatus::Submitted | SalesOrderStatus::PendingApproval
        ) {
            return Err(SalesOrderError::InvalidStatusTransition {
                from: self.status,
                to: SalesOrderStatus::Rejected,
            });
        }

        let old_status = self.status;
        let reason = reason.into();
        let rejected_by = rejected_by.into();
        self.status = SalesOrderStatus::Rejected;

        let now = Utc::now().naive_utc();
        self.uncommitted_events.push(SalesOrderEvent::StatusChanged(
            SalesOrderStatusChangedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                order_number: self.order_number.clone(),
                old_status,
                new_status: self.status,
                reason,
                changed_by: rejected_by,
            },
        ));

        self.touch("system");
        Ok(())
    }

    /// 取消订单
    pub fn cancel(
        &mut self,
        reason: impl Into<String>,
        cancelled_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        if !self.status.is_cancellable() {
            return Err(SalesOrderError::InvalidStatusTransition {
                from: self.status,
                to: SalesOrderStatus::Cancelled,
            });
        }

        let old_status = self.status;
        let reason = reason.into();
        let cancelled_by = cancelled_by.into();
        self.status = SalesOrderStatus::Cancelled;

        let now = Utc::now().naive_utc();
        self.uncommitted_events.push(SalesOrderEvent::Cancelled(
            SalesOrderCancelledEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                order_number: self.order_number.clone(),
                reason: reason.clone(),
                cancelled_by: cancelled_by.clone(),
            },
        ));

        self.uncommitted_events.push(SalesOrderEvent::StatusChanged(
            SalesOrderStatusChangedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                order_id: self.id,
                order_number: self.order_number.clone(),
                old_status,
                new_status: self.status,
                reason,
                changed_by: cancelled_by,
            },
        ));

        self.touch("system");
        Ok(())
    }

    // =========================================================================
    // 其他设置
    // =========================================================================

    /// 设置客户参考号
    pub fn set_customer_reference(
        &mut self,
        reference: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.customer_reference = Some(reference.into());
        self.touch(updated_by);
        Ok(())
    }

    /// 设置备注
    pub fn set_notes(
        &mut self,
        notes: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Result<(), SalesOrderError> {
        self.ensure_modifiable()?;
        self.notes = Some(notes.into());
        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 版本控制
    // =========================================================================

    /// 检查乐观锁版本
    pub fn check_version(&self, expected: i64) -> Result<(), SalesOrderError> {
        if self.version != expected {
            return Err(SalesOrderError::VersionConflict {
                expected,
                actual: self.version,
            });
        }
        Ok(())
    }

    // =========================================================================
    // 重建方法
    // =========================================================================

    /// 从持久化存储重建（仅限仓储层使用）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: SalesOrderId,
        order_number: OrderNumber,
        tenant_id: String,
        order_type: SalesOrderType,
        status: SalesOrderStatus,
        sales_organization: String,
        distribution_channel: String,
        division: String,
        currency_code: String,
        order_date: NaiveDateTime,
        pricing_date: NaiveDateTime,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            order_number,
            tenant_id,
            order_type,
            status,
            sales_organization,
            distribution_channel,
            division,
            sales_office: None,
            sales_group: None,
            sold_to_party: None,
            ship_to_party: None,
            bill_to_party: None,
            payer: None,
            items: vec![],
            next_item_number: 10,
            order_date,
            requested_delivery_date: None,
            pricing_date,
            pricing: PricingSummary::new(&currency_code),
            currency_code,
            payment_terms: None,
            incoterms: None,
            shipping_condition: None,
            delivery_block: None,
            billing_block: None,
            credit_check: CreditCheckResult::default(),
            quotation_id: None,
            contract_id: None,
            customer_reference: None,
            external_reference: None,
            notes: None,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
            uncommitted_events: vec![],
        }
    }

    /// 加载行项目（重建用）
    pub fn load_items(&mut self, items: Vec<SalesOrderItem>) {
        if let Some(max_number) = items.iter().map(|i| i.item_number()).max() {
            self.next_item_number = ((max_number / 10) + 1) * 10;
        }
        self.items = items;
    }

    /// 加载合作伙伴（重建用）
    pub fn load_partners(
        &mut self,
        sold_to: Option<OrderPartner>,
        ship_to: Option<OrderPartner>,
        bill_to: Option<OrderPartner>,
        payer: Option<OrderPartner>,
    ) {
        self.sold_to_party = sold_to;
        self.ship_to_party = ship_to;
        self.bill_to_party = bill_to;
        self.payer = payer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_order() -> SalesOrder {
        SalesOrder::new(
            OrderNumber::generate(2024, 1),
            "tenant-1",
            SalesOrderType::Standard,
            "1000",
            "10",
            "00",
            "CNY",
            "test-user",
        )
    }

    #[test]
    fn test_create_order() {
        let order = create_test_order();
        assert_eq!(order.status(), SalesOrderStatus::Draft);
        assert_eq!(order.order_type(), SalesOrderType::Standard);
        assert_eq!(order.currency_code(), "CNY");
        assert_eq!(order.version(), 1);
    }

    #[test]
    fn test_add_item() {
        let mut order = create_test_order();
        order
            .add_item(
                Uuid::new_v4(),
                "MAT-001",
                "测试物料",
                Quantity::new(dec!(10), "EA"),
                "1000",
                "user",
            )
            .unwrap();

        assert_eq!(order.item_count(), 1);
        assert_eq!(order.items()[0].item_number(), 10);
    }

    #[test]
    fn test_submit_order() {
        let mut order = create_test_order();

        // 添加售达方
        order
            .set_sold_to_party(
                OrderPartner::new(
                    PartnerFunction::SoldTo,
                    Uuid::new_v4(),
                    "BP-001",
                    "测试客户",
                ),
                "user",
            )
            .unwrap();

        // 添加行项目
        order
            .add_item(
                Uuid::new_v4(),
                "MAT-001",
                "测试物料",
                Quantity::new(dec!(10), "EA"),
                "1000",
                "user",
            )
            .unwrap();

        // 提交订单
        order.submit("user").unwrap();
        assert_eq!(order.status(), SalesOrderStatus::Submitted);
    }

    #[test]
    fn test_submit_without_sold_to_fails() {
        let mut order = create_test_order();
        order
            .add_item(
                Uuid::new_v4(),
                "MAT-001",
                "测试物料",
                Quantity::new(dec!(10), "EA"),
                "1000",
                "user",
            )
            .unwrap();

        let result = order.submit("user");
        assert!(matches!(result, Err(SalesOrderError::SoldToPartyNotSet)));
    }

    #[test]
    fn test_submit_without_items_fails() {
        let mut order = create_test_order();
        order
            .set_sold_to_party(
                OrderPartner::new(
                    PartnerFunction::SoldTo,
                    Uuid::new_v4(),
                    "BP-001",
                    "测试客户",
                ),
                "user",
            )
            .unwrap();

        let result = order.submit("user");
        assert!(matches!(result, Err(SalesOrderError::NoItems)));
    }

    #[test]
    fn test_cancel_order() {
        let mut order = create_test_order();
        order.cancel("客户取消", "user").unwrap();
        assert_eq!(order.status(), SalesOrderStatus::Cancelled);
    }

    #[test]
    fn test_uncommitted_events() {
        let mut order = create_test_order();
        let events = order.take_uncommitted_events();

        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], SalesOrderEvent::Created(_)));
    }

    #[test]
    fn test_version_check() {
        let order = create_test_order();
        assert!(order.check_version(1).is_ok());
        assert!(order.check_version(2).is_err());
    }
}
