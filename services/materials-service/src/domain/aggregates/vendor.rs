//! 供应商聚合根
//!
//! 供应商是采购管理的核心主数据。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// 供应商错误
#[derive(Error, Debug)]
pub enum VendorError {
    /// 供应商编号无效
    #[error("供应商编号无效: {0}")]
    InvalidVendorNumber(String),
    /// 供应商名称为空
    #[error("供应商名称不能为空")]
    EmptyName,
    /// 供应商已停用
    #[error("供应商已停用")]
    Inactive,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 地址信息
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// 街道地址
    pub street: Option<String>,
    /// 城市
    pub city: Option<String>,
    /// 省/州
    pub region: Option<String>,
    /// 邮政编码
    pub postal_code: Option<String>,
    /// 国家代码
    pub country: Option<String>,
}

impl Address {
    pub fn new() -> Self {
        Self {
            street: None,
            city: None,
            region: None,
            postal_code: None,
            country: None,
        }
    }
}

impl Default for Address {
    fn default() -> Self {
        Self::new()
    }
}

/// 供应商聚合根
///
/// 表示供应商的完整定义，包括基本信息、地址、付款条款等。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vendor {
    /// 供应商 ID
    id: Uuid,
    /// 租户 ID
    tenant_id: String,
    /// 供应商编号
    vendor_number: String,
    /// 供应商名称
    name: String,
    /// 供应商名称2
    name2: Option<String>,
    /// 地址
    address: Address,
    /// 国家
    country: Option<String>,
    /// 税号
    tax_number: Option<String>,
    /// 付款条款
    payment_terms: Option<String>,
    /// 统驭科目
    recon_account: Option<String>,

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

impl Vendor {
    /// 创建新的供应商
    pub fn new(
        tenant_id: impl Into<String>,
        vendor_number: impl Into<String>,
        name: impl Into<String>,
        created_by: impl Into<String>,
    ) -> Result<Self, VendorError> {
        let vendor_number = vendor_number.into().trim().to_uppercase();
        let name = name.into();

        if vendor_number.is_empty() {
            return Err(VendorError::InvalidVendorNumber("供应商编号不能为空".to_string()));
        }

        if name.trim().is_empty() {
            return Err(VendorError::EmptyName);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            tenant_id: tenant_id.into(),
            vendor_number,
            name,
            name2: None,
            address: Address::new(),
            country: None,
            tax_number: None,
            payment_terms: None,
            recon_account: None,
            is_active: true,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建供应商（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: Uuid,
        tenant_id: String,
        vendor_number: String,
        name: String,
        name2: Option<String>,
        address: Address,
        country: Option<String>,
        tax_number: Option<String>,
        payment_terms: Option<String>,
        recon_account: Option<String>,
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
            vendor_number,
            name,
            name2,
            address,
            country,
            tax_number,
            payment_terms,
            recon_account,
            is_active,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置第二名称
    pub fn set_name2(&mut self, name2: impl Into<String>, updated_by: impl Into<String>) {
        self.name2 = Some(name2.into());
        self.mark_updated(updated_by);
    }

    /// 设置地址
    pub fn set_address(&mut self, address: Address, updated_by: impl Into<String>) {
        self.address = address;
        self.mark_updated(updated_by);
    }

    /// 设置国家
    pub fn set_country(&mut self, country: impl Into<String>, updated_by: impl Into<String>) {
        self.country = Some(country.into());
        self.mark_updated(updated_by);
    }

    /// 设置税号
    pub fn set_tax_number(&mut self, tax_number: impl Into<String>, updated_by: impl Into<String>) {
        self.tax_number = Some(tax_number.into());
        self.mark_updated(updated_by);
    }

    /// 设置付款条款
    pub fn set_payment_terms(&mut self, payment_terms: impl Into<String>, updated_by: impl Into<String>) {
        self.payment_terms = Some(payment_terms.into());
        self.mark_updated(updated_by);
    }

    /// 设置统驭科目
    pub fn set_recon_account(&mut self, recon_account: impl Into<String>, updated_by: impl Into<String>) {
        self.recon_account = Some(recon_account.into());
        self.mark_updated(updated_by);
    }

    /// 停用供应商
    pub fn deactivate(&mut self, updated_by: impl Into<String>) {
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 激活供应商
    pub fn activate(&mut self, updated_by: impl Into<String>) {
        self.is_active = true;
        self.mark_updated(updated_by);
    }

    /// 检查供应商是否可用
    pub fn ensure_active(&self) -> Result<(), VendorError> {
        if !self.is_active {
            return Err(VendorError::Inactive);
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
    pub fn check_version(&self, expected_version: i64) -> Result<(), VendorError> {
        if self.version != expected_version {
            return Err(VendorError::VersionConflict {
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

    pub fn vendor_number(&self) -> &str {
        &self.vendor_number
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name2(&self) -> Option<&str> {
        self.name2.as_deref()
    }

    pub fn address(&self) -> &Address {
        &self.address
    }

    pub fn country(&self) -> Option<&str> {
        self.country.as_deref()
    }

    pub fn tax_number(&self) -> Option<&str> {
        self.tax_number.as_deref()
    }

    pub fn payment_terms(&self) -> Option<&str> {
        self.payment_terms.as_deref()
    }

    pub fn recon_account(&self) -> Option<&str> {
        self.recon_account.as_deref()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_vendor() {
        let vendor = Vendor::new("tenant-1", "V001", "测试供应商", "admin").unwrap();

        assert_eq!(vendor.vendor_number(), "V001");
        assert_eq!(vendor.name(), "测试供应商");
        assert!(vendor.is_active());
    }

    #[test]
    fn test_empty_name() {
        let result = Vendor::new("tenant-1", "V001", "", "admin");
        assert!(matches!(result, Err(VendorError::EmptyName)));
    }

    #[test]
    fn test_set_address() {
        let mut vendor = Vendor::new("tenant-1", "V001", "测试供应商", "admin").unwrap();

        let mut address = Address::new();
        address.city = Some("北京".to_string());
        address.country = Some("CN".to_string());

        vendor.set_address(address, "admin");
        assert_eq!(vendor.address().city, Some("北京".to_string()));
    }

    #[test]
    fn test_deactivate() {
        let mut vendor = Vendor::new("tenant-1", "V001", "测试供应商", "admin").unwrap();

        assert!(vendor.is_active());
        vendor.deactivate("admin");
        assert!(!vendor.is_active());
        assert!(matches!(vendor.ensure_active(), Err(VendorError::Inactive)));
    }
}
