//! 货物移动聚合根
//!
//! 货物移动记录库存的所有变化。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{MaterialId, Money, PlantCode, Quantity, StorageLocation};

/// 货物移动错误
#[derive(Error, Debug)]
pub enum GoodsMovementError {
    /// 凭证编号无效
    #[error("凭证编号无效: {0}")]
    InvalidDocumentNumber(String),
    /// 移动类型无效
    #[error("移动类型无效")]
    InvalidMovementType,
    /// 数量无效
    #[error("数量无效: {0}")]
    InvalidQuantity(String),
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 移动类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MovementType {
    /// 101 - 采购订单收货
    GoodsReceiptPO,
    /// 201 - 成本中心领料
    GoodsIssueCostCenter,
    /// 261 - 生产订单领料
    GoodsIssueProduction,
    /// 311 - 存储地点转移
    TransferPosting,
    /// 561 - 初始库存录入
    InitialEntry,
    /// 551 - 报废
    Scrap,
    /// 122 - 退货
    GoodsReturn,
    /// 351 - 库存转移订单
    StockTransferOrder,
}

/// 库存类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StockType {
    /// 可用库存
    Unrestricted,
    /// 质检库存
    QualityInspection,
    /// 冻结库存
    Blocked,
    /// 在途库存
    InTransit,
    /// 退货库存
    Returns,
}

/// 货物移动聚合根
///
/// 记录库存的每一次变化，包括收货、发货、转储等。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsMovement {
    /// 货物移动 ID
    id: Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 物料 ID
    material_id: MaterialId,
    /// 工厂代码
    plant_code: PlantCode,
    /// 存储地点
    storage_location: StorageLocation,
    /// 移动类型
    movement_type: MovementType,
    /// 数量
    quantity: Quantity,
    /// 金额（本位币）
    amount_local: Option<Money>,
    /// 移动日期
    movement_date: NaiveDateTime,
    /// 凭证编号
    document_number: String,
    /// 会计年度
    fiscal_year: i32,
    /// 参考单据
    reference_document: Option<String>,
    /// 批次号
    batch_number: Option<String>,
    /// 库存类型
    stock_type: StockType,
    /// 过账人
    posted_by: String,

    // 元数据
    /// 创建时间
    created_at: NaiveDateTime,
    /// 乐观锁版本号
    version: i64,
}

impl GoodsMovement {
    /// 创建新的货物移动
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        material_id: MaterialId,
        plant_code: PlantCode,
        storage_location: StorageLocation,
        movement_type: MovementType,
        quantity: Quantity,
        movement_date: NaiveDateTime,
        document_number: impl Into<String>,
        fiscal_year: i32,
        stock_type: StockType,
        posted_by: impl Into<String>,
    ) -> Result<Self, GoodsMovementError> {
        let document_number = document_number.into().trim().to_uppercase();

        if document_number.is_empty() {
            return Err(GoodsMovementError::InvalidDocumentNumber("凭证编号不能为空".to_string()));
        }

        // 验证数量为正
        quantity.ensure_non_negative()
            .map_err(|e| GoodsMovementError::InvalidQuantity(e.to_string()))?;

        let now = Utc::now().naive_utc();

        Ok(Self {
            id: Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            material_id,
            plant_code,
            storage_location,
            movement_type,
            quantity,
            amount_local: None,
            movement_date,
            document_number,
            fiscal_year,
            reference_document: None,
            batch_number: None,
            stock_type,
            posted_by: posted_by.into(),
            created_at: now,
            version: 1,
        })
    }

    /// 从持久化数据重建货物移动（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: Uuid,
        tenant_id: String,
        material_id: MaterialId,
        plant_code: PlantCode,
        storage_location: StorageLocation,
        movement_type: MovementType,
        quantity: Quantity,
        amount_local: Option<Money>,
        movement_date: NaiveDateTime,
        document_number: String,
        fiscal_year: i32,
        reference_document: Option<String>,
        batch_number: Option<String>,
        stock_type: StockType,
        posted_by: String,
        created_at: NaiveDateTime,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            material_id,
            plant_code,
            storage_location,
            movement_type,
            quantity,
            amount_local,
            movement_date,
            document_number,
            fiscal_year,
            reference_document,
            batch_number,
            stock_type,
            posted_by,
            created_at,
            version,
        }
    }

    /// 设置金额
    pub fn set_amount(&mut self, amount: Money) {
        self.amount_local = Some(amount);
    }

    /// 设置参考单据
    pub fn set_reference_document(&mut self, reference: impl Into<String>) {
        self.reference_document = Some(reference.into());
    }

    /// 设置批次号
    pub fn set_batch_number(&mut self, batch: impl Into<String>) {
        self.batch_number = Some(batch.into());
    }

    // Getters
    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn material_id(&self) -> MaterialId {
        self.material_id
    }

    pub fn plant_code(&self) -> &PlantCode {
        &self.plant_code
    }

    pub fn storage_location(&self) -> &StorageLocation {
        &self.storage_location
    }

    pub fn movement_type(&self) -> MovementType {
        self.movement_type
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    pub fn amount_local(&self) -> Option<&Money> {
        self.amount_local.as_ref()
    }

    pub fn movement_date(&self) -> NaiveDateTime {
        self.movement_date
    }

    pub fn document_number(&self) -> &str {
        &self.document_number
    }

    pub fn fiscal_year(&self) -> i32 {
        self.fiscal_year
    }

    pub fn reference_document(&self) -> Option<&str> {
        self.reference_document.as_deref()
    }

    pub fn batch_number(&self) -> Option<&str> {
        self.batch_number.as_deref()
    }

    pub fn stock_type(&self) -> StockType {
        self.stock_type
    }

    pub fn posted_by(&self) -> &str {
        &self.posted_by
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}
