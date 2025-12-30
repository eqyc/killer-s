//! 业务伙伴聚合根
//!
//! 业务伙伴主数据管理的核心聚合。
//! 封装了业务伙伴管理的所有业务规则和不变式。
//!
//! # 主要功能
//! - 创建和管理组织/个人类型的业务伙伴
//! - 管理业务伙伴角色（客户、供应商、员工等）
//! - 管理地址、联系方式、银行账户、税务信息
//! - 状态生命周期管理（活跃、冻结、归档）
//! - 乐观锁版本控制
//! - 领域事件发布

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::entities::{
    BusinessPartnerRole, CustomerRoleData, EmployeeRoleData, RoleType, VendorRoleData,
};
use crate::domain::events::*;
use crate::domain::value_objects::{
    Address, AddressType, BankAccount, BpNumber, BusinessPartnerId, ContactInfo, TaxInfo,
};

/// 业务伙伴类别
///
/// 区分业务伙伴是组织还是个人
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BusinessPartnerCategory {
    /// 组织（公司、机构等）
    Organization,
    /// 个人（自然人）
    Person,
}

/// 业务伙伴状态
///
/// 表示业务伙伴的生命周期状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BusinessPartnerStatus {
    /// 活跃 - 可正常使用
    Active,
    /// 冻结 - 暂时禁止操作
    Blocked,
    /// 归档 - 软删除，不可恢复
    Archived,
}

impl Default for BusinessPartnerStatus {
    fn default() -> Self {
        Self::Active
    }
}

/// 组织特定数据
///
/// 仅适用于组织类型的业务伙伴
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganizationData {
    /// 法定名称
    pub legal_name: String,
    /// 商业名称/DBA
    pub trading_name: Option<String>,
    /// 法律形式（如：有限公司、股份公司）
    pub legal_form: Option<String>,
    /// 工商注册号
    pub registration_number: Option<String>,
    /// 成立日期
    pub founded_date: Option<NaiveDateTime>,
}

impl OrganizationData {
    /// 创建新的组织数据
    ///
    /// # 参数
    /// * `legal_name` - 法定名称（必填）
    pub fn new(legal_name: impl Into<String>) -> Self {
        Self {
            legal_name: legal_name.into(),
            trading_name: None,
            legal_form: None,
            registration_number: None,
            founded_date: None,
        }
    }

    /// 设置商业名称
    pub fn with_trading_name(mut self, name: impl Into<String>) -> Self {
        self.trading_name = Some(name.into());
        self
    }

    /// 设置法律形式
    pub fn with_legal_form(mut self, form: impl Into<String>) -> Self {
        self.legal_form = Some(form.into());
        self
    }

    /// 设置工商注册号
    pub fn with_registration_number(mut self, number: impl Into<String>) -> Self {
        self.registration_number = Some(number.into());
        self
    }

    /// 获取显示名称
    ///
    /// 优先返回商业名称，否则返回法定名称
    pub fn display_name(&self) -> &str {
        self.trading_name.as_deref().unwrap_or(&self.legal_name)
    }
}

/// 个人特定数据
///
/// 仅适用于个人类型的业务伙伴
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonData {
    /// 称谓（先生、女士等）
    pub title: Option<String>,
    /// 名
    pub first_name: String,
    /// 中间名
    pub middle_name: Option<String>,
    /// 姓
    pub last_name: String,
    /// 出生日期
    pub birth_date: Option<NaiveDateTime>,
    /// 国籍
    pub nationality: Option<String>,
    /// 性别
    pub gender: Option<Gender>,
}

/// 性别枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Gender {
    /// 男性
    Male,
    /// 女性
    Female,
    /// 其他
    Other,
}

impl PersonData {
    /// 创建新的个人数据
    ///
    /// # 参数
    /// * `first_name` - 名（必填）
    /// * `last_name` - 姓（必填）
    pub fn new(first_name: impl Into<String>, last_name: impl Into<String>) -> Self {
        Self {
            title: None,
            first_name: first_name.into(),
            middle_name: None,
            last_name: last_name.into(),
            birth_date: None,
            nationality: None,
            gender: None,
        }
    }

    /// 设置称谓
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// 设置中间名
    pub fn with_middle_name(mut self, name: impl Into<String>) -> Self {
        self.middle_name = Some(name.into());
        self
    }

    /// 设置出生日期
    pub fn with_birth_date(mut self, date: NaiveDateTime) -> Self {
        self.birth_date = Some(date);
        self
    }

    /// 设置国籍
    pub fn with_nationality(mut self, nationality: impl Into<String>) -> Self {
        self.nationality = Some(nationality.into());
        self
    }

    /// 设置性别
    pub fn with_gender(mut self, gender: Gender) -> Self {
        self.gender = Some(gender);
        self
    }

    /// 获取完整姓名
    ///
    /// 格式：[称谓] 名 [中间名] 姓
    pub fn full_name(&self) -> String {
        let mut parts = vec![];
        if let Some(ref title) = self.title {
            parts.push(title.as_str());
        }
        parts.push(&self.first_name);
        if let Some(ref middle) = self.middle_name {
            parts.push(middle.as_str());
        }
        parts.push(&self.last_name);
        parts.join(" ")
    }
}

/// 业务伙伴聚合错误
#[derive(Error, Debug)]
pub enum BusinessPartnerError {
    #[error("业务伙伴已冻结，无法修改")]
    Blocked,
    #[error("业务伙伴已归档，无法修改")]
    Archived,
    #[error("无效的状态转换：从 {from:?} 到 {to:?}")]
    InvalidStatusTransition {
        from: BusinessPartnerStatus,
        to: BusinessPartnerStatus,
    },
    #[error("角色 {0} 已存在")]
    RoleAlreadyExists(RoleType),
    #[error("未找到角色: {0}")]
    RoleNotFound(String),
    #[error("未找到地址: {0}")]
    AddressNotFound(String),
    #[error("未找到银行账户: {0}")]
    BankAccountNotFound(String),
    #[error("无法归档：业务伙伴存在活跃角色")]
    HasActiveRoles,
    #[error("版本冲突：期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    #[error("组织类别需要组织数据")]
    OrganizationDataRequired,
    #[error("个人类别需要个人数据")]
    PersonDataRequired,
}

/// 业务伙伴聚合根
///
/// 这是 MDG 服务的核心聚合，管理业务伙伴的完整生命周期。
///
/// # 不变式
/// - 组织类型必须有组织数据
/// - 个人类型必须有个人数据
/// - 冻结/归档状态的业务伙伴不可修改
/// - 存在活跃角色时不可归档
/// - 同一角色类型不能重复添加
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessPartner {
    // ========== 标识 ==========
    /// 业务伙伴唯一标识符
    id: BusinessPartnerId,
    /// 人类可读的业务伙伴编号
    bp_number: BpNumber,
    /// 租户标识符
    tenant_id: String,

    // ========== 类别特定数据 ==========
    /// 业务伙伴类别
    category: BusinessPartnerCategory,
    /// 组织数据（仅组织类型）
    organization: Option<OrganizationData>,
    /// 个人数据（仅个人类型）
    person: Option<PersonData>,

    // ========== 状态 ==========
    /// 当前状态
    status: BusinessPartnerStatus,

    // ========== 角色 ==========
    /// 业务伙伴角色列表
    roles: Vec<BusinessPartnerRole>,

    // ========== 联系信息 ==========
    /// 地址列表
    addresses: Vec<Address>,
    /// 联系方式列表
    contacts: Vec<ContactInfo>,
    /// 银行账户列表
    bank_accounts: Vec<BankAccount>,
    /// 税务信息列表
    tax_info: Vec<TaxInfo>,

    // ========== 行业分类 ==========
    /// 行业代码
    industry_code: Option<String>,
    /// 行业描述
    industry_description: Option<String>,

    // ========== 审计 ==========
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 最后更新时间
    updated_at: NaiveDateTime,
    /// 最后更新人
    updated_by: String,

    // ========== 版本控制 ==========
    /// 乐观锁版本号
    version: i64,

    // ========== 领域事件 ==========
    /// 未提交的领域事件
    #[serde(skip)]
    uncommitted_events: Vec<BusinessPartnerEvent>,
}

impl BusinessPartner {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的组织类型业务伙伴
    ///
    /// # 参数
    /// * `bp_number` - 业务伙伴编号
    /// * `tenant_id` - 租户标识符
    /// * `organization` - 组织数据
    /// * `created_by` - 创建人
    pub fn new_organization(
        bp_number: BpNumber,
        tenant_id: impl Into<String>,
        organization: OrganizationData,
        created_by: impl Into<String>,
    ) -> Self {
        let now = Utc::now().naive_utc();
        let id = BusinessPartnerId::new();
        let tenant_id = tenant_id.into();
        let created_by = created_by.into();

        let mut bp = Self {
            id,
            bp_number: bp_number.clone(),
            tenant_id: tenant_id.clone(),
            category: BusinessPartnerCategory::Organization,
            organization: Some(organization.clone()),
            person: None,
            status: BusinessPartnerStatus::Active,
            roles: vec![],
            addresses: vec![],
            contacts: vec![],
            bank_accounts: vec![],
            tax_info: vec![],
            industry_code: None,
            industry_description: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by.clone(),
            version: 1,
            uncommitted_events: vec![],
        };

        // 发布创建事件
        bp.uncommitted_events.push(BusinessPartnerEvent::Created(
            BusinessPartnerCreatedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id,
                business_partner_id: id,
                bp_number,
                category: BusinessPartnerCategory::Organization,
                name: organization.display_name().to_string(),
            },
        ));

        bp
    }

    /// 创建新的个人类型业务伙伴
    ///
    /// # 参数
    /// * `bp_number` - 业务伙伴编号
    /// * `tenant_id` - 租户标识符
    /// * `person` - 个人数据
    /// * `created_by` - 创建人
    pub fn new_person(
        bp_number: BpNumber,
        tenant_id: impl Into<String>,
        person: PersonData,
        created_by: impl Into<String>,
    ) -> Self {
        let now = Utc::now().naive_utc();
        let id = BusinessPartnerId::new();
        let tenant_id = tenant_id.into();
        let created_by = created_by.into();

        let mut bp = Self {
            id,
            bp_number: bp_number.clone(),
            tenant_id: tenant_id.clone(),
            category: BusinessPartnerCategory::Person,
            organization: None,
            person: Some(person.clone()),
            status: BusinessPartnerStatus::Active,
            roles: vec![],
            addresses: vec![],
            contacts: vec![],
            bank_accounts: vec![],
            tax_info: vec![],
            industry_code: None,
            industry_description: None,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by.clone(),
            version: 1,
            uncommitted_events: vec![],
        };

        // 发布创建事件
        bp.uncommitted_events.push(BusinessPartnerEvent::Created(
            BusinessPartnerCreatedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id,
                business_partner_id: id,
                bp_number,
                category: BusinessPartnerCategory::Person,
                name: person.full_name(),
            },
        ));

        bp
    }

    // =========================================================================
    // 访问器方法
    // =========================================================================

    /// 获取业务伙伴ID
    pub fn id(&self) -> BusinessPartnerId {
        self.id
    }

    /// 获取业务伙伴编号
    pub fn bp_number(&self) -> &BpNumber {
        &self.bp_number
    }

    /// 获取租户ID
    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    /// 获取业务伙伴类别
    pub fn category(&self) -> BusinessPartnerCategory {
        self.category
    }

    /// 获取当前状态
    pub fn status(&self) -> BusinessPartnerStatus {
        self.status
    }

    /// 获取组织数据
    pub fn organization(&self) -> Option<&OrganizationData> {
        self.organization.as_ref()
    }

    /// 获取个人数据
    pub fn person(&self) -> Option<&PersonData> {
        self.person.as_ref()
    }

    /// 获取角色列表
    pub fn roles(&self) -> &[BusinessPartnerRole] {
        &self.roles
    }

    /// 获取地址列表
    pub fn addresses(&self) -> &[Address] {
        &self.addresses
    }

    /// 获取联系方式列表
    pub fn contacts(&self) -> &[ContactInfo] {
        &self.contacts
    }

    /// 获取银行账户列表
    pub fn bank_accounts(&self) -> &[BankAccount] {
        &self.bank_accounts
    }

    /// 获取税务信息列表
    pub fn tax_info(&self) -> &[TaxInfo] {
        &self.tax_info
    }

    /// 获取行业代码
    pub fn industry_code(&self) -> Option<&str> {
        self.industry_code.as_deref()
    }

    /// 获取行业描述
    pub fn industry_description(&self) -> Option<&str> {
        self.industry_description.as_deref()
    }

    /// 获取版本号
    pub fn version(&self) -> i64 {
        self.version
    }

    /// 获取创建时间
    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    /// 获取最后更新时间
    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    /// 获取显示名称
    ///
    /// 根据类别返回组织名称或个人姓名
    pub fn display_name(&self) -> String {
        match self.category {
            BusinessPartnerCategory::Organization => self
                .organization
                .as_ref()
                .map(|o| o.display_name().to_string())
                .unwrap_or_default(),
            BusinessPartnerCategory::Person => {
                self.person.as_ref().map(|p| p.full_name()).unwrap_or_default()
            }
        }
    }

    /// 获取并清空未提交的领域事件
    pub fn take_uncommitted_events(&mut self) -> Vec<BusinessPartnerEvent> {
        std::mem::take(&mut self.uncommitted_events)
    }

    // =========================================================================
    // 重建 (Reconstitution)
    // =========================================================================

    /// 从持久化存储重建聚合根
    ///
    /// # 警告
    /// 仅限仓储层使用，不要在业务逻辑中调用
    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: BusinessPartnerId,
        bp_number: BpNumber,
        tenant_id: String,
        category: BusinessPartnerCategory,
        status: BusinessPartnerStatus,
        organization: Option<OrganizationData>,
        person: Option<PersonData>,
        industry_code: Option<String>,
        industry_description: Option<String>,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            bp_number,
            tenant_id,
            category,
            status,
            organization,
            person,
            roles: vec![], // 角色需单独加载
            addresses: vec![],
            contacts: vec![],
            bank_accounts: vec![],
            tax_info: vec![],
            industry_code,
            industry_description,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
            uncommitted_events: vec![],
        }
    }

    /// 加载角色（重建用）
    pub fn load_roles(&mut self, roles: Vec<BusinessPartnerRole>) {
        self.roles = roles;
    }

    /// 加载地址（重建用）
    pub fn load_addresses(&mut self, addresses: Vec<Address>) {
        self.addresses = addresses;
    }

    /// 加载联系方式（重建用）
    pub fn load_contacts(&mut self, contacts: Vec<ContactInfo>) {
        self.contacts = contacts;
    }

    /// 加载银行账户（重建用）
    pub fn load_bank_accounts(&mut self, bank_accounts: Vec<BankAccount>) {
        self.bank_accounts = bank_accounts;
    }

    /// 加载税务信息（重建用）
    pub fn load_tax_info(&mut self, tax_info: Vec<TaxInfo>) {
        self.tax_info = tax_info;
    }

    // =========================================================================
    // 状态管理
    // =========================================================================

    /// 确保业务伙伴可修改
    fn ensure_modifiable(&self) -> Result<(), BusinessPartnerError> {
        match self.status {
            BusinessPartnerStatus::Blocked => Err(BusinessPartnerError::Blocked),
            BusinessPartnerStatus::Archived => Err(BusinessPartnerError::Archived),
            BusinessPartnerStatus::Active => Ok(()),
        }
    }

    /// 变更业务伙伴状态
    ///
    /// # 参数
    /// * `new_status` - 新状态
    /// * `reason` - 变更原因
    /// * `changed_by` - 操作人
    ///
    /// # 业务规则
    /// - 归档后不可恢复
    /// - 存在活跃角色时不可归档
    pub fn change_status(
        &mut self,
        new_status: BusinessPartnerStatus,
        reason: impl Into<String>,
        changed_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        let old_status = self.status;

        // 验证状态转换
        match (old_status, new_status) {
            (s, n) if s == n => return Ok(()), // 无变化
            (BusinessPartnerStatus::Archived, _) => {
                return Err(BusinessPartnerError::InvalidStatusTransition {
                    from: old_status,
                    to: new_status,
                });
            }
            (_, BusinessPartnerStatus::Archived) => {
                // 只有没有活跃角色时才能归档
                if self.roles.iter().any(|r| r.is_active()) {
                    return Err(BusinessPartnerError::HasActiveRoles);
                }
            }
            _ => {}
        }

        let now = Utc::now().naive_utc();
        let changed_by = changed_by.into();
        let reason = reason.into();

        self.status = new_status;
        self.updated_at = now;
        self.updated_by = changed_by.clone();
        self.version += 1;

        // 发布状态变更事件
        self.uncommitted_events
            .push(BusinessPartnerEvent::StatusChanged(
                BusinessPartnerStatusChangedEvent {
                    event_id: Uuid::new_v4(),
                    occurred_at: now,
                    tenant_id: self.tenant_id.clone(),
                    business_partner_id: self.id,
                    old_status,
                    new_status,
                    reason,
                    changed_by,
                },
            ));

        Ok(())
    }

    // =========================================================================
    // 角色管理
    // =========================================================================

    /// 检查是否拥有指定类型的活跃角色
    pub fn has_role(&self, role_type: RoleType) -> bool {
        self.roles.iter().any(|r| r.role_type() == role_type && r.is_active())
    }

    /// 添加客户角色
    ///
    /// # 参数
    /// * `data` - 客户角色数据
    /// * `added_by` - 操作人
    ///
    /// # 业务规则
    /// - 业务伙伴必须处于活跃状态
    /// - 不能重复添加同类型角色
    pub fn add_customer_role(
        &mut self,
        data: CustomerRoleData,
        added_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        if self.has_role(RoleType::Customer) {
            return Err(BusinessPartnerError::RoleAlreadyExists(RoleType::Customer));
        }

        let role = BusinessPartnerRole::customer(data);
        let now = Utc::now().naive_utc();

        self.uncommitted_events.push(BusinessPartnerEvent::RoleAdded(
            BusinessPartnerRoleAddedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                business_partner_id: self.id,
                role_id: role.id(),
                role_type: RoleType::Customer,
            },
        ));

        self.roles.push(role);
        self.updated_at = now;
        self.updated_by = added_by.into();
        self.version += 1;

        Ok(())
    }

    /// 添加供应商角色
    pub fn add_vendor_role(
        &mut self,
        data: VendorRoleData,
        added_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        if self.has_role(RoleType::Vendor) {
            return Err(BusinessPartnerError::RoleAlreadyExists(RoleType::Vendor));
        }

        let role = BusinessPartnerRole::vendor(data);
        let now = Utc::now().naive_utc();

        self.uncommitted_events.push(BusinessPartnerEvent::RoleAdded(
            BusinessPartnerRoleAddedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                business_partner_id: self.id,
                role_id: role.id(),
                role_type: RoleType::Vendor,
            },
        ));

        self.roles.push(role);
        self.updated_at = now;
        self.updated_by = added_by.into();
        self.version += 1;

        Ok(())
    }

    /// 添加员工角色
    pub fn add_employee_role(
        &mut self,
        data: EmployeeRoleData,
        added_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        if self.has_role(RoleType::Employee) {
            return Err(BusinessPartnerError::RoleAlreadyExists(RoleType::Employee));
        }

        let role = BusinessPartnerRole::employee(data);
        let now = Utc::now().naive_utc();

        self.uncommitted_events.push(BusinessPartnerEvent::RoleAdded(
            BusinessPartnerRoleAddedEvent {
                event_id: Uuid::new_v4(),
                occurred_at: now,
                tenant_id: self.tenant_id.clone(),
                business_partner_id: self.id,
                role_id: role.id(),
                role_type: RoleType::Employee,
            },
        ));

        self.roles.push(role);
        self.updated_at = now;
        self.updated_by = added_by.into();
        self.version += 1;

        Ok(())
    }

    /// 移除角色
    ///
    /// # 参数
    /// * `role_id` - 角色ID
    /// * `removed_by` - 操作人
    pub fn remove_role(
        &mut self,
        role_id: Uuid,
        removed_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        let role_idx = self
            .roles
            .iter()
            .position(|r| r.id() == role_id)
            .ok_or_else(|| BusinessPartnerError::RoleNotFound(role_id.to_string()))?;

        let role = self.roles.remove(role_idx);
        let now = Utc::now().naive_utc();

        self.uncommitted_events
            .push(BusinessPartnerEvent::RoleRemoved(
                BusinessPartnerRoleRemovedEvent {
                    event_id: Uuid::new_v4(),
                    occurred_at: now,
                    tenant_id: self.tenant_id.clone(),
                    business_partner_id: self.id,
                    role_id,
                    role_type: role.role_type(),
                },
            ));

        self.updated_at = now;
        self.updated_by = removed_by.into();
        self.version += 1;

        Ok(())
    }

    // =========================================================================
    // 地址管理
    // =========================================================================

    /// 添加地址
    pub fn add_address(
        &mut self,
        address: Address,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        // 如果设为默认，需要取消同类型的其他默认地址
        if address.is_default() {
            for addr in &mut self.addresses {
                if addr.address_type() == address.address_type() {
                    // 值对象不可变，此处仅添加新地址
                }
            }
        }

        self.addresses.push(address);
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    /// 移除地址
    pub fn remove_address(
        &mut self,
        address_id: Uuid,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        let idx = self
            .addresses
            .iter()
            .position(|a| a.id() == address_id)
            .ok_or_else(|| BusinessPartnerError::AddressNotFound(address_id.to_string()))?;

        self.addresses.remove(idx);
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    /// 获取指定类型的默认地址
    pub fn default_address(&self, address_type: AddressType) -> Option<&Address> {
        self.addresses
            .iter()
            .find(|a| a.address_type() == address_type && a.is_default())
            .or_else(|| {
                self.addresses
                    .iter()
                    .find(|a| a.address_type() == address_type)
            })
    }

    // =========================================================================
    // 联系方式管理
    // =========================================================================

    /// 添加联系方式
    pub fn add_contact(
        &mut self,
        contact: ContactInfo,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        self.contacts.push(contact);
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    /// 获取主要邮箱
    pub fn primary_email(&self) -> Option<&ContactInfo> {
        self.contacts
            .iter()
            .find(|c| c.contact_type() == crate::domain::value_objects::ContactType::Email && c.is_primary())
            .or_else(|| {
                self.contacts
                    .iter()
                    .find(|c| c.contact_type() == crate::domain::value_objects::ContactType::Email)
            })
    }

    // =========================================================================
    // 银行账户管理
    // =========================================================================

    /// 添加银行账户
    pub fn add_bank_account(
        &mut self,
        account: BankAccount,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        self.bank_accounts.push(account);
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    /// 移除银行账户
    pub fn remove_bank_account(
        &mut self,
        account_id: Uuid,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        let idx = self
            .bank_accounts
            .iter()
            .position(|a| a.id() == account_id)
            .ok_or_else(|| BusinessPartnerError::BankAccountNotFound(account_id.to_string()))?;

        self.bank_accounts.remove(idx);
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    /// 获取默认银行账户
    pub fn default_bank_account(&self) -> Option<&BankAccount> {
        self.bank_accounts
            .iter()
            .find(|a| a.is_default())
            .or_else(|| self.bank_accounts.first())
    }

    // =========================================================================
    // 税务信息管理
    // =========================================================================

    /// 添加税务信息
    pub fn add_tax_info(
        &mut self,
        tax: TaxInfo,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        self.tax_info.push(tax);
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    // =========================================================================
    // 行业分类管理
    // =========================================================================

    /// 设置行业分类
    pub fn set_industry(
        &mut self,
        code: impl Into<String>,
        description: Option<String>,
        updated_by: impl Into<String>,
    ) -> Result<(), BusinessPartnerError> {
        self.ensure_modifiable()?;

        self.industry_code = Some(code.into());
        self.industry_description = description;
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;

        Ok(())
    }

    // =========================================================================
    // 版本控制
    // =========================================================================

    /// 检查乐观锁版本
    ///
    /// # 参数
    /// * `expected` - 期望的版本号
    ///
    /// # 错误
    /// 如果版本不匹配，返回 `VersionConflict` 错误
    pub fn check_version(&self, expected: i64) -> Result<(), BusinessPartnerError> {
        if self.version != expected {
            return Err(BusinessPartnerError::VersionConflict {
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

    fn create_test_org() -> BusinessPartner {
        BusinessPartner::new_organization(
            BpNumber::generate("001", 1),
            "tenant-1",
            OrganizationData::new("ACME Corp"),
            "system",
        )
    }

    fn create_test_person() -> BusinessPartner {
        BusinessPartner::new_person(
            BpNumber::generate("001", 2),
            "tenant-1",
            PersonData::new("John", "Doe"),
            "system",
        )
    }

    #[test]
    fn test_create_organization() {
        let bp = create_test_org();
        assert_eq!(bp.category(), BusinessPartnerCategory::Organization);
        assert_eq!(bp.display_name(), "ACME Corp");
        assert_eq!(bp.status(), BusinessPartnerStatus::Active);
        assert_eq!(bp.version(), 1);
    }

    #[test]
    fn test_create_person() {
        let bp = create_test_person();
        assert_eq!(bp.category(), BusinessPartnerCategory::Person);
        assert_eq!(bp.display_name(), "John Doe");
    }

    #[test]
    fn test_add_customer_role() {
        let mut bp = create_test_org();
        bp.add_customer_role(CustomerRoleData::new(), "admin").unwrap();

        assert!(bp.has_role(RoleType::Customer));
        assert_eq!(bp.roles().len(), 1);
        assert_eq!(bp.version(), 2);
    }

    #[test]
    fn test_duplicate_role_rejected() {
        let mut bp = create_test_org();
        bp.add_customer_role(CustomerRoleData::new(), "admin").unwrap();

        let result = bp.add_customer_role(CustomerRoleData::new(), "admin");
        assert!(matches!(result, Err(BusinessPartnerError::RoleAlreadyExists(_))));
    }

    #[test]
    fn test_change_status() {
        let mut bp = create_test_org();
        bp.change_status(BusinessPartnerStatus::Blocked, "Credit issue", "admin")
            .unwrap();

        assert_eq!(bp.status(), BusinessPartnerStatus::Blocked);
    }

    #[test]
    fn test_blocked_bp_cannot_be_modified() {
        let mut bp = create_test_org();
        bp.change_status(BusinessPartnerStatus::Blocked, "Test", "admin")
            .unwrap();

        let result = bp.add_customer_role(CustomerRoleData::new(), "admin");
        assert!(matches!(result, Err(BusinessPartnerError::Blocked)));
    }

    #[test]
    fn test_archive_with_active_roles_rejected() {
        let mut bp = create_test_org();
        bp.add_customer_role(CustomerRoleData::new(), "admin").unwrap();

        let result = bp.change_status(BusinessPartnerStatus::Archived, "Cleanup", "admin");
        assert!(matches!(result, Err(BusinessPartnerError::HasActiveRoles)));
    }

    #[test]
    fn test_uncommitted_events() {
        let mut bp = create_test_org();
        let events = bp.take_uncommitted_events();

        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], BusinessPartnerEvent::Created(_)));
    }
}
