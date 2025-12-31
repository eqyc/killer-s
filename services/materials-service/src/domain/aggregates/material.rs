//! 物料主数据聚合根
//!
//! 物料是物料管理的核心主数据。
//! 包含物料基本信息、批次管理、序列号管理等属性。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{MaterialId, MaterialNumber};

/// 物料错误
#[derive(Error, Debug)]
pub enum MaterialError {
    /// 物料编号无效
    #[error("物料编号无效: {0}")]
    InvalidMaterialNumber(String),
    /// 物料描述为空
    #[error("物料描述不能为空")]
    EmptyDescription,
    /// 物料类型无效
    #[error("物料类型无效")]
    InvalidMaterialType,
    /// 物料已停用
    #[error("物料已停用")]
    Inactive,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 基本计量单位为空
    #[error("基本计量单位不能为空")]
    EmptyBaseUnit,
}

/// 物料类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaterialType {
    /// 原材料
    Raw,
    /// 半成品
    SemiFinished,
    /// 成品
    Finished,
    /// 贸易品
    Trading,
    /// 包装材料
    Packaging,
    /// 服务
    Service,
    /// 非评估物料
    NonValuated,
    /// 非库存物料
    NonStock,
}

/// 物料主数据聚合根
///
/// 表示物料的完整定义，包括基本信息、管理属性和控制参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    /// 物料 ID
    id: MaterialId,
    /// 租户 ID
    tenant_id: String,
    /// 物料编号
    material_number: MaterialNumber,
    /// 物料描述（中文）
    description: String,
    /// 物料描述（英文）
    description_en: Option<String>,
    /// 物料类型
    material_type: MaterialType,
    /// 基本计量单位
    base_unit_of_measure: String,
    /// 物料组
    material_group: Option<String>,

    // 物理属性
    /// 毛重
    gross_weight: Option<rust_decimal::Decimal>,
    /// 净重
    net_weight: Option<rust_decimal::Decimal>,
    /// 重量单位
    weight_unit: Option<String>,

    // 管理标志
    /// 批次管理标志
    batch_management_required: bool,
    /// 序列号标志
    serial_number_required: bool,

    // 元数据
    /// 是否启用
    is_active: bool,
    /// 是否逻辑删除
    is_deleted: bool,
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

impl Material {
    /// 创建新的物料
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        material_number: MaterialNumber,
        description: impl Into<String>,
        material_type: MaterialType,
        base_unit_of_measure: impl Into<String>,
        created_by: impl Into<String>,
    ) -> Result<Self, MaterialError> {
        let description = description.into();
        let base_unit_of_measure = base_unit_of_measure.into().trim().to_uppercase();

        if description.trim().is_empty() {
            return Err(MaterialError::EmptyDescription);
        }

        if base_unit_of_measure.is_empty() {
            return Err(MaterialError::EmptyBaseUnit);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: MaterialId::new(),
            tenant_id: tenant_id.into(),
            material_number,
            description,
            description_en: None,
            material_type,
            base_unit_of_measure,
            material_group: None,
            gross_weight: None,
            net_weight: None,
            weight_unit: None,
            batch_management_required: false,
            serial_number_required: false,
            is_active: true,
            is_deleted: false,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建物料（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: MaterialId,
        tenant_id: String,
        material_number: MaterialNumber,
        description: String,
        description_en: Option<String>,
        material_type: MaterialType,
        base_unit_of_measure: String,
        material_group: Option<String>,
        gross_weight: Option<rust_decimal::Decimal>,
        net_weight: Option<rust_decimal::Decimal>,
        weight_unit: Option<String>,
        batch_management_required: bool,
        serial_number_required: bool,
        is_active: bool,
        is_deleted: bool,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            material_number,
            description,
            description_en,
            material_type,
            base_unit_of_measure,
            material_group,
            gross_weight,
            net_weight,
            weight_unit,
            batch_management_required,
            serial_number_required,
            is_active,
            is_deleted,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置英文描述
    pub fn set_english_description(&mut self, description: impl Into<String>, updated_by: impl Into<String>) {
        self.description_en = Some(description.into());
        self.mark_updated(updated_by);
    }

    /// 设置物料组
    pub fn set_material_group(&mut self, group: impl Into<String>, updated_by: impl Into<String>) {
        self.material_group = Some(group.into());
        self.mark_updated(updated_by);
    }

    /// 设置重量信息
    pub fn set_weight(
        &mut self,
        gross_weight: rust_decimal::Decimal,
        net_weight: rust_decimal::Decimal,
        weight_unit: impl Into<String>,
        updated_by: impl Into<String>,
    ) {
        self.gross_weight = Some(gross_weight);
        self.net_weight = Some(net_weight);
        self.weight_unit = Some(weight_unit.into().to_uppercase());
        self.mark_updated(updated_by);
    }

    /// 启用批次管理
    pub fn enable_batch_management(&mut self, updated_by: impl Into<String>) {
        self.batch_management_required = true;
        self.mark_updated(updated_by);
    }

    /// 禁用批次管理
    pub fn disable_batch_management(&mut self, updated_by: impl Into<String>) {
        self.batch_management_required = false;
        self.mark_updated(updated_by);
    }

    /// 启用序列号管理
    pub fn enable_serial_number(&mut self, updated_by: impl Into<String>) {
        self.serial_number_required = true;
        self.mark_updated(updated_by);
    }

    /// 禁用序列号管理
    pub fn disable_serial_number(&mut self, updated_by: impl Into<String>) {
        self.serial_number_required = false;
        self.mark_updated(updated_by);
    }

    /// 停用物料
    pub fn deactivate(&mut self, updated_by: impl Into<String>) {
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 激活物料
    pub fn activate(&mut self, updated_by: impl Into<String>) {
        self.is_active = true;
        self.mark_updated(updated_by);
    }

    /// 逻辑删除物料
    pub fn delete(&mut self, updated_by: impl Into<String>) {
        self.is_deleted = true;
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 检查物料是否可用
    pub fn ensure_active(&self) -> Result<(), MaterialError> {
        if !self.is_active {
            return Err(MaterialError::Inactive);
        }
        Ok(())
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), MaterialError> {
        if self.version != expected_version {
            return Err(MaterialError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> MaterialId {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn material_number(&self) -> &MaterialNumber {
        &self.material_number
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn description_en(&self) -> Option<&str> {
        self.description_en.as_deref()
    }

    pub fn material_type(&self) -> MaterialType {
        self.material_type
    }

    pub fn base_unit_of_measure(&self) -> &str {
        &self.base_unit_of_measure
    }

    pub fn material_group(&self) -> Option<&str> {
        self.material_group.as_deref()
    }

    pub fn gross_weight(&self) -> Option<rust_decimal::Decimal> {
        self.gross_weight
    }

    pub fn net_weight(&self) -> Option<rust_decimal::Decimal> {
        self.net_weight
    }

    pub fn weight_unit(&self) -> Option<&str> {
        self.weight_unit.as_deref()
    }

    pub fn batch_management_required(&self) -> bool {
        self.batch_management_required
    }

    pub fn serial_number_required(&self) -> bool {
        self.serial_number_required
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn is_deleted(&self) -> bool {
        self.is_deleted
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
    fn test_new_material() {
        let material_number = MaterialNumber::new("MAT-001").unwrap();
        let material = Material::new(
            "tenant-1",
            material_number,
            "测试物料",
            MaterialType::Raw,
            "EA",
            "admin",
        )
        .unwrap();

        assert_eq!(material.description(), "测试物料");
        assert_eq!(material.material_type(), MaterialType::Raw);
        assert_eq!(material.base_unit_of_measure(), "EA");
        assert!(material.is_active());
        assert!(!material.is_deleted());
    }

    #[test]
    fn test_empty_description() {
        let material_number = MaterialNumber::new("MAT-001").unwrap();
        let result = Material::new(
            "tenant-1",
            material_number,
            "",
            MaterialType::Raw,
            "EA",
            "admin",
        );
        assert!(matches!(result, Err(MaterialError::EmptyDescription)));
    }

    #[test]
    fn test_enable_batch_management() {
        let material_number = MaterialNumber::new("MAT-001").unwrap();
        let mut material = Material::new(
            "tenant-1",
            material_number,
            "测试物料",
            MaterialType::Raw,
            "EA",
            "admin",
        )
        .unwrap();

        assert!(!material.batch_management_required());
        material.enable_batch_management("admin");
        assert!(material.batch_management_required());
    }

    #[test]
    fn test_set_weight() {
        let material_number = MaterialNumber::new("MAT-001").unwrap();
        let mut material = Material::new(
            "tenant-1",
            material_number,
            "测试物料",
            MaterialType::Raw,
            "EA",
            "admin",
        )
        .unwrap();

        material.set_weight(dec!(10.5), dec!(10.0), "KG", "admin");
        assert_eq!(material.gross_weight(), Some(dec!(10.5)));
        assert_eq!(material.net_weight(), Some(dec!(10.0)));
        assert_eq!(material.weight_unit(), Some("KG"));
    }

    #[test]
    fn test_deactivate() {
        let material_number = MaterialNumber::new("MAT-001").unwrap();
        let mut material = Material::new(
            "tenant-1",
            material_number,
            "测试物料",
            MaterialType::Raw,
            "EA",
            "admin",
        )
        .unwrap();

        assert!(material.is_active());
        material.deactivate("admin");
        assert!(!material.is_active());
        assert!(matches!(material.ensure_active(), Err(MaterialError::Inactive)));
    }
}
