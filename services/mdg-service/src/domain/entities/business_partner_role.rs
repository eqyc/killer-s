//! 业务伙伴角色实体
//!
//! 一个业务伙伴可以同时拥有多种角色（客户、供应商、员工等）。
//! 每种角色可以有其特定的业务数据和有效期。

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 角色类型枚举
///
/// 定义业务伙伴可以拥有的角色类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoleType {
    /// 客户 - 购买产品或服务的业务伙伴
    Customer,
    /// 供应商 - 提供产品或服务的业务伙伴
    Vendor,
    /// 员工 - 组织内部的工作人员
    Employee,
    /// 联系人 - 其他业务伙伴的联系人
    ContactPerson,
    /// 潜在客户 - 潜在的业务机会
    Prospect,
}

impl std::fmt::Display for RoleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RoleType::Customer => write!(f, "客户"),
            RoleType::Vendor => write!(f, "供应商"),
            RoleType::Employee => write!(f, "员工"),
            RoleType::ContactPerson => write!(f, "联系人"),
            RoleType::Prospect => write!(f, "潜在客户"),
        }
    }
}

/// 客户角色特定数据
///
/// 包含销售相关的客户信息
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerRoleData {
    /// 客户分组
    pub customer_group: Option<String>,
    /// 销售组织
    pub sales_organization: Option<String>,
    /// 分销渠道
    pub distribution_channel: Option<String>,
    /// 产品组
    pub division: Option<String>,
    /// 付款条件
    pub payment_terms: Option<String>,
    /// 价格表
    pub price_list: Option<String>,
    /// 信用额度
    pub credit_limit: Option<CreditLimit>,
}

/// 信用额度
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditLimit {
    /// 金额
    pub amount: Decimal,
    /// 货币代码
    pub currency_code: String,
}

impl CustomerRoleData {
    /// 创建新的客户角色数据
    pub fn new() -> Self {
        Self {
            customer_group: None,
            sales_organization: None,
            distribution_channel: None,
            division: None,
            payment_terms: None,
            price_list: None,
            credit_limit: None,
        }
    }

    /// 设置销售组织
    pub fn with_sales_org(mut self, org: impl Into<String>) -> Self {
        self.sales_organization = Some(org.into());
        self
    }

    /// 设置信用额度
    pub fn with_credit_limit(mut self, amount: Decimal, currency: impl Into<String>) -> Self {
        self.credit_limit = Some(CreditLimit {
            amount,
            currency_code: currency.into(),
        });
        self
    }
}

impl Default for CustomerRoleData {
    fn default() -> Self {
        Self::new()
    }
}

/// 供应商角色特定数据
///
/// 包含采购相关的供应商信息
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendorRoleData {
    /// 供应商分组
    pub vendor_group: Option<String>,
    /// 采购组织
    pub purchasing_organization: Option<String>,
    /// 付款条件
    pub payment_terms: Option<String>,
    /// 货币代码
    pub currency_code: Option<String>,
    /// 是否为一次性供应商
    pub is_one_time_vendor: bool,
}

impl VendorRoleData {
    /// 创建新的供应商角色数据
    pub fn new() -> Self {
        Self {
            vendor_group: None,
            purchasing_organization: None,
            payment_terms: None,
            currency_code: None,
            is_one_time_vendor: false,
        }
    }

    /// 创建一次性供应商
    pub fn one_time() -> Self {
        Self {
            is_one_time_vendor: true,
            ..Self::new()
        }
    }
}

impl Default for VendorRoleData {
    fn default() -> Self {
        Self::new()
    }
}

/// 员工角色特定数据
///
/// 包含人力资源相关的员工信息
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmployeeRoleData {
    /// 员工编号
    pub employee_id: Option<String>,
    /// 部门
    pub department: Option<String>,
    /// 职位
    pub position: Option<String>,
    /// 入职日期
    pub hire_date: Option<NaiveDateTime>,
}

impl EmployeeRoleData {
    /// 创建新的员工角色数据
    pub fn new() -> Self {
        Self {
            employee_id: None,
            department: None,
            position: None,
            hire_date: None,
        }
    }

    /// 设置员工编号
    pub fn with_employee_id(mut self, id: impl Into<String>) -> Self {
        self.employee_id = Some(id.into());
        self
    }

    /// 设置部门
    pub fn with_department(mut self, dept: impl Into<String>) -> Self {
        self.department = Some(dept.into());
        self
    }
}

impl Default for EmployeeRoleData {
    fn default() -> Self {
        Self::new()
    }
}

/// 角色特定数据联合类型
///
/// 使用标签联合体存储不同角色类型的特定数据
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RoleData {
    /// 客户角色数据
    Customer(CustomerRoleData),
    /// 供应商角色数据
    Vendor(VendorRoleData),
    /// 员工角色数据
    Employee(EmployeeRoleData),
    /// 联系人角色（无额外数据）
    ContactPerson,
    /// 潜在客户角色（无额外数据）
    Prospect,
}

/// 业务伙伴角色实体
///
/// 表示业务伙伴的一个角色，包含角色类型、特定数据和有效期。
/// 一个业务伙伴可以同时拥有多个角色。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusinessPartnerRole {
    /// 角色唯一标识符
    id: Uuid,
    /// 角色类型
    role_type: RoleType,
    /// 角色特定数据
    role_data: RoleData,
    /// 生效开始日期
    valid_from: Option<NaiveDateTime>,
    /// 生效结束日期
    valid_to: Option<NaiveDateTime>,
    /// 是否激活
    is_active: bool,
}

impl BusinessPartnerRole {
    /// 创建客户角色
    pub fn customer(data: CustomerRoleData) -> Self {
        Self {
            id: Uuid::new_v4(),
            role_type: RoleType::Customer,
            role_data: RoleData::Customer(data),
            valid_from: None,
            valid_to: None,
            is_active: true,
        }
    }

    /// 创建供应商角色
    pub fn vendor(data: VendorRoleData) -> Self {
        Self {
            id: Uuid::new_v4(),
            role_type: RoleType::Vendor,
            role_data: RoleData::Vendor(data),
            valid_from: None,
            valid_to: None,
            is_active: true,
        }
    }

    /// 创建员工角色
    pub fn employee(data: EmployeeRoleData) -> Self {
        Self {
            id: Uuid::new_v4(),
            role_type: RoleType::Employee,
            role_data: RoleData::Employee(data),
            valid_from: None,
            valid_to: None,
            is_active: true,
        }
    }

    /// 创建联系人角色
    pub fn contact_person() -> Self {
        Self {
            id: Uuid::new_v4(),
            role_type: RoleType::ContactPerson,
            role_data: RoleData::ContactPerson,
            valid_from: None,
            valid_to: None,
            is_active: true,
        }
    }

    /// 创建潜在客户角色
    pub fn prospect() -> Self {
        Self {
            id: Uuid::new_v4(),
            role_type: RoleType::Prospect,
            role_data: RoleData::Prospect,
            valid_from: None,
            valid_to: None,
            is_active: true,
        }
    }

    // ========== 访问器方法 ==========

    /// 获取角色ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// 获取角色类型
    pub fn role_type(&self) -> RoleType {
        self.role_type
    }

    /// 获取角色数据
    pub fn role_data(&self) -> &RoleData {
        &self.role_data
    }

    /// 获取生效开始日期
    pub fn valid_from(&self) -> Option<NaiveDateTime> {
        self.valid_from
    }

    /// 获取生效结束日期
    pub fn valid_to(&self) -> Option<NaiveDateTime> {
        self.valid_to
    }

    /// 是否激活
    pub fn is_active(&self) -> bool {
        self.is_active
    }

    // ========== 变更方法 ==========

    /// 停用角色
    pub fn deactivate(&mut self) {
        self.is_active = false;
    }

    /// 激活角色
    pub fn activate(&mut self) {
        self.is_active = true;
    }

    /// 设置有效期
    pub fn set_validity(&mut self, from: Option<NaiveDateTime>, to: Option<NaiveDateTime>) {
        self.valid_from = from;
        self.valid_to = to;
    }

    /// 检查角色在指定日期是否有效
    ///
    /// # 参数
    /// * `date` - 要检查的日期
    ///
    /// # 返回
    /// 如果角色在该日期有效且处于激活状态，返回 `true`
    pub fn is_valid_at(&self, date: NaiveDateTime) -> bool {
        if !self.is_active {
            return false;
        }
        let after_start = self.valid_from.map_or(true, |from| date >= from);
        let before_end = self.valid_to.map_or(true, |to| date <= to);
        after_start && before_end
    }

    /// 获取客户数据（如果是客户角色）
    pub fn as_customer(&self) -> Option<&CustomerRoleData> {
        match &self.role_data {
            RoleData::Customer(data) => Some(data),
            _ => None,
        }
    }

    /// 获取供应商数据（如果是供应商角色）
    pub fn as_vendor(&self) -> Option<&VendorRoleData> {
        match &self.role_data {
            RoleData::Vendor(data) => Some(data),
            _ => None,
        }
    }

    /// 获取员工数据（如果是员工角色）
    pub fn as_employee(&self) -> Option<&EmployeeRoleData> {
        match &self.role_data {
            RoleData::Employee(data) => Some(data),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_customer_role() {
        let role = BusinessPartnerRole::customer(CustomerRoleData::new());
        assert_eq!(role.role_type(), RoleType::Customer);
        assert!(role.is_active());
    }

    #[test]
    fn test_create_vendor_role() {
        let role = BusinessPartnerRole::vendor(VendorRoleData::one_time());
        assert_eq!(role.role_type(), RoleType::Vendor);
        assert!(role.as_vendor().unwrap().is_one_time_vendor);
    }

    #[test]
    fn test_deactivate_role() {
        let mut role = BusinessPartnerRole::prospect();
        assert!(role.is_active());
        role.deactivate();
        assert!(!role.is_active());
    }
}
