//! 供应链预警聚合根
//!
//! 供应链预警用于监控和通知供应链中的异常情况。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{LocationId, ProductId};

/// 供应链预警错误
#[derive(Error, Debug)]
pub enum SupplyChainAlertError {
    /// 预警类型为空
    #[error("预警类型不能为空")]
    EmptyAlertType,
    /// 描述为空
    #[error("描述不能为空")]
    EmptyDescription,
    /// 预警已解决
    #[error("预警已解决")]
    AlreadyResolved,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 预警严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlertSeverity {
    /// 低
    Low = 1,
    /// 中
    Medium = 2,
    /// 高
    High = 3,
    /// 严重
    Critical = 4,
}

impl AlertSeverity {
    pub fn description(&self) -> &'static str {
        match self {
            Self::Low => "低",
            Self::Medium => "中",
            Self::High => "高",
            Self::Critical => "严重",
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
            Self::Critical => "CRITICAL",
        }
    }
}

/// 预警类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlertType {
    /// 库存短缺风险
    StockoutRisk,
    /// 延迟交货
    DelayedDelivery,
    /// 质量问题
    QualityIssue,
    /// 过量库存
    ExcessInventory,
    /// 供应商问题
    SupplierIssue,
    /// 需求激增
    DemandSpike,
    /// 产能约束
    CapacityConstraint,
}

impl AlertType {
    pub fn description(&self) -> &'static str {
        match self {
            Self::StockoutRisk => "库存短缺风险",
            Self::DelayedDelivery => "延迟交货",
            Self::QualityIssue => "质量问题",
            Self::ExcessInventory => "过量库存",
            Self::SupplierIssue => "供应商问题",
            Self::DemandSpike => "需求激增",
            Self::CapacityConstraint => "产能约束",
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::StockoutRisk => "STOCKOUT_RISK",
            Self::DelayedDelivery => "DELAYED_DELIVERY",
            Self::QualityIssue => "QUALITY_ISSUE",
            Self::ExcessInventory => "EXCESS_INVENTORY",
            Self::SupplierIssue => "SUPPLIER_ISSUE",
            Self::DemandSpike => "DEMAND_SPIKE",
            Self::CapacityConstraint => "CAPACITY_CONSTRAINT",
        }
    }
}

/// 预警影响范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertImpact {
    /// 受影响的产品列表
    affected_products: Vec<ProductId>,
    /// 受影响的地点列表
    affected_locations: Vec<LocationId>,
    /// 预计影响数量
    estimated_impact_quantity: Option<String>,
    /// 预计影响金额
    estimated_impact_value: Option<String>,
}

impl AlertImpact {
    /// 创建新的影响范围
    pub fn new(
        affected_products: Vec<ProductId>,
        affected_locations: Vec<LocationId>,
    ) -> Self {
        Self {
            affected_products,
            affected_locations,
            estimated_impact_quantity: None,
            estimated_impact_value: None,
        }
    }

    /// 设置预计影响
    pub fn with_estimates(
        mut self,
        quantity: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.estimated_impact_quantity = Some(quantity.into());
        self.estimated_impact_value = Some(value.into());
        self
    }

    // Getters
    pub fn affected_products(&self) -> &[ProductId] {
        &self.affected_products
    }

    pub fn affected_locations(&self) -> &[LocationId] {
        &self.affected_locations
    }

    pub fn estimated_impact_quantity(&self) -> Option<&str> {
        self.estimated_impact_quantity.as_deref()
    }

    pub fn estimated_impact_value(&self) -> Option<&str> {
        self.estimated_impact_value.as_deref()
    }
}

/// 供应链预警聚合根
///
/// 表示供应链中检测到的异常情况和预警。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyChainAlert {
    /// 预警 ID
    id: uuid::Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 严重程度
    severity: AlertSeverity,
    /// 预警类型
    alert_type: AlertType,
    /// 产品 ID（可选）
    product_id: Option<ProductId>,
    /// 地点 ID（可选）
    location_id: Option<LocationId>,
    /// 描述
    description: String,
    /// 影响范围
    impact: Option<AlertImpact>,
    /// 检测时间
    detected_at: NaiveDateTime,
    /// 是否已解决
    resolved: bool,
    /// 解决时间
    resolved_at: Option<NaiveDateTime>,
    /// 解决人
    resolved_by: Option<String>,
    /// 解决备注
    resolution_notes: Option<String>,

    // 元数据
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

impl SupplyChainAlert {
    /// 创建新的供应链预警
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        severity: AlertSeverity,
        alert_type: AlertType,
        description: impl Into<String>,
        product_id: Option<ProductId>,
        location_id: Option<LocationId>,
        created_by: impl Into<String>,
    ) -> Result<Self, SupplyChainAlertError> {
        let description = description.into().trim().to_string();

        if description.is_empty() {
            return Err(SupplyChainAlertError::EmptyDescription);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: uuid::Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            severity,
            alert_type,
            product_id,
            location_id,
            description,
            impact: None,
            detected_at: now,
            resolved: false,
            resolved_at: None,
            resolved_by: None,
            resolution_notes: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建供应链预警（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: uuid::Uuid,
        tenant_id: String,
        severity: AlertSeverity,
        alert_type: AlertType,
        product_id: Option<ProductId>,
        location_id: Option<LocationId>,
        description: String,
        impact: Option<AlertImpact>,
        detected_at: NaiveDateTime,
        resolved: bool,
        resolved_at: Option<NaiveDateTime>,
        resolved_by: Option<String>,
        resolution_notes: Option<String>,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            severity,
            alert_type,
            product_id,
            location_id,
            description,
            impact,
            detected_at,
            resolved,
            resolved_at,
            resolved_by,
            resolution_notes,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置影响范围
    pub fn set_impact(&mut self, impact: AlertImpact, updated_by: impl Into<String>) {
        self.impact = Some(impact);
        self.mark_updated(updated_by);
    }

    /// 更新严重程度
    pub fn update_severity(&mut self, severity: AlertSeverity, updated_by: impl Into<String>) {
        self.severity = severity;
        self.mark_updated(updated_by);
    }

    /// 解决预警
    pub fn resolve(
        &mut self,
        resolution_notes: impl Into<String>,
        resolved_by: impl Into<String>,
    ) -> Result<(), SupplyChainAlertError> {
        if self.resolved {
            return Err(SupplyChainAlertError::AlreadyResolved);
        }

        let resolved_by = resolved_by.into();
        self.resolved = true;
        self.resolved_at = Some(Utc::now().naive_utc());
        self.resolved_by = Some(resolved_by.clone());
        self.resolution_notes = Some(resolution_notes.into());
        self.mark_updated(resolved_by);
        Ok(())
    }

    /// 重新打开预警
    pub fn reopen(&mut self, updated_by: impl Into<String>) {
        self.resolved = false;
        self.resolved_at = None;
        self.resolved_by = None;
        self.resolution_notes = None;
        self.mark_updated(updated_by);
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), SupplyChainAlertError> {
        if self.version != expected_version {
            return Err(SupplyChainAlertError::VersionConflict {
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

    pub fn severity(&self) -> AlertSeverity {
        self.severity
    }

    pub fn alert_type(&self) -> AlertType {
        self.alert_type
    }

    pub fn product_id(&self) -> Option<&ProductId> {
        self.product_id.as_ref()
    }

    pub fn location_id(&self) -> Option<&LocationId> {
        self.location_id.as_ref()
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn impact(&self) -> Option<&AlertImpact> {
        self.impact.as_ref()
    }

    pub fn detected_at(&self) -> NaiveDateTime {
        self.detected_at
    }

    pub fn resolved(&self) -> bool {
        self.resolved
    }

    pub fn resolved_at(&self) -> Option<NaiveDateTime> {
        self.resolved_at
    }

    pub fn resolved_by(&self) -> Option<&str> {
        self.resolved_by.as_deref()
    }

    pub fn resolution_notes(&self) -> Option<&str> {
        self.resolution_notes.as_deref()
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

    #[test]
    fn test_new_supply_chain_alert() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let location_id = LocationId::new("PLANT_1000").unwrap();

        let alert = SupplyChainAlert::new(
            "tenant-1",
            AlertSeverity::High,
            AlertType::StockoutRisk,
            "库存即将短缺",
            Some(product_id),
            Some(location_id),
            "system",
        )
        .unwrap();

        assert!(!alert.resolved());
        assert_eq!(alert.severity(), AlertSeverity::High);
    }

    #[test]
    fn test_resolve_alert() {
        let alert = SupplyChainAlert::new(
            "tenant-1",
            AlertSeverity::Medium,
            AlertType::DelayedDelivery,
            "交货延迟",
            None,
            None,
            "system",
        )
        .unwrap();

        let mut alert = alert;
        alert.resolve("已协调新的交货日期", "admin").unwrap();
        assert!(alert.resolved());
        assert!(alert.resolved_by().is_some());
    }
}
