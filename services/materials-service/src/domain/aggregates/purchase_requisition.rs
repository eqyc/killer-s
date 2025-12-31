//! 采购申请聚合根
//!
//! 采购申请是采购流程的起点。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{MaterialId, PlantCode, Quantity, StorageLocation};

/// 采购申请错误
#[derive(Error, Debug)]
pub enum PurchaseRequisitionError {
    /// 采购申请编号无效
    #[error("采购申请编号无效: {0}")]
    InvalidPRNumber(String),
    /// 申请行项目为空
    #[error("采购申请必须包含至少一个行项目")]
    EmptyItems,
    /// 申请状态无效
    #[error("申请状态无效的操作")]
    InvalidStatusTransition,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 采购申请状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PRStatus {
    /// 已创建
    Created,
    /// 已审批
    Approved,
    /// 已拒绝
    Rejected,
    /// 已发布
    Released,
}

/// 采购申请行项目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PRItem {
    /// 行项目编号
    pub item_number: i32,
    /// 物料 ID
    pub material_id: MaterialId,
    /// 数量
    pub quantity: Quantity,
    /// 交货日期
    pub delivery_date: NaiveDateTime,
    /// 工厂代码
    pub plant_code: PlantCode,
    /// 存储地点
    pub storage_location: StorageLocation,
    /// 采购组
    pub purch_group: String,
    /// 描述
    pub description: Option<String>,
}

/// 采购申请聚合根
///
/// 表示采购申请的完整定义，包括表头和行项目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseRequisition {
    /// 采购申请 ID
    id: Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 采购申请编号
    pr_number: String,
    /// 采购申请类型
    pr_type: String,
    /// 申请行项目
    items: Vec<PRItem>,
    /// 申请状态
    status: PRStatus,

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

impl PurchaseRequisition {
    /// 创建新的采购申请
    pub fn new(
        tenant_id: impl Into<String>,
        pr_number: impl Into<String>,
        pr_type: impl Into<String>,
        items: Vec<PRItem>,
        created_by: impl Into<String>,
    ) -> Result<Self, PurchaseRequisitionError> {
        let pr_number = pr_number.into().trim().to_uppercase();

        if pr_number.is_empty() {
            return Err(PurchaseRequisitionError::InvalidPRNumber("采购申请编号不能为空".to_string()));
        }

        if items.is_empty() {
            return Err(PurchaseRequisitionError::EmptyItems);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            pr_number,
            pr_type: pr_type.into(),
            items,
            status: PRStatus::Created,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建采购申请（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: Uuid,
        tenant_id: String,
        pr_number: String,
        pr_type: String,
        items: Vec<PRItem>,
        status: PRStatus,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            pr_number,
            pr_type,
            items,
            status,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 审批采购申请
    pub fn approve(&mut self, updated_by: impl Into<String>) -> Result<(), PurchaseRequisitionError> {
        if self.status != PRStatus::Created {
            return Err(PurchaseRequisitionError::InvalidStatusTransition);
        }
        self.status = PRStatus::Approved;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 拒绝采购申请
    pub fn reject(&mut self, updated_by: impl Into<String>) -> Result<(), PurchaseRequisitionError> {
        if self.status != PRStatus::Created {
            return Err(PurchaseRequisitionError::InvalidStatusTransition);
        }
        self.status = PRStatus::Rejected;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 发布采购申请
    pub fn release(&mut self, updated_by: impl Into<String>) -> Result<(), PurchaseRequisitionError> {
        if self.status != PRStatus::Approved {
            return Err(PurchaseRequisitionError::InvalidStatusTransition);
        }
        self.status = PRStatus::Released;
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
    pub fn check_version(&self, expected_version: i64) -> Result<(), PurchaseRequisitionError> {
        if self.version != expected_version {
            return Err(PurchaseRequisitionError::VersionConflict {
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

    pub fn pr_number(&self) -> &str {
        &self.pr_number
    }

    pub fn pr_type(&self) -> &str {
        &self.pr_type
    }

    pub fn items(&self) -> &[PRItem] {
        &self.items
    }

    pub fn status(&self) -> PRStatus {
        self.status
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}
