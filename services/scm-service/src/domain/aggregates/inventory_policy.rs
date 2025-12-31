//! 库存策略聚合根
//!
//! 库存策略定义了如何管理库存，包括安全库存、再订货点等参数。

use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{LocationId, ProductId, Quantity};

/// 库存策略错误
#[derive(Error, Debug)]
pub enum InventoryPolicyError {
    /// 策略类型无效
    #[error("策略类型无效")]
    InvalidPolicyType,
    /// 库存参数无效
    #[error("库存参数无效: {0}")]
    InvalidParameter(String),
    /// 服务水平目标超出范围
    #[error("服务水平目标必须在 0-100 之间: {0}")]
    InvalidServiceLevel(Decimal),
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 库存策略类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InventoryPolicyType {
    /// 安全库存
    SafetyStock,
    /// 再订货点
    ReorderPoint,
    /// 最小-最大库存
    MinMax,
    /// 时间分期
    TimePhasing,
}

impl InventoryPolicyType {
    pub fn description(&self) -> &'static str {
        match self {
            Self::SafetyStock => "安全库存",
            Self::ReorderPoint => "再订货点",
            Self::MinMax => "最小-最大库存",
            Self::TimePhasing => "时间分期",
        }
    }
}

/// 多级库存优化参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiEchelonParameters {
    /// 期望填充率
    desired_fill_rate: Decimal,
    /// 前置时间变异系数
    lead_time_variability: Decimal,
    /// 需求变异系数
    demand_variability: Decimal,
}

impl MultiEchelonParameters {
    /// 创建新的多级库存参数
    pub fn new(
        desired_fill_rate: Decimal,
        lead_time_variability: Decimal,
        demand_variability: Decimal,
    ) -> Result<Self, InventoryPolicyError> {
        if desired_fill_rate < Decimal::ZERO || desired_fill_rate > Decimal::ONE_HUNDRED {
            return Err(InventoryPolicyError::InvalidServiceLevel(desired_fill_rate));
        }

        Ok(Self {
            desired_fill_rate,
            lead_time_variability,
            demand_variability,
        })
    }

    // Getters
    pub fn desired_fill_rate(&self) -> Decimal {
        self.desired_fill_rate
    }

    pub fn lead_time_variability(&self) -> Decimal {
        self.lead_time_variability
    }

    pub fn demand_variability(&self) -> Decimal {
        self.demand_variability
    }
}

/// 库存策略聚合根
///
/// 定义产品在特定地点的库存管理策略。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryPolicy {
    /// 策略 ID
    id: uuid::Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 产品 ID
    product_id: ProductId,
    /// 地点 ID
    location_id: LocationId,
    /// 策略类型
    policy_type: InventoryPolicyType,

    // 库存参数
    /// 安全库存
    safety_stock: Option<Quantity>,
    /// 再订货点
    reorder_point: Option<Quantity>,
    /// 最小库存
    min_stock: Option<Quantity>,
    /// 最大库存
    max_stock: Option<Quantity>,

    // 计划参数
    /// 前置时间（天）
    lead_time_days: u32,
    /// 服务水平目标（%）
    service_level_target: Decimal,

    // 多级库存优化
    /// 多级优化参数
    multi_echelon_params: Option<MultiEchelonParameters>,

    // 元数据
    /// 是否启用
    is_active: bool,
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 最后更新时间
    updated_at: NaiveDateTime,
    /// 最后更新人
    updated_by: String,
    /// 乐观锁版本号
    version: i64,
}

impl InventoryPolicy {
    /// 创建新的库存策略
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        product_id: ProductId,
        location_id: LocationId,
        policy_type: InventoryPolicyType,
        lead_time_days: u32,
        service_level_target: Decimal,
        created_by: impl Into<String>,
    ) -> Result<Self, InventoryPolicyError> {
        if service_level_target < Decimal::ZERO || service_level_target > Decimal::ONE_HUNDRED {
            return Err(InventoryPolicyError::InvalidServiceLevel(
                service_level_target,
            ));
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: uuid::Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            product_id,
            location_id,
            policy_type,
            safety_stock: None,
            reorder_point: None,
            min_stock: None,
            max_stock: None,
            lead_time_days,
            service_level_target,
            multi_echelon_params: None,
            is_active: true,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建库存策略（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: uuid::Uuid,
        tenant_id: String,
        product_id: ProductId,
        location_id: LocationId,
        policy_type: InventoryPolicyType,
        safety_stock: Option<Quantity>,
        reorder_point: Option<Quantity>,
        min_stock: Option<Quantity>,
        max_stock: Option<Quantity>,
        lead_time_days: u32,
        service_level_target: Decimal,
        multi_echelon_params: Option<MultiEchelonParameters>,
        is_active: bool,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            product_id,
            location_id,
            policy_type,
            safety_stock,
            reorder_point,
            min_stock,
            max_stock,
            lead_time_days,
            service_level_target,
            multi_echelon_params,
            is_active,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置安全库存
    pub fn set_safety_stock(&mut self, safety_stock: Quantity, updated_by: impl Into<String>) {
        self.safety_stock = Some(safety_stock);
        self.mark_updated(updated_by);
    }

    /// 设置再订货点
    pub fn set_reorder_point(&mut self, reorder_point: Quantity, updated_by: impl Into<String>) {
        self.reorder_point = Some(reorder_point);
        self.mark_updated(updated_by);
    }

    /// 设置最小-最大库存
    pub fn set_min_max_stock(
        &mut self,
        min_stock: Quantity,
        max_stock: Quantity,
        updated_by: impl Into<String>,
    ) -> Result<(), InventoryPolicyError> {
        // 验证最大库存大于最小库存
        if max_stock.amount() <= min_stock.amount() {
            return Err(InventoryPolicyError::InvalidParameter(
                "最大库存必须大于最小库存".to_string(),
            ));
        }

        self.min_stock = Some(min_stock);
        self.max_stock = Some(max_stock);
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 更新前置时间
    pub fn update_lead_time(&mut self, lead_time_days: u32, updated_by: impl Into<String>) {
        self.lead_time_days = lead_time_days;
        self.mark_updated(updated_by);
    }

    /// 更新服务水平目标
    pub fn update_service_level(
        &mut self,
        service_level_target: Decimal,
        updated_by: impl Into<String>,
    ) -> Result<(), InventoryPolicyError> {
        if service_level_target < Decimal::ZERO || service_level_target > Decimal::ONE_HUNDRED {
            return Err(InventoryPolicyError::InvalidServiceLevel(
                service_level_target,
            ));
        }

        self.service_level_target = service_level_target;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 设置多级库存优化参数
    pub fn set_multi_echelon_params(
        &mut self,
        params: MultiEchelonParameters,
        updated_by: impl Into<String>,
    ) {
        self.multi_echelon_params = Some(params);
        self.mark_updated(updated_by);
    }

    /// 停用策略
    pub fn deactivate(&mut self, updated_by: impl Into<String>) {
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 激活策略
    pub fn activate(&mut self, updated_by: impl Into<String>) {
        self.is_active = true;
        self.mark_updated(updated_by);
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), InventoryPolicyError> {
        if self.version != expected_version {
            return Err(InventoryPolicyError::VersionConflict {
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

    pub fn product_id(&self) -> &ProductId {
        &self.product_id
    }

    pub fn location_id(&self) -> &LocationId {
        &self.location_id
    }

    pub fn policy_type(&self) -> InventoryPolicyType {
        self.policy_type
    }

    pub fn safety_stock(&self) -> Option<&Quantity> {
        self.safety_stock.as_ref()
    }

    pub fn reorder_point(&self) -> Option<&Quantity> {
        self.reorder_point.as_ref()
    }

    pub fn min_stock(&self) -> Option<&Quantity> {
        self.min_stock.as_ref()
    }

    pub fn max_stock(&self) -> Option<&Quantity> {
        self.max_stock.as_ref()
    }

    pub fn lead_time_days(&self) -> u32 {
        self.lead_time_days
    }

    pub fn service_level_target(&self) -> Decimal {
        self.service_level_target
    }

    pub fn multi_echelon_params(&self) -> Option<&MultiEchelonParameters> {
        self.multi_echelon_params.as_ref()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new_inventory_policy() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let location_id = LocationId::new("PLANT_1000").unwrap();

        let policy = InventoryPolicy::new(
            "tenant-1",
            product_id,
            location_id,
            InventoryPolicyType::SafetyStock,
            14,
            dec!(95.0),
            "admin",
        )
        .unwrap();

        assert!(policy.is_active());
        assert_eq!(policy.lead_time_days(), 14);
    }

    #[test]
    fn test_invalid_service_level() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let location_id = LocationId::new("PLANT_1000").unwrap();

        let result = InventoryPolicy::new(
            "tenant-1",
            product_id,
            location_id,
            InventoryPolicyType::SafetyStock,
            14,
            dec!(150.0),
            "admin",
        );

        assert!(matches!(
            result,
            Err(InventoryPolicyError::InvalidServiceLevel(_))
        ));
    }
}
