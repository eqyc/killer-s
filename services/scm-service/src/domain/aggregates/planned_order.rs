//! 计划订单聚合根
//!
//! 计划订单是供应计划的输出，表示计划的生产、采购或转储订单。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{LocationId, ProductId, Quantity};

/// 计划订单错误
#[derive(Error, Debug)]
pub enum PlannedOrderError {
    /// 订单编号为空
    #[error("订单编号不能为空")]
    EmptyOrderNumber,
    /// 订单类型无效
    #[error("订单类型无效")]
    InvalidOrderType,
    /// 数量无效
    #[error("数量无效: {0}")]
    InvalidQuantity(String),
    /// 日期无效
    #[error("日期无效: {0}")]
    InvalidDate(String),
    /// 状态转换无效
    #[error("状态转换无效: 从 {from} 到 {to}")]
    InvalidStateTransition { from: String, to: String },
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 计划订单类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlannedOrderType {
    /// 生产订单
    Production,
    /// 采购订单
    Purchase,
    /// 转储订单
    Transfer,
}

impl PlannedOrderType {
    pub fn description(&self) -> &'static str {
        match self {
            Self::Production => "生产订单",
            Self::Purchase => "采购订单",
            Self::Transfer => "转储订单",
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Production => "PRODUCTION",
            Self::Purchase => "PURCHASE",
            Self::Transfer => "TRANSFER",
        }
    }
}

/// 计划订单状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlannedOrderStatus {
    /// 计划中
    Planned,
    /// 已确认
    Confirmed,
    /// 已转换（转为实际订单）
    Converted,
    /// 已取消
    Cancelled,
}

impl PlannedOrderStatus {
    /// 检查是否可以转换到目标状态
    pub fn can_transition_to(&self, target: PlannedOrderStatus) -> bool {
        match (self, target) {
            (Self::Planned, Self::Confirmed) => true,
            (Self::Planned, Self::Cancelled) => true,
            (Self::Confirmed, Self::Converted) => true,
            (Self::Confirmed, Self::Cancelled) => true,
            _ => false,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "PLANNED",
            Self::Confirmed => "CONFIRMED",
            Self::Converted => "CONVERTED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

/// 计划订单聚合根
///
/// 表示供应计划生成的计划订单。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedOrder {
    /// 订单 ID
    id: uuid::Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 订单编号
    order_number: String,
    /// 产品 ID
    product_id: ProductId,
    /// 工厂/地点代码
    plant_code: LocationId,
    /// 数量
    quantity: Quantity,
    /// 需求日期
    requirement_date: NaiveDateTime,
    /// 计划开始日期
    planned_start: Option<NaiveDateTime>,
    /// 计划完成日期
    planned_finish: Option<NaiveDateTime>,
    /// 订单类型
    order_type: PlannedOrderType,
    /// 状态
    status: PlannedOrderStatus,

    // 转储订单特有字段
    /// 来源地点（转储订单）
    source_location: Option<LocationId>,
    /// 目标地点（转储订单）
    target_location: Option<LocationId>,

    // 元数据
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 最后更新时间
    updated_at: NaiveDateTime,
    /// 最后更新人
    updated_by: String,
    /// 确认时间
    confirmed_at: Option<NaiveDateTime>,
    /// 确认人
    confirmed_by: Option<String>,
    /// 乐观锁版本号
    version: i64,
}

impl PlannedOrder {
    /// 创建新的计划订单
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        order_number: impl Into<String>,
        product_id: ProductId,
        plant_code: LocationId,
        quantity: Quantity,
        requirement_date: NaiveDateTime,
        order_type: PlannedOrderType,
        created_by: impl Into<String>,
    ) -> Result<Self, PlannedOrderError> {
        let order_number = order_number.into().trim().to_string();

        if order_number.is_empty() {
            return Err(PlannedOrderError::EmptyOrderNumber);
        }

        quantity
            .ensure_non_negative()
            .map_err(|e| PlannedOrderError::InvalidQuantity(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: uuid::Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            order_number,
            product_id,
            plant_code,
            quantity,
            requirement_date,
            planned_start: None,
            planned_finish: None,
            order_type,
            status: PlannedOrderStatus::Planned,
            source_location: None,
            target_location: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            confirmed_at: None,
            confirmed_by: None,
            version: 1,
        })
    }

    /// 从持久化数据重建计划订单（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: uuid::Uuid,
        tenant_id: String,
        order_number: String,
        product_id: ProductId,
        plant_code: LocationId,
        quantity: Quantity,
        requirement_date: NaiveDateTime,
        planned_start: Option<NaiveDateTime>,
        planned_finish: Option<NaiveDateTime>,
        order_type: PlannedOrderType,
        status: PlannedOrderStatus,
        source_location: Option<LocationId>,
        target_location: Option<LocationId>,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        confirmed_at: Option<NaiveDateTime>,
        confirmed_by: Option<String>,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            order_number,
            product_id,
            plant_code,
            quantity,
            requirement_date,
            planned_start,
            planned_finish,
            order_type,
            status,
            source_location,
            target_location,
            created_at,
            created_by,
            updated_at,
            updated_by,
            confirmed_at,
            confirmed_by,
            version,
        }
    }

    /// 设置计划日期
    pub fn set_planned_dates(
        &mut self,
        planned_start: NaiveDateTime,
        planned_finish: NaiveDateTime,
        updated_by: impl Into<String>,
    ) -> Result<(), PlannedOrderError> {
        if planned_finish <= planned_start {
            return Err(PlannedOrderError::InvalidDate(
                "完成日期必须晚于开始日期".to_string(),
            ));
        }

        self.planned_start = Some(planned_start);
        self.planned_finish = Some(planned_finish);
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 设置转储地点（仅用于转储订单）
    pub fn set_transfer_locations(
        &mut self,
        source_location: LocationId,
        target_location: LocationId,
        updated_by: impl Into<String>,
    ) -> Result<(), PlannedOrderError> {
        if self.order_type != PlannedOrderType::Transfer {
            return Err(PlannedOrderError::InvalidOrderType);
        }

        self.source_location = Some(source_location);
        self.target_location = Some(target_location);
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 确认订单
    pub fn confirm(&mut self, confirmed_by: impl Into<String>) -> Result<(), PlannedOrderError> {
        let confirmed_by = confirmed_by.into();
        self.transition_to_status(PlannedOrderStatus::Confirmed, confirmed_by.clone())?;

        self.confirmed_at = Some(Utc::now().naive_utc());
        self.confirmed_by = Some(confirmed_by);
        Ok(())
    }

    /// 转换为实际订单
    pub fn convert(&mut self, updated_by: impl Into<String>) -> Result<(), PlannedOrderError> {
        self.transition_to_status(PlannedOrderStatus::Converted, updated_by)
    }

    /// 取消订单
    pub fn cancel(&mut self, updated_by: impl Into<String>) -> Result<(), PlannedOrderError> {
        self.transition_to_status(PlannedOrderStatus::Cancelled, updated_by)
    }

    /// 状态转换
    fn transition_to_status(
        &mut self,
        target_status: PlannedOrderStatus,
        updated_by: impl Into<String>,
    ) -> Result<(), PlannedOrderError> {
        if !self.status.can_transition_to(target_status) {
            return Err(PlannedOrderError::InvalidStateTransition {
                from: self.status.as_str().to_string(),
                to: target_status.as_str().to_string(),
            });
        }

        self.status = target_status;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), PlannedOrderError> {
        if self.version != expected_version {
            return Err(PlannedOrderError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> uuid::Uuid {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn order_number(&self) -> &str {
        &self.order_number
    }

    pub fn product_id(&self) -> &ProductId {
        &self.product_id
    }

    pub fn plant_code(&self) -> &LocationId {
        &self.plant_code
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    pub fn requirement_date(&self) -> NaiveDateTime {
        self.requirement_date
    }

    pub fn planned_start(&self) -> Option<NaiveDateTime> {
        self.planned_start
    }

    pub fn planned_finish(&self) -> Option<NaiveDateTime> {
        self.planned_finish
    }

    pub fn order_type(&self) -> PlannedOrderType {
        self.order_type
    }

    pub fn status(&self) -> PlannedOrderStatus {
        self.status
    }

    pub fn source_location(&self) -> Option<&LocationId> {
        self.source_location.as_ref()
    }

    pub fn target_location(&self) -> Option<&LocationId> {
        self.target_location.as_ref()
    }

    pub fn version(&self) -> i64 {
        self.version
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

    pub fn confirmed_at(&self) -> Option<NaiveDateTime> {
        self.confirmed_at
    }

    pub fn confirmed_by(&self) -> Option<&str> {
        self.confirmed_by.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new_planned_order() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let plant_code = LocationId::new("PLANT_1000").unwrap();
        let qty = Quantity::new(dec!(100.0), "EA").unwrap();

        let order = PlannedOrder::new(
            "tenant-1",
            "PO-001",
            product_id,
            plant_code,
            qty,
            Utc::now().naive_utc(),
            PlannedOrderType::Production,
            "admin",
        )
        .unwrap();

        assert_eq!(order.status(), PlannedOrderStatus::Planned);
        assert_eq!(order.order_type(), PlannedOrderType::Production);
    }

    #[test]
    fn test_confirm_planned_order() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let plant_code = LocationId::new("PLANT_1000").unwrap();
        let qty = Quantity::new(dec!(100.0), "EA").unwrap();

        let mut order = PlannedOrder::new(
            "tenant-1",
            "PO-001",
            product_id,
            plant_code,
            qty,
            Utc::now().naive_utc(),
            PlannedOrderType::Production,
            "admin",
        )
        .unwrap();

        order.confirm("planner").unwrap();
        assert_eq!(order.status(), PlannedOrderStatus::Confirmed);
        assert!(order.confirmed_by().is_some());
    }
}
