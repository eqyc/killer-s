//! Proto ↔ Domain 类型转换器
//!
//! 本模块提供 Protobuf 消息与领域对象之间的转换功能。

use chrono::{DateTime, NaiveDateTime};
use prost_types::Timestamp;
use rust_decimal::Decimal;
use tonic::Status;
use uuid::Uuid;

use api_contracts::generated::killer_sales_v1 as proto;
use api_contracts::generated::killer_common_v1 as common_proto;

use crate::domain::aggregates::{CreditCheckResult, CreditCheckStatus, SalesOrder, SalesOrderStatus, SalesOrderType};
use crate::domain::aggregates::{Quotation, QuotationStatus, QuotationItem};
use crate::domain::entities::{ItemStatus, SalesOrderItem};
use crate::domain::value_objects::{
    Money, OrderPartner, PartnerFunction, PricingSummary, Quantity,
};
use crate::application::commands::{
    CreateSalesOrderCommand, ItemInput, PartnerInput, IncotermsInput,
};

// ============================================================================
// Timestamp 转换
// ============================================================================

/// 将 prost Timestamp 转换为 chrono NaiveDateTime
pub fn timestamp_to_datetime(ts: &Timestamp) -> Option<NaiveDateTime> {
    DateTime::from_timestamp(ts.seconds, ts.nanos as u32)
        .map(|dt| dt.naive_utc())
}

/// 将 chrono NaiveDateTime 转换为 prost Timestamp
pub fn datetime_to_timestamp(dt: NaiveDateTime) -> Timestamp {
    Timestamp {
        seconds: dt.and_utc().timestamp(),
        nanos: dt.and_utc().timestamp_subsec_nanos() as i32,
    }
}

// ============================================================================
// SalesOrderType 转换
// ============================================================================

impl From<proto::SalesOrderType> for SalesOrderType {
    fn from(proto_type: proto::SalesOrderType) -> Self {
        match proto_type {
            proto::SalesOrderType::Unspecified | proto::SalesOrderType::Standard => {
                SalesOrderType::Standard
            }
            proto::SalesOrderType::Rush => SalesOrderType::Rush,
            proto::SalesOrderType::Cash => SalesOrderType::Cash,
            proto::SalesOrderType::FreeOfCharge => SalesOrderType::FreeOfCharge,
            proto::SalesOrderType::Consignment => SalesOrderType::Consignment,
            proto::SalesOrderType::Return => SalesOrderType::Return,
            proto::SalesOrderType::CreditMemo => SalesOrderType::CreditMemo,
            proto::SalesOrderType::DebitMemo => SalesOrderType::DebitMemo,
            proto::SalesOrderType::SchedulingAgreement => SalesOrderType::SchedulingAgreement,
        }
    }
}

impl From<SalesOrderType> for proto::SalesOrderType {
    fn from(domain: SalesOrderType) -> Self {
        match domain {
            SalesOrderType::Standard => proto::SalesOrderType::Standard,
            SalesOrderType::Rush => proto::SalesOrderType::Rush,
            SalesOrderType::Cash => proto::SalesOrderType::Cash,
            SalesOrderType::FreeOfCharge => proto::SalesOrderType::FreeOfCharge,
            SalesOrderType::Consignment => proto::SalesOrderType::Consignment,
            SalesOrderType::Return => proto::SalesOrderType::Return,
            SalesOrderType::CreditMemo => proto::SalesOrderType::CreditMemo,
            SalesOrderType::DebitMemo => proto::SalesOrderType::DebitMemo,
            SalesOrderType::SchedulingAgreement => proto::SalesOrderType::SchedulingAgreement,
        }
    }
}

// ============================================================================
// SalesOrderStatus 转换
// ============================================================================

impl From<SalesOrderStatus> for proto::SalesOrderStatus {
    fn from(domain: SalesOrderStatus) -> Self {
        match domain {
            SalesOrderStatus::Draft => proto::SalesOrderStatus::Draft,
            SalesOrderStatus::Submitted => proto::SalesOrderStatus::Submitted,
            SalesOrderStatus::PendingApproval => proto::SalesOrderStatus::PendingApproval,
            SalesOrderStatus::Approved => proto::SalesOrderStatus::Approved,
            SalesOrderStatus::Rejected => proto::SalesOrderStatus::Rejected,
            SalesOrderStatus::Processing => proto::SalesOrderStatus::Processing,
            SalesOrderStatus::PartiallyDelivered => proto::SalesOrderStatus::PartiallyDelivered,
            SalesOrderStatus::FullyDelivered => proto::SalesOrderStatus::FullyDelivered,
            SalesOrderStatus::PartiallyInvoiced => proto::SalesOrderStatus::PartiallyInvoiced,
            SalesOrderStatus::FullyInvoiced => proto::SalesOrderStatus::FullyInvoiced,
            SalesOrderStatus::Completed => proto::SalesOrderStatus::Completed,
            SalesOrderStatus::Cancelled => proto::SalesOrderStatus::Cancelled,
        }
    }
}

// ============================================================================
// Partner 转换
// ============================================================================

fn partner_to_proto(partner: &OrderPartner) -> proto::SalesOrderPartner {
    proto::SalesOrderPartner {
        partner_function: partner_function_to_string(partner.partner_function()),
        business_partner_id: partner.business_partner_id().to_string(),
        bp_number: partner.bp_number().to_string(),
        name: partner.name().to_string(),
        address: None,
        contacts: vec![],
    }
}

fn partner_function_to_string(func: PartnerFunction) -> String {
    match func {
        PartnerFunction::SoldTo => "SP".to_string(),
        PartnerFunction::ShipTo => "SH".to_string(),
        PartnerFunction::BillTo => "BP".to_string(),
        PartnerFunction::Payer => "PY".to_string(),
        PartnerFunction::Contact => "AP".to_string(),
    }
}

// ============================================================================
// ItemStatus 转换
// ============================================================================

fn item_status_to_proto(status: ItemStatus) -> i32 {
    match status {
        ItemStatus::Open => proto::SalesOrderItemStatus::Open as i32,
        ItemStatus::Confirmed => proto::SalesOrderItemStatus::Confirmed as i32,
        ItemStatus::PartiallyDelivered => proto::SalesOrderItemStatus::PartiallyDelivered as i32,
        ItemStatus::FullyDelivered => proto::SalesOrderItemStatus::FullyDelivered as i32,
        ItemStatus::PartiallyInvoiced => proto::SalesOrderItemStatus::PartiallyInvoiced as i32,
        ItemStatus::FullyInvoiced => proto::SalesOrderItemStatus::FullyInvoiced as i32,
        ItemStatus::Completed => proto::SalesOrderItemStatus::Completed as i32,
        ItemStatus::Rejected => proto::SalesOrderItemStatus::Rejected as i32,
    }
}

// ============================================================================
// Quantity & Money 转换
// ============================================================================

fn quantity_to_proto(qty: &Quantity) -> common_proto::Quantity {
    common_proto::Quantity {
        value: qty.value().to_string(),
        unit: qty.unit().to_string(),
    }
}

fn money_to_proto(money: &Money) -> common_proto::Money {
    common_proto::Money {
        amount: money.amount().to_string(),
        currency_code: money.currency_code().to_string(),
    }
}

// ============================================================================
// PricingSummary 转换
// ============================================================================

fn pricing_summary_to_proto(pricing: &PricingSummary) -> proto::SalesOrderPricing {
    proto::SalesOrderPricing {
        net_value: Some(money_to_proto(&pricing.net_value)),
        gross_value: Some(money_to_proto(&pricing.gross_value)),
        tax_amount: Some(money_to_proto(&pricing.tax_amount)),
        freight_amount: Some(money_to_proto(&pricing.freight_amount)),
        discount_amount: Some(money_to_proto(&pricing.discount_amount)),
        surcharge_amount: Some(money_to_proto(&pricing.surcharge_amount)),
        conditions: vec![],
    }
}

fn item_pricing_to_proto(pricing: &PricingSummary) -> proto::SalesOrderItemPricing {
    proto::SalesOrderItemPricing {
        net_value: Some(money_to_proto(&pricing.net_value)),
        net_price: Some(money_to_proto(&pricing.net_value)),
        gross_price: Some(money_to_proto(&pricing.gross_value)),
        tax_amount: Some(money_to_proto(&pricing.tax_amount)),
        conditions: vec![],
    }
}

// ============================================================================
// SalesOrderItem 转换
// ============================================================================

fn item_to_proto(item: &SalesOrderItem) -> proto::SalesOrderItem {
    proto::SalesOrderItem {
        id: item.id().to_string(),
        item_number: item.item_number(),
        category: proto::SalesOrderItemCategory::Standard as i32,
        status: item_status_to_proto(item.status()),
        material_id: item.material_id().to_string(),
        material_number: item.material_number().to_string(),
        material_description: item.material_description().to_string(),
        customer_material_number: item.customer_material_number().unwrap_or("").to_string(),
        ordered_quantity: Some(quantity_to_proto(item.ordered_quantity())),
        confirmed_quantity: Some(quantity_to_proto(item.confirmed_quantity())),
        delivered_quantity: Some(quantity_to_proto(item.delivered_quantity())),
        invoiced_quantity: Some(quantity_to_proto(item.invoiced_quantity())),
        pricing: Some(item_pricing_to_proto(item.pricing())),
        plant: item.plant().to_string(),
        storage_location: item.storage_location().unwrap_or("").to_string(),
        shipping_point: item.shipping_point().unwrap_or("").to_string(),
        requested_delivery_date: item.requested_delivery_date().map(datetime_to_timestamp),
        confirmed_delivery_date: item.confirmed_delivery_date().map(datetime_to_timestamp),
        schedule_lines: vec![],
        rejection_reason: item.rejection_reason().unwrap_or("").to_string(),
        rejection_reason_text: String::new(),
        higher_level_item: item.higher_level_item().map(|n| n.to_string()).unwrap_or_default(),
        reference_item: String::new(),
        texts: vec![],
    }
}

// ============================================================================
// SalesOrder 完整转换
// ============================================================================

/// 将领域 SalesOrder 转换为 Proto SalesOrder
pub fn sales_order_to_proto(order: &SalesOrder) -> proto::SalesOrder {
    proto::SalesOrder {
        id: order.id().to_string(),
        order_number: order.order_number().to_string(),
        order_type: proto::SalesOrderType::from(order.order_type()) as i32,
        status: proto::SalesOrderStatus::from(order.status()) as i32,
        tenant_id: order.tenant_id().to_string(),
        sales_organization: order.sales_organization().to_string(),
        distribution_channel: order.distribution_channel().to_string(),
        division: order.division().to_string(),
        sales_office: String::new(),
        sales_group: String::new(),
        sold_to_party: order.sold_to_party().map(partner_to_proto),
        ship_to_party: order.ship_to_party().map(partner_to_proto),
        bill_to_party: order.bill_to_party().map(partner_to_proto),
        payer: order.payer().map(partner_to_proto),
        items: order.items().iter().map(item_to_proto).collect(),
        order_date: Some(datetime_to_timestamp(order.order_date())),
        requested_delivery_date: order.requested_delivery_date().map(datetime_to_timestamp),
        pricing_date: Some(datetime_to_timestamp(order.pricing_date())),
        pricing: Some(pricing_summary_to_proto(order.pricing())),
        currency_code: order.currency_code().to_string(),
        payment_terms: order.payment_terms().unwrap_or("").to_string(),
        incoterms: order.incoterms().map(|i| proto::Incoterms {
            code: i.code().as_str().to_string(),
            location: i.location().to_string(),
            version: 2020,
        }),
        shipping_condition: String::new(),
        delivery_block: String::new(),
        billing_block: String::new(),
        credit_check: None,
        quotation_id: String::new(),
        contract_id: String::new(),
        customer_reference: order.customer_reference().unwrap_or("").to_string(),
        external_reference: String::new(),
        texts: vec![],
        attachments: vec![],
        audit: Some(common_proto::AuditInfo {
            created_by: String::new(),
            created_at: Some(datetime_to_timestamp(order.created_at())),
            updated_by: String::new(),
            updated_at: Some(datetime_to_timestamp(order.updated_at())),
        }),
        version: order.version(),
    }
}

// ============================================================================
// Proto -> Command 转换
// ============================================================================

/// 将 CreateSalesOrderRequest 转换为 CreateSalesOrderCommand
pub fn create_request_to_command(
    req: proto::CreateSalesOrderRequest,
    user_id: &str,
) -> Result<CreateSalesOrderCommand, Status> {
    // 解析订单类型
    let order_type = proto::SalesOrderType::try_from(req.order_type)
        .unwrap_or(proto::SalesOrderType::Standard)
        .into();

    // 解析售达方
    let sold_to_party = if !req.sold_to_party_id.is_empty() {
        Some(PartnerInput {
            business_partner_id: Uuid::parse_str(&req.sold_to_party_id)
                .map_err(|_| Status::invalid_argument("无效的售达方ID"))?,
            bp_number: req.sold_to_party_id.clone(),
            name: String::new(),
        })
    } else {
        None
    };

    // 解析送达方
    let ship_to_party = if !req.ship_to_party_id.is_empty() {
        Some(PartnerInput {
            business_partner_id: Uuid::parse_str(&req.ship_to_party_id)
                .map_err(|_| Status::invalid_argument("无效的送达方ID"))?,
            bp_number: req.ship_to_party_id.clone(),
            name: String::new(),
        })
    } else {
        None
    };

    // 解析请求交货日期
    let requested_delivery_date = req
        .requested_delivery_date
        .as_ref()
        .and_then(timestamp_to_datetime);

    // 解析国际贸易条款
    let incoterms = req.incoterms.map(|i| IncotermsInput {
        code: i.code,
        location: i.location,
    });

    // 解析行项目
    // 注意: proto 的 CreateSalesOrderItemRequest 只有 material_id，
    // material_number 和 material_description 需要从 MDG 服务获取
    let items = req
        .items
        .into_iter()
        .map(|item| {
            Ok(ItemInput {
                material_id: Uuid::parse_str(&item.material_id)
                    .map_err(|_| Status::invalid_argument("无效的物料ID"))?,
                material_number: item.material_id.clone(), // 临时使用 material_id
                material_description: String::new(), // TODO: 从 MDG 服务获取
                quantity: item
                    .quantity
                    .as_ref()
                    .and_then(|q| q.value.parse::<Decimal>().ok())
                    .unwrap_or(Decimal::ZERO),
                unit: item
                    .quantity
                    .as_ref()
                    .map(|q| q.unit.clone())
                    .unwrap_or_else(|| "EA".to_string()),
                plant: item.plant,
            })
        })
        .collect::<Result<Vec<_>, Status>>()?;

    Ok(CreateSalesOrderCommand {
        tenant_id: req.tenant_id,
        order_type,
        sales_organization: req.sales_organization,
        distribution_channel: req.distribution_channel,
        division: req.division,
        currency_code: req.currency_code,
        sold_to_party,
        ship_to_party,
        requested_delivery_date,
        payment_terms: if req.payment_terms.is_empty() {
            None
        } else {
            Some(req.payment_terms)
        },
        incoterms,
        customer_reference: if req.customer_reference.is_empty() {
            None
        } else {
            Some(req.customer_reference)
        },
        items,
        notes: None,
        created_by: user_id.to_string(),
    })
}

// ============================================================================
// CreditCheckResult 转换
// ============================================================================

/// 将领域 CreditCheckResult 转换为 Proto CreditCheckResult
pub fn credit_check_to_proto(result: &CreditCheckResult) -> proto::CreditCheckResult {
    let status = match result.status {
        CreditCheckStatus::NotChecked => proto::CreditCheckStatus::NotChecked,
        CreditCheckStatus::Passed => proto::CreditCheckStatus::Passed,
        CreditCheckStatus::Blocked => proto::CreditCheckStatus::Blocked,
        CreditCheckStatus::ManuallyReleased => proto::CreditCheckStatus::ManuallyReleased,
    };

    proto::CreditCheckResult {
        status: status as i32,
        credit_limit: result.credit_limit.as_ref().map(money_to_proto),
        credit_exposure: result.credit_exposure.as_ref().map(money_to_proto),
        available_credit: result.available_credit.as_ref().map(money_to_proto),
        checked_at: result.checked_at.map(datetime_to_timestamp),
        checked_by: result.checked_by.clone().unwrap_or_default(),
        release_reason: result.release_reason.clone().unwrap_or_default(),
    }
}

// ============================================================================
// Quotation 转换
// ============================================================================

/// 将领域 QuotationStatus 转换为 Proto QuotationStatus
fn quotation_status_to_proto(status: QuotationStatus) -> proto::QuotationStatus {
    match status {
        QuotationStatus::Draft => proto::QuotationStatus::Draft,
        QuotationStatus::Sent => proto::QuotationStatus::Sent,
        QuotationStatus::Accepted => proto::QuotationStatus::Accepted,
        QuotationStatus::Rejected => proto::QuotationStatus::Rejected,
        QuotationStatus::Expired => proto::QuotationStatus::Expired,
        QuotationStatus::Converted => proto::QuotationStatus::Converted,
    }
}

/// 将 Proto QuotationStatus 转换为领域 QuotationStatus
pub fn proto_to_quotation_status(status: proto::QuotationStatus) -> QuotationStatus {
    match status {
        proto::QuotationStatus::Unspecified | proto::QuotationStatus::Draft => QuotationStatus::Draft,
        proto::QuotationStatus::Sent => QuotationStatus::Sent,
        proto::QuotationStatus::Accepted => QuotationStatus::Accepted,
        proto::QuotationStatus::Rejected => QuotationStatus::Rejected,
        proto::QuotationStatus::Expired => QuotationStatus::Expired,
        proto::QuotationStatus::Converted => QuotationStatus::Converted,
    }
}

/// 将领域 QuotationItem 转换为 Proto QuotationItem
fn quotation_item_to_proto(item: &QuotationItem) -> proto::QuotationItem {
    proto::QuotationItem {
        id: item.id.to_string(),
        item_number: item.item_number,
        material_id: item.material_id.to_string(),
        material_number: item.material_number.clone(),
        material_description: item.material_description.clone(),
        quantity: Some(quantity_to_proto(&item.quantity)),
        pricing: Some(item_pricing_to_proto(&item.pricing)),
        delivery_date: item.delivery_date.map(datetime_to_timestamp),
    }
}

/// 将领域 Quotation 转换为 Proto Quotation
pub fn quotation_to_proto(quotation: &Quotation) -> proto::Quotation {
    proto::Quotation {
        id: quotation.id().to_string(),
        quotation_number: quotation.quotation_number().to_string(),
        status: quotation_status_to_proto(quotation.status()) as i32,
        tenant_id: quotation.tenant_id().to_string(),
        sales_organization: quotation.sales_organization().to_string(),
        distribution_channel: quotation.distribution_channel().to_string(),
        division: quotation.division().to_string(),
        sold_to_party: quotation.sold_to_party().map(partner_to_proto),
        ship_to_party: quotation.ship_to_party().map(partner_to_proto),
        valid_from: Some(datetime_to_timestamp(quotation.valid_from())),
        valid_to: Some(datetime_to_timestamp(quotation.valid_to())),
        items: quotation.items().iter().map(quotation_item_to_proto).collect(),
        pricing: Some(pricing_summary_to_proto(quotation.pricing())),
        currency_code: quotation.currency_code().to_string(),
        inquiry_id: quotation.inquiry_id().unwrap_or_default().to_string(),
        customer_reference: quotation.customer_reference().unwrap_or_default().to_string(),
        audit: Some(common_proto::AuditInfo {
            created_at: Some(datetime_to_timestamp(quotation.created_at())),
            created_by: quotation.created_by().to_string(),
            updated_at: Some(datetime_to_timestamp(quotation.updated_at())),
            updated_by: quotation.updated_by().to_string(),
        }),
        version: quotation.version(),
    }
}
