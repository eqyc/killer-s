//! 采购订单聚合根
//!
//! 采购订单是采购业务的核心单据。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{MaterialId, Money, PlantCode, Quantity, StorageLocation};

/// 采购订单错误
#[derive(Error, Debug)]
pub enum PurchaseOrderError {
    /// 采购订单编号无效
    #[error("采购订单编号无效: {0}")]
    InvalidPONumber(String),
    /// 供应商 ID 为空
    #[error("供应商 ID 不能为空")]
    EmptyVendorId,
    /// 订单行项目为空
    #[error("采购订单必须包含至少一个行项目")]
    EmptyItems,
    /// 订单状态无效
    #[error("订单状态无效的操作")]
    InvalidStatusTransition,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 采购订单状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum POStatus {
    /// 已创建
    Created,
    /// 已发布
    Released,
    /// 已完成
    Completed,
}

/// 采购订单行项目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct POItem {
    /// 行项目编号
    pub item_number: i32,
    /// 物料 ID
    pub material_id: MaterialId,
    /// 数量
    pub quantity: Quantity,
    /// 净价
    pub net_price: Money,
    /// 交货日期
    pub delivery_date: NaiveDateTime,
    /// 工厂代码
    pub plant_code: PlantCode,
    /// 存储地点
    pub storage_location: StorageLocation,
    /// 已收货数量
    pub received_quantity: Quantity,
}

/// 采购订单聚合根
///
/// 表示采购订单的完整定义，包括表头和行项目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrder {
    /// 采购订单 ID
    id: Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 采购订单编号
    po_number: String,
    /// 采购订单类型
    po_type: String,
    /// 供应商 ID
    vendor_id: Uuid,
    /// 采购组织
    purch_org: String,
    /// 采购组
    purch_group: String,
    /// 订单行项目
    items: Vec<POItem>,
    /// 订单状态
    status: POStatus,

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

impl PurchaseOrder {
    /// 创建新的采购订单
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        po_number: impl Into<String>,
        po_type: impl Into<String>,
        vendor_id: Uuid,
        purch_org: impl Into<String>,
        purch_group: impl Into<String>,
        items: Vec<POItem>,
        created_by: impl Into<String>,
    ) -> Result<Self, PurchaseOrderError> {
        let po_number = po_number.into().trim().to_uppercase();

        if po_number.is_empty() {
            return Err(PurchaseOrderError::InvalidPONumber("采购订单编号不能为空".to_string()));
        }

        if items.is_empty() {
            return Err(PurchaseOrderError::EmptyItems);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            po_number,
            po_type: po_type.into(),
            vendor_id,
            purch_org: purch_org.into(),
            purch_group: purch_group.into(),
            items,
            status: POStatus::Created,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建采购订单（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: Uuid,
        tenant_id: String,
        po_number: String,
        po_type: String,
        vendor_id: Uuid,
        purch_org: String,
        purch_group: String,
        items: Vec<POItem>,
        status: POStatus,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            po_number,
            po_type,
            vendor_id,
            purch_org,
            purch_group,
            items,
            status,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 发布采购订单
    pub fn release(&mut self, updated_by: impl Into<String>) -> Result<(), PurchaseOrderError> {
        if self.status != POStatus::Created {
            return Err(PurchaseOrderError::InvalidStatusTransition);
        }
        self.status = POStatus::Released;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 完成采购订单
    pub fn complete(&mut self, updated_by: impl Into<String>) -> Result<(), PurchaseOrderError> {
        if self.status != POStatus::Released {
            return Err(PurchaseOrderError::InvalidStatusTransition);
        }
        self.status = POStatus::Completed;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 记录收货数量
    pub fn record_goods_receipt(
        &mut self,
        item_number: i32,
        received_qty: Quantity,
        updated_by: impl Into<String>,
    ) -> Result<(), PurchaseOrderError> {
        if let Some(item) = self.items.iter_mut().find(|i| i.item_number == item_number) {
            // 简化处理：直接累加收货数量
            item.received_quantity = item.received_quantity.add(&received_qty)
                .map_err(|e| PurchaseOrderError::InvalidPONumber(e.to_string()))?;
            self.mark_updated(updated_by);
            Ok(())
        } else {
            Err(PurchaseOrderError::InvalidPONumber(format!("行项目 {} 不存在", item_number)))
        }
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), PurchaseOrderError> {
        if self.version != expected_version {
            return Err(PurchaseOrderError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn po_number(&self) -> &str {
        &self.po_number
    }

    pub fn po_type(&self) -> &str {
        &self.po_type
    }

    pub fn vendor_id(&self) -> Uuid {
        self.vendor_id
    }

    pub fn purch_org(&self) -> &str {
        &self.purch_org
    }

    pub fn purch_group(&self) -> &str {
        &self.purch_group
    }

    pub fn items(&self) -> &[POItem] {
        &self.items
    }

    pub fn status(&self) -> POStatus {
        self.status
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}
