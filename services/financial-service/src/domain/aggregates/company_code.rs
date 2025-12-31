//! 公司代码聚合根
//!
//! 公司代码代表一个独立的法人实体。

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::{AccountId, CompanyCode as CompanyCodeValue};

/// 公司代码错误
#[derive(Error, Debug)]
pub enum CompanyCodeError {
    /// 公司代码值无效
    #[error("公司代码值无效: {0}")]
    InvalidCode(String),
    /// 公司名称为空
    #[error("公司名称不能为空")]
    EmptyName,
    /// 本位币为空
    #[error("本位币不能为空")]
    EmptyCurrency,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 公司代码聚合根
///
/// 表示一个独立的法人实体，是财务会计的基本组织单位。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyCode {
    /// 公司代码 ID
    id: AccountId,
    /// 租户 ID
    tenant_id: String,
    /// 公司代码
    code: CompanyCodeValue,
    /// 公司名称
    name: String,
    /// 国家代码
    country: String,
    /// 本位币
    currency: String,
    /// 语言代码
    language: String,
    /// 会计年度变式代码
    fiscal_year_variant: Option<String>,
    /// 科目表代码
    chart_of_accounts_code: Option<String>,

    // 地址信息
    /// 街道地址
    street: Option<String>,
    /// 城市
    city: Option<String>,
    /// 邮政编码
    postal_code: Option<String>,
    /// 州/省
    region: Option<String>,

    // 控制参数
    /// 字段状态变式
    field_status_variant: Option<String>,
    /// 过账期间变式
    posting_period_variant: Option<String>,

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

impl CompanyCode {
    /// 创建新的公司代码
    pub fn new(
        tenant_id: impl Into<String>,
        code: CompanyCodeValue,
        name: impl Into<String>,
        country: impl Into<String>,
        currency: impl Into<String>,
        language: impl Into<String>,
        created_by: impl Into<String>,
    ) -> Result<Self, CompanyCodeError> {
        let name = name.into();
        let currency = currency.into();

        if name.trim().is_empty() {
            return Err(CompanyCodeError::EmptyName);
        }

        if currency.trim().is_empty() {
            return Err(CompanyCodeError::EmptyCurrency);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: AccountId::new(),
            tenant_id: tenant_id.into(),
            code,
            name,
            country: country.into(),
            currency: currency.to_uppercase(),
            language: language.into(),
            fiscal_year_variant: None,
            chart_of_accounts_code: None,
            street: None,
            city: None,
            postal_code: None,
            region: None,
            field_status_variant: None,
            posting_period_variant: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建公司代码（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: AccountId,
        tenant_id: String,
        code: CompanyCodeValue,
        name: String,
        country: String,
        currency: String,
        language: String,
        fiscal_year_variant: Option<String>,
        chart_of_accounts_code: Option<String>,
        street: Option<String>,
        city: Option<String>,
        postal_code: Option<String>,
        region: Option<String>,
        field_status_variant: Option<String>,
        posting_period_variant: Option<String>,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            code,
            name,
            country,
            currency,
            language,
            fiscal_year_variant,
            chart_of_accounts_code,
            street,
            city,
            postal_code,
            region,
            field_status_variant,
            posting_period_variant,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 设置地址信息
    pub fn set_address(
        &mut self,
        street: Option<String>,
        city: Option<String>,
        postal_code: Option<String>,
        region: Option<String>,
        updated_by: impl Into<String>,
    ) {
        self.street = street;
        self.city = city;
        self.postal_code = postal_code;
        self.region = region;
        self.mark_updated(updated_by);
    }

    /// 分配科目表
    pub fn assign_chart_of_accounts(&mut self, chart_code: impl Into<String>, updated_by: impl Into<String>) {
        self.chart_of_accounts_code = Some(chart_code.into());
        self.mark_updated(updated_by);
    }

    /// 分配会计年度变式
    pub fn assign_fiscal_year_variant(&mut self, variant_code: impl Into<String>, updated_by: impl Into<String>) {
        self.fiscal_year_variant = Some(variant_code.into());
        self.mark_updated(updated_by);
    }

    /// 设置字段状态变式
    pub fn set_field_status_variant(&mut self, variant_code: impl Into<String>, updated_by: impl Into<String>) {
        self.field_status_variant = Some(variant_code.into());
        self.mark_updated(updated_by);
    }

    /// 设置过账期间变式
    pub fn set_posting_period_variant(&mut self, variant_code: impl Into<String>, updated_by: impl Into<String>) {
        self.posting_period_variant = Some(variant_code.into());
        self.mark_updated(updated_by);
    }

    /// 更新名称
    pub fn update_name(&mut self, name: impl Into<String>, updated_by: impl Into<String>) -> Result<(), CompanyCodeError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CompanyCodeError::EmptyName);
        }
        self.name = name;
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
    pub fn check_version(&self, expected_version: i64) -> Result<(), CompanyCodeError> {
        if self.version != expected_version {
            return Err(CompanyCodeError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> AccountId {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn code(&self) -> &CompanyCodeValue {
        &self.code
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn country(&self) -> &str {
        &self.country
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn fiscal_year_variant(&self) -> Option<&str> {
        self.fiscal_year_variant.as_deref()
    }

    pub fn chart_of_accounts_code(&self) -> Option<&str> {
        self.chart_of_accounts_code.as_deref()
    }

    pub fn version(&self) -> i64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_company_code() {
        let code = CompanyCodeValue::new("1000").unwrap();
        let company = CompanyCode::new("tenant-1", code, "测试公司", "CN", "CNY", "zh", "admin").unwrap();

        assert_eq!(company.name(), "测试公司");
        assert_eq!(company.country(), "CN");
        assert_eq!(company.currency(), "CNY");
        assert_eq!(company.version(), 1);
    }

    #[test]
    fn test_set_address() {
        let code = CompanyCodeValue::new("1000").unwrap();
        let mut company = CompanyCode::new("tenant-1", code, "测试公司", "CN", "CNY", "zh", "admin").unwrap();

        company.set_address(
            Some("中关村大街1号".to_string()),
            Some("北京市".to_string()),
            Some("100000".to_string()),
            Some("北京".to_string()),
            "admin",
        );

        assert_eq!(company.city, Some("北京市".to_string()));
        assert_eq!(company.version(), 2);
    }

    #[test]
    fn test_assign_chart_of_accounts() {
        let code = CompanyCodeValue::new("1000").unwrap();
        let mut company = CompanyCode::new("tenant-1", code, "测试公司", "CN", "CNY", "zh", "admin").unwrap();

        company.assign_chart_of_accounts("INT", "admin");
        assert_eq!(company.chart_of_accounts_code(), Some("INT"));
        assert_eq!(company.version(), 2);
    }
}
