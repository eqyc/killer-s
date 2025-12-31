//! 仓库聚合根
//!
//! 仓库管理的核心聚合。
//! 封装了仓库结构管理的所有业务规则和不变式。
//!
//! # 主要功能
//! - 管理仓库基本信息
//! - 管理存储类型
//! - 管理存储区域
//! - 管理仓位
//! - 领域事件发布

use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{StorageBinCode, WarehouseId, WarehouseNumber};

/// 仓库错误
#[derive(Error, Debug)]
pub enum WarehouseError {
    /// 仓库状态无效
    #[error("仓库状态无效: {0}")]
    InvalidStatus(String),
    /// 仓位已存在
    #[error("仓位已存在: {0}")]
    BinAlreadyExists(String),
    /// 仓位未找到
    #[error("仓位未找到: {0}")]
    BinNotFound(String),
    /// 仓位被占用
    #[error("仓位被占用: {0}")]
    BinOccupied(String),
    /// 仓位已冻结
    #[error("仓位已冻结: {0}")]
    BinBlocked(String),
    /// 存储类型未找到
    #[error("存储类型未找到: {0}")]
    StorageTypeNotFound(String),
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 仓库类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WarehouseType {
    /// 未指定
    Unspecified,
    /// 配送中心
    DistributionCenter,
    /// 生产仓库
    Production,
    /// 外部仓库
    External,
}

impl Default for WarehouseType {
    fn default() -> Self {
        Self::DistributionCenter
    }
}

/// 存储类型代码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StorageTypeCode {
    /// 未指定
    Unspecified,
    /// 标准货架
    Standard,
    /// 散装存储
    Bulk,
    /// 高架存储
    HighRack,
    /// 固定仓位
    FixedBin,
}

impl Default for StorageTypeCode {
    fn default() -> Self {
        Self::Standard
    }
}

impl StorageTypeCode {
    /// 获取类型描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::Unspecified => "未指定",
            Self::Standard => "标准货架",
            Self::Bulk => "散装存储",
            Self::HighRack => "高架存储",
            Self::FixedBin => "固定仓位",
        }
    }
}

/// 存储类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageType {
    /// 存储类型代码
    code: StorageTypeCode,
    /// 描述
    description: String,
    /// 上架控制
    putaway_control: bool,
    /// 出库控制
    stock_removal_control: bool,
}

impl StorageType {
    /// 创建新的存储类型
    pub fn new(
        code: StorageTypeCode,
        description: impl Into<String>,
        putaway_control: bool,
        stock_removal_control: bool,
    ) -> Self {
        Self {
            code,
            description: description.into(),
            putaway_control,
            stock_removal_control,
        }
    }

    pub fn code(&self) -> StorageTypeCode {
        self.code
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn putaway_control(&self) -> bool {
        self.putaway_control
    }

    pub fn stock_removal_control(&self) -> bool {
        self.stock_removal_control
    }
}

/// 存储区域
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageSection {
    /// 存储类型
    storage_type: StorageTypeCode,
    /// 区域代码
    section_code: String,
    /// 描述
    description: String,
}

impl StorageSection {
    /// 创建新的存储区域
    pub fn new(
        storage_type: StorageTypeCode,
        section_code: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            storage_type,
            section_code: section_code.into(),
            description: description.into(),
        }
    }

    pub fn storage_type(&self) -> StorageTypeCode {
        self.storage_type
    }

    pub fn section_code(&self) -> &str {
        &self.section_code
    }

    pub fn description(&self) -> &str {
        &self.description
    }
}

/// 仓位
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageBin {
    /// 仓位编码
    bin_code: StorageBinCode,
    /// 存储类型
    storage_type: StorageTypeCode,
    /// 区域代码
    section_code: String,
    /// 描述
    description: String,
    /// 最大重量（公斤）
    max_weight: Option<Decimal>,
    /// 最大体积（立方米）
    max_volume: Option<Decimal>,
    /// 是否冻结
    is_blocked: bool,
    /// 冻结原因
    block_reason: Option<String>,
}

impl StorageBin {
    /// 创建新的仓位
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        bin_code: StorageBinCode,
        storage_type: StorageTypeCode,
        section_code: impl Into<String>,
        description: impl Into<String>,
        max_weight: Option<Decimal>,
        max_volume: Option<Decimal>,
    ) -> Self {
        Self {
            bin_code,
            storage_type,
            section_code: section_code.into(),
            description: description.into(),
            max_weight,
            max_volume,
            is_blocked: false,
            block_reason: None,
        }
    }

    pub fn bin_code(&self) -> &StorageBinCode {
        &self.bin_code
    }

    pub fn storage_type(&self) -> StorageTypeCode {
        self.storage_type
    }

    pub fn section_code(&self) -> &str {
        &self.section_code
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn max_weight(&self) -> Option<Decimal> {
        self.max_weight
    }

    pub fn max_volume(&self) -> Option<Decimal> {
        self.max_volume
    }

    pub fn is_blocked(&self) -> bool {
        self.is_blocked
    }

    pub fn block_reason(&self) -> Option<&str> {
        self.block_reason.as_deref()
    }

    /// 冻结仓位
    pub fn block(&mut self, reason: impl Into<String>) {
        self.is_blocked = true;
        self.block_reason = Some(reason.into());
    }

    /// 解冻仓位
    pub fn unblock(&mut self) {
        self.is_blocked = false;
        self.block_reason = None;
    }

    /// 检查重量容量
    pub fn check_weight_capacity(&self, weight: Decimal) -> bool {
        match self.max_weight {
            Some(max) => weight <= max,
            None => true,
        }
    }

    /// 检查体积容量
    pub fn check_volume_capacity(&self, volume: Decimal) -> bool {
        match self.max_volume {
            Some(max) => volume <= max,
            None => true,
        }
    }
}

/// 仓库聚合根
///
/// 仓库服务的核心聚合，管理仓库结构的完整生命周期。
///
/// # 不变式
/// - 仓库编号必须唯一
/// - 仓位编码在仓库内必须唯一
/// - 冻结的仓位不能进行库存操作
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Warehouse {
    // ========== 标识 ==========
    /// 仓库唯一ID
    id: WarehouseId,
    /// 仓库编号
    warehouse_number: WarehouseNumber,
    /// 租户ID
    tenant_id: String,

    // ========== 基本信息 ==========
    /// 仓库名称
    name: String,
    /// 仓库类型
    warehouse_type: WarehouseType,
    /// 关联工厂代码
    plant_code: Option<String>,

    // ========== 地址信息 ==========
    /// 国家
    country: Option<String>,
    /// 省/州
    region: Option<String>,
    /// 城市
    city: Option<String>,
    /// 详细地址
    street: Option<String>,
    /// 邮编
    postal_code: Option<String>,

    // ========== 仓库结构 ==========
    /// 存储类型映射
    storage_types: HashMap<StorageTypeCode, StorageType>,
    /// 存储区域列表
    storage_sections: Vec<StorageSection>,
    /// 仓位映射（仓位编码 -> 仓位）
    storage_bins: HashMap<String, StorageBin>,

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
}

impl Warehouse {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的仓库
    ///
    /// # 参数
    /// * `warehouse_number` - 仓库编号
    /// * `tenant_id` - 租户ID
    /// * `name` - 仓库名称
    /// * `warehouse_type` - 仓库类型
    /// * `created_by` - 创建人
    pub fn new(
        warehouse_number: WarehouseNumber,
        tenant_id: impl Into<String>,
        name: impl Into<String>,
        warehouse_type: WarehouseType,
        created_by: impl Into<String>,
    ) -> Self {
        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Self {
            id: WarehouseId::new(),
            warehouse_number,
            tenant_id: tenant_id.into(),
            name: name.into(),
            warehouse_type,
            plant_code: None,
            country: None,
            region: None,
            city: None,
            street: None,
            postal_code: None,
            storage_types: HashMap::new(),
            storage_sections: Vec::new(),
            storage_bins: HashMap::new(),
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        }
    }

    // =========================================================================
    // 访问器方法
    // =========================================================================

    pub fn id(&self) -> WarehouseId {
        self.id
    }

    pub fn warehouse_number(&self) -> &WarehouseNumber {
        &self.warehouse_number
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn warehouse_type(&self) -> WarehouseType {
        self.warehouse_type
    }

    pub fn plant_code(&self) -> Option<&str> {
        self.plant_code.as_deref()
    }

    pub fn storage_types(&self) -> &HashMap<StorageTypeCode, StorageType> {
        &self.storage_types
    }

    pub fn storage_sections(&self) -> &[StorageSection] {
        &self.storage_sections
    }

    pub fn storage_bins(&self) -> &HashMap<String, StorageBin> {
        &self.storage_bins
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

    // =========================================================================
    // 存储类型管理
    // =========================================================================

    /// 添加存储类型
    pub fn add_storage_type(
        &mut self,
        storage_type: StorageType,
        updated_by: impl Into<String>,
    ) {
        self.storage_types
            .insert(storage_type.code(), storage_type);
        self.touch(updated_by);
    }

    /// 获取存储类型
    pub fn get_storage_type(&self, code: StorageTypeCode) -> Option<&StorageType> {
        self.storage_types.get(&code)
    }

    // =========================================================================
    // 存储区域管理
    // =========================================================================

    /// 添加存储区域
    pub fn add_storage_section(
        &mut self,
        section: StorageSection,
        updated_by: impl Into<String>,
    ) -> Result<(), WarehouseError> {
        // 检查存储类型是否存在
        if !self.storage_types.contains_key(&section.storage_type()) {
            return Err(WarehouseError::StorageTypeNotFound(format!(
                "{:?}",
                section.storage_type()
            )));
        }

        self.storage_sections.push(section);
        self.touch(updated_by);
        Ok(())
    }

    // =========================================================================
    // 仓位管理
    // =========================================================================

    /// 添加仓位
    pub fn add_storage_bin(
        &mut self,
        bin: StorageBin,
        updated_by: impl Into<String>,
    ) -> Result<(), WarehouseError> {
        let bin_code = bin.bin_code().value().to_string();

        // 检查仓位是否已存在
        if self.storage_bins.contains_key(&bin_code) {
            return Err(WarehouseError::BinAlreadyExists(bin_code));
        }

        // 检查存储类型是否存在
        if !self.storage_types.contains_key(&bin.storage_type()) {
            return Err(WarehouseError::StorageTypeNotFound(format!(
                "{:?}",
                bin.storage_type()
            )));
        }

        self.storage_bins.insert(bin_code, bin);
        self.touch(updated_by);
        Ok(())
    }

    /// 获取仓位
    pub fn get_storage_bin(&self, bin_code: &str) -> Option<&StorageBin> {
        self.storage_bins.get(bin_code)
    }

    /// 获取仓位（可变）
    pub fn get_storage_bin_mut(&mut self, bin_code: &str) -> Option<&mut StorageBin> {
        self.storage_bins.get_mut(bin_code)
    }

    /// 冻结仓位
    pub fn block_storage_bin(
        &mut self,
        bin_code: &str,
        reason: impl Into<String>,
        updated_by: impl Into<String>,
    ) -> Result<(), WarehouseError> {
        let bin = self
            .storage_bins
            .get_mut(bin_code)
            .ok_or_else(|| WarehouseError::BinNotFound(bin_code.to_string()))?;

        bin.block(reason);
        self.touch(updated_by);
        Ok(())
    }

    /// 解冻仓位
    pub fn unblock_storage_bin(
        &mut self,
        bin_code: &str,
        updated_by: impl Into<String>,
    ) -> Result<(), WarehouseError> {
        let bin = self
            .storage_bins
            .get_mut(bin_code)
            .ok_or_else(|| WarehouseError::BinNotFound(bin_code.to_string()))?;

        bin.unblock();
        self.touch(updated_by);
        Ok(())
    }

    /// 查找可用仓位
    pub fn find_available_bins(&self, storage_type: StorageTypeCode) -> Vec<&StorageBin> {
        self.storage_bins
            .values()
            .filter(|bin| bin.storage_type() == storage_type && !bin.is_blocked())
            .collect()
    }

    // =========================================================================
    // 地址管理
    // =========================================================================

    /// 设置地址
    #[allow(clippy::too_many_arguments)]
    pub fn set_address(
        &mut self,
        country: Option<String>,
        region: Option<String>,
        city: Option<String>,
        street: Option<String>,
        postal_code: Option<String>,
        updated_by: impl Into<String>,
    ) {
        self.country = country;
        self.region = region;
        self.city = city;
        self.street = street;
        self.postal_code = postal_code;
        self.touch(updated_by);
    }

    /// 设置工厂代码
    pub fn set_plant_code(&mut self, plant_code: impl Into<String>, updated_by: impl Into<String>) {
        self.plant_code = Some(plant_code.into());
        self.touch(updated_by);
    }

    // =========================================================================
    // 辅助方法
    // =========================================================================

    /// 更新时间戳
    fn touch(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查乐观锁版本
    pub fn check_version(&self, expected: i64) -> Result<(), WarehouseError> {
        if self.version != expected {
            return Err(WarehouseError::VersionConflict {
                expected,
                actual: self.version,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_warehouse() -> Warehouse {
        Warehouse::new(
            WarehouseNumber::new("0001").unwrap(),
            "tenant-1",
            "测试仓库",
            WarehouseType::DistributionCenter,
            "test-user",
        )
    }

    #[test]
    fn test_create_warehouse() {
        let warehouse = create_test_warehouse();
        assert_eq!(warehouse.name(), "测试仓库");
        assert_eq!(warehouse.warehouse_type(), WarehouseType::DistributionCenter);
        assert_eq!(warehouse.version(), 1);
    }

    #[test]
    fn test_add_storage_type() {
        let mut warehouse = create_test_warehouse();
        let storage_type = StorageType::new(
            StorageTypeCode::Standard,
            "标准货架",
            true,
            true,
        );

        warehouse.add_storage_type(storage_type, "user");
        assert!(warehouse.get_storage_type(StorageTypeCode::Standard).is_some());
    }

    #[test]
    fn test_add_storage_bin() {
        let mut warehouse = create_test_warehouse();

        // 先添加存储类型
        warehouse.add_storage_type(
            StorageType::new(StorageTypeCode::Standard, "标准货架", true, true),
            "user",
        );

        // 添加仓位
        let bin = StorageBin::new(
            StorageBinCode::new("A-01-01").unwrap(),
            StorageTypeCode::Standard,
            "A",
            "A区第1排第1层",
            Some(dec!(1000)),
            Some(dec!(10)),
        );

        warehouse.add_storage_bin(bin, "user").unwrap();
        assert!(warehouse.get_storage_bin("A-01-01").is_some());
    }

    #[test]
    fn test_block_unblock_bin() {
        let mut warehouse = create_test_warehouse();

        warehouse.add_storage_type(
            StorageType::new(StorageTypeCode::Standard, "标准货架", true, true),
            "user",
        );

        let bin = StorageBin::new(
            StorageBinCode::new("A-01-01").unwrap(),
            StorageTypeCode::Standard,
            "A",
            "测试仓位",
            None,
            None,
        );

        warehouse.add_storage_bin(bin, "user").unwrap();

        // 冻结仓位
        warehouse
            .block_storage_bin("A-01-01", "维修中", "user")
            .unwrap();
        let blocked_bin = warehouse.get_storage_bin("A-01-01").unwrap();
        assert!(blocked_bin.is_blocked());

        // 解冻仓位
        warehouse.unblock_storage_bin("A-01-01", "user").unwrap();
        let unblocked_bin = warehouse.get_storage_bin("A-01-01").unwrap();
        assert!(!unblocked_bin.is_blocked());
    }

    #[test]
    fn test_find_available_bins() {
        let mut warehouse = create_test_warehouse();

        warehouse.add_storage_type(
            StorageType::new(StorageTypeCode::Standard, "标准货架", true, true),
            "user",
        );

        // 添加两个仓位
        warehouse
            .add_storage_bin(
                StorageBin::new(
                    StorageBinCode::new("A-01-01").unwrap(),
                    StorageTypeCode::Standard,
                    "A",
                    "仓位1",
                    None,
                    None,
                ),
                "user",
            )
            .unwrap();

        warehouse
            .add_storage_bin(
                StorageBin::new(
                    StorageBinCode::new("A-01-02").unwrap(),
                    StorageTypeCode::Standard,
                    "A",
                    "仓位2",
                    None,
                    None,
                ),
                "user",
            )
            .unwrap();

        // 冻结一个仓位
        warehouse
            .block_storage_bin("A-01-01", "维修", "user")
            .unwrap();

        // 查找可用仓位
        let available = warehouse.find_available_bins(StorageTypeCode::Standard);
        assert_eq!(available.len(), 1);
        assert_eq!(available[0].bin_code().value(), "A-01-02");
    }

    #[test]
    fn test_version_check() {
        let warehouse = create_test_warehouse();
        assert!(warehouse.check_version(1).is_ok());
        assert!(warehouse.check_version(2).is_err());
    }
}
