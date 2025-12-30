//! 主数据服务 gRPC 实现
//!
//! 实现业务伙伴管理的 gRPC 服务端点。
//! 负责 Protobuf 消息与领域对象的转换。
//!
//! # 主要职责
//! - 请求验证
//! - Protobuf ↔ Domain 对象转换
//! - 调用应用层服务
//! - 错误处理与 gRPC Status 映射

use std::sync::Arc;

use prost_types::Timestamp;
use tonic::{Request, Response, Status};
use uuid::Uuid;

use api_contracts::generated::killer_mdg_v1::{
    master_data_service_server::MasterDataService,
    // Requests
    CreateBusinessPartnerRequest, CreateBusinessPartnerResponse,
    GetBusinessPartnerRequest, GetBusinessPartnerResponse,
    UpdateBusinessPartnerRequest, UpdateBusinessPartnerResponse,
    ListBusinessPartnersRequest, ListBusinessPartnersResponse,
    SearchBusinessPartnersRequest, SearchBusinessPartnersResponse,
    ChangeBusinessPartnerStatusRequest, ChangeBusinessPartnerStatusResponse,
    AddBusinessPartnerRoleRequest, AddBusinessPartnerRoleResponse,
    RemoveBusinessPartnerRoleRequest, RemoveBusinessPartnerRoleResponse,
    AddBusinessPartnerAddressRequest, AddBusinessPartnerAddressResponse,
    UpdateBusinessPartnerAddressRequest, UpdateBusinessPartnerAddressResponse,
    RemoveBusinessPartnerAddressRequest, RemoveBusinessPartnerAddressResponse,
    AddBusinessPartnerBankAccountRequest, AddBusinessPartnerBankAccountResponse,
    RemoveBusinessPartnerBankAccountRequest, RemoveBusinessPartnerBankAccountResponse,
    // Types
    BusinessPartner as ProtoBusinessPartner,
    BusinessPartnerCategory as ProtoCategory,
    BusinessPartnerStatus as ProtoStatus,
    BusinessPartnerRoleType as ProtoRoleType,
    OrganizationData as ProtoOrganizationData,
    PersonData as ProtoPersonData,
    BusinessPartnerRole as ProtoRole,
    CustomerRoleData as ProtoCustomerRoleData,
    VendorRoleData as ProtoVendorRoleData,
    EmployeeRoleData as ProtoEmployeeRoleData,
    TaxInfo as ProtoTaxInfo,
    BusinessPartnerSearchResult,
    Gender as ProtoGender,
    get_business_partner_request::Identifier,
};
use api_contracts::generated::killer_common_v1::{
    Address as ProtoAddress,
    ContactInfo as ProtoContactInfo,
    BankAccount as ProtoBankAccount,
    AuditInfo as ProtoAuditInfo,
    PageResponse,
};

use crate::domain::aggregates::{
    BusinessPartner, BusinessPartnerCategory, BusinessPartnerStatus,
    OrganizationData, PersonData, Gender,
};
use crate::domain::entities::{RoleType, RoleData, CustomerRoleData, VendorRoleData, EmployeeRoleData};
use crate::domain::repositories::{
    BusinessPartnerRepository, BpNumberGenerator, BusinessPartnerFilter, Pagination, Sort, SortDirection,
};
use crate::domain::value_objects::{
    Address, AddressType, BankAccount, BpNumber, BusinessPartnerId, ContactInfo, ContactType,
};

/// 主数据服务 gRPC 实现
///
/// 实现 `MasterDataService` trait，提供业务伙伴管理的完整 gRPC 接口。
pub struct MasterDataServiceImpl {
    /// 业务伙伴仓储
    repository: Arc<dyn BusinessPartnerRepository>,
    /// BP 编号生成器
    bp_number_generator: Arc<dyn BpNumberGenerator>,
}

impl MasterDataServiceImpl {
    /// 创建服务实例
    ///
    /// # 参数
    /// * `repository` - 业务伙伴仓储
    /// * `bp_number_generator` - BP 编号生成器
    pub fn new(
        repository: Arc<dyn BusinessPartnerRepository>,
        bp_number_generator: Arc<dyn BpNumberGenerator>,
    ) -> Self {
        Self {
            repository,
            bp_number_generator,
        }
    }

    /// 将领域对象转换为 Protobuf 格式
    fn to_proto(&self, bp: &BusinessPartner) -> ProtoBusinessPartner {
        let category = match bp.category() {
            BusinessPartnerCategory::Organization => ProtoCategory::Organization as i32,
            BusinessPartnerCategory::Person => ProtoCategory::Person as i32,
        };

        let status = match bp.status() {
            BusinessPartnerStatus::Active => ProtoStatus::Active as i32,
            BusinessPartnerStatus::Blocked => ProtoStatus::Blocked as i32,
            BusinessPartnerStatus::Archived => ProtoStatus::Archived as i32,
        };

        let organization = bp.organization().map(|o| ProtoOrganizationData {
            legal_name: o.legal_name.clone(),
            trading_name: o.trading_name.clone().unwrap_or_default(),
            legal_form: o.legal_form.clone().unwrap_or_default(),
            registration_number: o.registration_number.clone().unwrap_or_default(),
            founded_date: o.founded_date.map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
        });

        let person = bp.person().map(|p| ProtoPersonData {
            title: p.title.clone().unwrap_or_default(),
            first_name: p.first_name.clone(),
            middle_name: p.middle_name.clone().unwrap_or_default(),
            last_name: p.last_name.clone(),
            full_name: p.full_name(),
            birth_date: p.birth_date.map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
            nationality: p.nationality.clone().unwrap_or_default(),
            gender: p.gender.map(|g| match g {
                Gender::Male => ProtoGender::Male as i32,
                Gender::Female => ProtoGender::Female as i32,
                Gender::Other => ProtoGender::Other as i32,
            }).unwrap_or(ProtoGender::Unspecified as i32),
        });

        let roles: Vec<ProtoRole> = bp.roles().iter().map(|r| self.role_to_proto(r)).collect();
        let addresses: Vec<ProtoAddress> = bp.addresses().iter().map(|a| self.address_to_proto(a)).collect();
        let contacts: Vec<ProtoContactInfo> = bp.contacts().iter().map(|c| self.contact_to_proto(c)).collect();
        let bank_accounts: Vec<ProtoBankAccount> = bp.bank_accounts().iter().map(|b| self.bank_account_to_proto(b)).collect();

        let tax_info: Vec<ProtoTaxInfo> = bp.tax_info().iter().map(|t| ProtoTaxInfo {
            id: t.id().to_string(),
            tax_type: t.tax_type().to_string(),
            tax_number: t.tax_number().to_string(),
            country_code: t.country_code().to_string(),
            valid_from: t.valid_from().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
            valid_to: t.valid_to().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
        }).collect();

        let audit = Some(ProtoAuditInfo {
            created_at: Some(Timestamp {
                seconds: bp.created_at().and_utc().timestamp(),
                nanos: 0,
            }),
            created_by: "system".to_string(),
            updated_at: Some(Timestamp {
                seconds: bp.updated_at().and_utc().timestamp(),
                nanos: 0,
            }),
            updated_by: "system".to_string(),
        });

        ProtoBusinessPartner {
            id: bp.id().to_string(),
            bp_number: bp.bp_number().value().to_string(),
            category,
            status,
            organization,
            person,
            roles,
            addresses,
            contacts,
            bank_accounts,
            tax_info,
            industry_code: bp.industry_code().unwrap_or_default().to_string(),
            industry_description: bp.industry_description().unwrap_or_default().to_string(),
            tenant_id: bp.tenant_id().to_string(),
            audit,
            version: bp.version(),
        }
    }

    fn role_to_proto(&self, role: &crate::domain::entities::BusinessPartnerRole) -> ProtoRole {
        let role_type = match role.role_type() {
            RoleType::Customer => ProtoRoleType::Customer as i32,
            RoleType::Vendor => ProtoRoleType::Vendor as i32,
            RoleType::Employee => ProtoRoleType::Employee as i32,
            RoleType::ContactPerson => ProtoRoleType::ContactPerson as i32,
            RoleType::Prospect => ProtoRoleType::Prospect as i32,
        };

        let (customer_data, vendor_data, employee_data) = match role.role_data() {
            RoleData::Customer(c) => (
                Some(ProtoCustomerRoleData {
                    customer_group: c.customer_group.clone().unwrap_or_default(),
                    sales_organization: c.sales_organization.clone().unwrap_or_default(),
                    distribution_channel: c.distribution_channel.clone().unwrap_or_default(),
                    division: c.division.clone().unwrap_or_default(),
                    payment_terms: c.payment_terms.clone().unwrap_or_default(),
                    price_list: c.price_list.clone().unwrap_or_default(),
                    credit_limit: None,
                }),
                None,
                None,
            ),
            RoleData::Vendor(v) => (
                None,
                Some(ProtoVendorRoleData {
                    vendor_group: v.vendor_group.clone().unwrap_or_default(),
                    purchasing_organization: v.purchasing_organization.clone().unwrap_or_default(),
                    payment_terms: v.payment_terms.clone().unwrap_or_default(),
                    currency_code: v.currency_code.clone().unwrap_or_default(),
                    is_one_time_vendor: v.is_one_time_vendor,
                }),
                None,
            ),
            RoleData::Employee(e) => (
                None,
                None,
                Some(ProtoEmployeeRoleData {
                    employee_id: e.employee_id.clone().unwrap_or_default(),
                    department: e.department.clone().unwrap_or_default(),
                    position: e.position.clone().unwrap_or_default(),
                    hire_date: e.hire_date.map(|d| Timestamp {
                        seconds: d.and_utc().timestamp(),
                        nanos: 0,
                    }),
                }),
            ),
            RoleData::ContactPerson | RoleData::Prospect => (None, None, None),
        };

        ProtoRole {
            id: role.id().to_string(),
            role_type,
            valid_from: role.valid_from().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
            valid_to: role.valid_to().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
            is_active: role.is_active(),
            customer_data,
            vendor_data,
            employee_data,
        }
    }

    fn address_to_proto(&self, addr: &Address) -> ProtoAddress {
        ProtoAddress {
            id: addr.id().to_string(),
            r#type: match addr.address_type() {
                AddressType::Billing => 1,
                AddressType::Shipping => 2,
                AddressType::Registered => 3,
                AddressType::Correspondence => 4,
            },
            street: addr.street().to_string(),
            house_number: addr.house_number().to_string(),
            postal_code: addr.postal_code().to_string(),
            city: addr.city().to_string(),
            region: addr.region().unwrap_or_default().to_string(),
            country_code: addr.country_code().to_string(),
            is_default: addr.is_default(),
            valid_from: addr.valid_from().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
            valid_to: addr.valid_to().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
        }
    }

    fn contact_to_proto(&self, contact: &ContactInfo) -> ProtoContactInfo {
        ProtoContactInfo {
            id: contact.id().to_string(),
            r#type: match contact.contact_type() {
                ContactType::Phone => 1,
                ContactType::Mobile => 2,
                ContactType::Fax => 3,
                ContactType::Email => 4,
                ContactType::Website => 5,
            },
            value: contact.value().to_string(),
            is_primary: contact.is_primary(),
            description: contact.description().unwrap_or_default().to_string(),
        }
    }

    fn bank_account_to_proto(&self, bank: &BankAccount) -> ProtoBankAccount {
        ProtoBankAccount {
            id: bank.id().to_string(),
            bank_code: bank.bank_code().to_string(),
            bank_name: bank.bank_name().to_string(),
            account_number: bank.account_number().to_string(),
            iban: bank.iban().unwrap_or_default().to_string(),
            currency_code: bank.currency_code().to_string(),
            account_holder: bank.account_holder().to_string(),
            is_default: bank.is_default(),
            valid_from: bank.valid_from().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
            valid_to: bank.valid_to().map(|d| Timestamp {
                seconds: d.and_utc().timestamp(),
                nanos: 0,
            }),
        }
    }

    /// 解析 Protobuf 类别为领域类别
    fn parse_category(category: i32) -> Result<BusinessPartnerCategory, Status> {
        match ProtoCategory::try_from(category) {
            Ok(ProtoCategory::Organization) => Ok(BusinessPartnerCategory::Organization),
            Ok(ProtoCategory::Person) => Ok(BusinessPartnerCategory::Person),
            _ => Err(Status::invalid_argument("无效的业务伙伴类别")),
        }
    }

    /// 解析 Protobuf 状态为领域状态
    fn parse_status(status: i32) -> Result<BusinessPartnerStatus, Status> {
        match ProtoStatus::try_from(status) {
            Ok(ProtoStatus::Active) => Ok(BusinessPartnerStatus::Active),
            Ok(ProtoStatus::Blocked) => Ok(BusinessPartnerStatus::Blocked),
            Ok(ProtoStatus::Archived) => Ok(BusinessPartnerStatus::Archived),
            _ => Err(Status::invalid_argument("无效的业务伙伴状态")),
        }
    }
}

#[tonic::async_trait]
impl MasterDataService for MasterDataServiceImpl {
    async fn create_business_partner(
        &self,
        request: Request<CreateBusinessPartnerRequest>,
    ) -> Result<Response<CreateBusinessPartnerResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, "Creating business partner");

        let bp_number = self
            .bp_number_generator
            .generate(&req.tenant_id)
            .await
            .map_err(|e| Status::internal(format!("Failed to generate BP number: {}", e)))?;

        let category = Self::parse_category(req.category)?;

        let bp = match category {
            BusinessPartnerCategory::Organization => {
                let org_data = req.organization.ok_or_else(|| {
                    Status::invalid_argument("Organization data is required for organization category")
                })?;
                let domain_org = OrganizationData::new(&org_data.legal_name)
                    .with_trading_name(&org_data.trading_name)
                    .with_legal_form(&org_data.legal_form)
                    .with_registration_number(&org_data.registration_number);
                BusinessPartner::new_organization(bp_number, &req.tenant_id, domain_org, "grpc-api")
            }
            BusinessPartnerCategory::Person => {
                let person_data = req.person.ok_or_else(|| {
                    Status::invalid_argument("Person data is required for person category")
                })?;
                let mut domain_person = PersonData::new(&person_data.first_name, &person_data.last_name);
                if !person_data.title.is_empty() {
                    domain_person = domain_person.with_title(&person_data.title);
                }
                if !person_data.middle_name.is_empty() {
                    domain_person = domain_person.with_middle_name(&person_data.middle_name);
                }
                if !person_data.nationality.is_empty() {
                    domain_person = domain_person.with_nationality(&person_data.nationality);
                }
                BusinessPartner::new_person(bp_number, &req.tenant_id, domain_person, "grpc-api")
            }
        };

        self.repository.save(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to save business partner: {}", e))
        })?;

        tracing::info!(
            bp_id = %bp.id(),
            bp_number = %bp.bp_number().value(),
            "Business partner created"
        );

        Ok(Response::new(CreateBusinessPartnerResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn get_business_partner(
        &self,
        request: Request<GetBusinessPartnerRequest>,
    ) -> Result<Response<GetBusinessPartnerResponse>, Status> {
        let req = request.into_inner();
        tracing::debug!(tenant_id = %req.tenant_id, "Getting business partner");

        let bp = match req.identifier {
            Some(Identifier::Id(id)) => {
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;
                self.repository
                    .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
                    .await
                    .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            }
            Some(Identifier::BpNumber(bp_number)) => {
                let bp_num = BpNumber::from_raw(bp_number);
                self.repository
                    .find_by_bp_number(&req.tenant_id, &bp_num)
                    .await
                    .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            }
            None => return Err(Status::invalid_argument("Identifier is required")),
        };

        match bp {
            Some(bp) => Ok(Response::new(GetBusinessPartnerResponse {
                business_partner: Some(self.to_proto(&bp)),
            })),
            None => Err(Status::not_found("Business partner not found")),
        }
    }

    async fn update_business_partner(
        &self,
        request: Request<UpdateBusinessPartnerRequest>,
    ) -> Result<Response<UpdateBusinessPartnerResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.id, "Updating business partner");

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        if req.expected_version > 0 && bp.version() != req.expected_version {
            return Err(Status::failed_precondition(format!(
                "Version conflict: expected {}, actual {}",
                req.expected_version,
                bp.version()
            )));
        }

        if let Some(proto_bp) = req.business_partner {
            if !proto_bp.industry_code.is_empty() {
                let desc = if proto_bp.industry_description.is_empty() {
                    None
                } else {
                    Some(proto_bp.industry_description)
                };
                bp.set_industry(&proto_bp.industry_code, desc, "grpc-api")
                    .map_err(|e| Status::internal(format!("Failed to update: {}", e)))?;
            }
        }

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(UpdateBusinessPartnerResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn list_business_partners(
        &self,
        request: Request<ListBusinessPartnersRequest>,
    ) -> Result<Response<ListBusinessPartnersResponse>, Status> {
        let req = request.into_inner();
        tracing::debug!(tenant_id = %req.tenant_id, "Listing business partners");

        let pagination = req.pagination.map(|p| Pagination {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let filter = BusinessPartnerFilter::default();

        let sort: Option<Vec<Sort>> = if req.sort_by.is_empty() {
            None
        } else {
            Some(req.sort_by.iter().map(|s| {
                if s.starts_with('-') {
                    Sort {
                        field: s[1..].to_string(),
                        direction: SortDirection::Descending,
                    }
                } else {
                    Sort {
                        field: s.clone(),
                        direction: SortDirection::Ascending,
                    }
                }
            }).collect())
        };

        let page = self
            .repository
            .list(&req.tenant_id, &filter, &pagination, sort.as_deref())
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?;

        let business_partners: Vec<ProtoBusinessPartner> = page
            .items
            .iter()
            .map(|bp| self.to_proto(bp))
            .collect();

        Ok(Response::new(ListBusinessPartnersResponse {
            business_partners,
            pagination: Some(PageResponse {
                total_count: page.total_count as i32,
                total_pages: page.total_pages as i32,
                current_page: pagination.page as i32,
                page_size: pagination.page_size as i32,
            }),
        }))
    }

    async fn search_business_partners(
        &self,
        request: Request<SearchBusinessPartnersRequest>,
    ) -> Result<Response<SearchBusinessPartnersResponse>, Status> {
        let req = request.into_inner();
        tracing::debug!(tenant_id = %req.tenant_id, query = %req.query, "Searching business partners");

        let pagination = req.pagination.map(|p| Pagination {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let filter = BusinessPartnerFilter::default();

        let page = self
            .repository
            .list(&req.tenant_id, &filter, &pagination, None)
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?;

        let results: Vec<BusinessPartnerSearchResult> = page
            .items
            .iter()
            .map(|bp| BusinessPartnerSearchResult {
                business_partner: Some(self.to_proto(bp)),
                relevance_score: 1.0,
                matched_fields: vec![],
            })
            .collect();

        Ok(Response::new(SearchBusinessPartnersResponse {
            results,
            pagination: Some(PageResponse {
                total_count: page.total_count as i32,
                total_pages: page.total_pages as i32,
                current_page: pagination.page as i32,
                page_size: pagination.page_size as i32,
            }),
        }))
    }

    async fn change_business_partner_status(
        &self,
        request: Request<ChangeBusinessPartnerStatusRequest>,
    ) -> Result<Response<ChangeBusinessPartnerStatusResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.id, "Changing business partner status");

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        if req.expected_version > 0 && bp.version() != req.expected_version {
            return Err(Status::failed_precondition(format!(
                "Version conflict: expected {}, actual {}",
                req.expected_version,
                bp.version()
            )));
        }

        let new_status = Self::parse_status(req.new_status)?;
        bp.change_status(new_status, &req.reason, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Status change failed: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(ChangeBusinessPartnerStatusResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn add_business_partner_role(
        &self,
        request: Request<AddBusinessPartnerRoleRequest>,
    ) -> Result<Response<AddBusinessPartnerRoleResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Adding role");

        let uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        let role = req.role.ok_or_else(|| Status::invalid_argument("Role is required"))?;

        match ProtoRoleType::try_from(role.role_type) {
            Ok(ProtoRoleType::Customer) => {
                bp.add_customer_role(CustomerRoleData::new(), "grpc-api")
                    .map_err(|e| Status::invalid_argument(format!("Failed to add role: {}", e)))?;
            }
            Ok(ProtoRoleType::Vendor) => {
                bp.add_vendor_role(VendorRoleData::new(), "grpc-api")
                    .map_err(|e| Status::invalid_argument(format!("Failed to add role: {}", e)))?;
            }
            Ok(ProtoRoleType::Employee) => {
                bp.add_employee_role(EmployeeRoleData::new(), "grpc-api")
                    .map_err(|e| Status::invalid_argument(format!("Failed to add role: {}", e)))?;
            }
            _ => return Err(Status::invalid_argument("Unsupported role type")),
        }

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(AddBusinessPartnerRoleResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn remove_business_partner_role(
        &self,
        request: Request<RemoveBusinessPartnerRoleRequest>,
    ) -> Result<Response<RemoveBusinessPartnerRoleResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Removing role");

        let bp_uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid business partner UUID"))?;
        let role_uuid = Uuid::parse_str(&req.role_id)
            .map_err(|_| Status::invalid_argument("Invalid role UUID"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(bp_uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        bp.remove_role(role_uuid, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to remove role: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(RemoveBusinessPartnerRoleResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn add_business_partner_address(
        &self,
        request: Request<AddBusinessPartnerAddressRequest>,
    ) -> Result<Response<AddBusinessPartnerAddressResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Adding address");

        let uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        let proto_addr = req.address.ok_or_else(|| Status::invalid_argument("Address is required"))?;

        let address_type = match proto_addr.r#type {
            1 => AddressType::Billing,
            2 => AddressType::Shipping,
            3 => AddressType::Registered,
            _ => AddressType::Correspondence,
        };

        let address = Address::new(
            &proto_addr.street,
            &proto_addr.house_number,
            &proto_addr.postal_code,
            &proto_addr.city,
            &proto_addr.country_code,
        ).map_err(|e| Status::invalid_argument(format!("Invalid address: {}", e)))?
            .with_type(address_type)
            .with_default(proto_addr.is_default);

        let address = if !proto_addr.region.is_empty() {
            address.with_region(&proto_addr.region)
        } else {
            address
        };

        bp.add_address(address, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to add address: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(AddBusinessPartnerAddressResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn update_business_partner_address(
        &self,
        request: Request<UpdateBusinessPartnerAddressRequest>,
    ) -> Result<Response<UpdateBusinessPartnerAddressResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Updating address");

        let uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        let proto_addr = req.address.ok_or_else(|| Status::invalid_argument("Address is required"))?;

        let addr_uuid = Uuid::parse_str(&proto_addr.id)
            .map_err(|_| Status::invalid_argument("Invalid address UUID"))?;

        bp.remove_address(addr_uuid, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to remove old address: {}", e)))?;

        let address_type = match proto_addr.r#type {
            1 => AddressType::Billing,
            2 => AddressType::Shipping,
            3 => AddressType::Registered,
            _ => AddressType::Correspondence,
        };

        let address = Address::new(
            &proto_addr.street,
            &proto_addr.house_number,
            &proto_addr.postal_code,
            &proto_addr.city,
            &proto_addr.country_code,
        ).map_err(|e| Status::invalid_argument(format!("Invalid address: {}", e)))?
            .with_type(address_type)
            .with_default(proto_addr.is_default);

        let address = if !proto_addr.region.is_empty() {
            address.with_region(&proto_addr.region)
        } else {
            address
        };

        bp.add_address(address, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to add address: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(UpdateBusinessPartnerAddressResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn remove_business_partner_address(
        &self,
        request: Request<RemoveBusinessPartnerAddressRequest>,
    ) -> Result<Response<RemoveBusinessPartnerAddressResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Removing address");

        let bp_uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid business partner UUID"))?;
        let addr_uuid = Uuid::parse_str(&req.address_id)
            .map_err(|_| Status::invalid_argument("Invalid address UUID"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(bp_uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        bp.remove_address(addr_uuid, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to remove address: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(RemoveBusinessPartnerAddressResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn add_business_partner_bank_account(
        &self,
        request: Request<AddBusinessPartnerBankAccountRequest>,
    ) -> Result<Response<AddBusinessPartnerBankAccountResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Adding bank account");

        let uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid UUID format"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        let proto_bank = req.bank_account.ok_or_else(|| Status::invalid_argument("Bank account is required"))?;

        let mut bank_account = BankAccount::new(
            &proto_bank.bank_code,
            &proto_bank.bank_name,
            &proto_bank.account_number,
            &proto_bank.currency_code,
            &proto_bank.account_holder,
        ).map_err(|e| Status::invalid_argument(format!("Invalid bank account: {}", e)))?
            .with_default(proto_bank.is_default);

        if !proto_bank.iban.is_empty() {
            bank_account = bank_account.with_iban(&proto_bank.iban)
                .map_err(|e| Status::invalid_argument(format!("Invalid IBAN: {}", e)))?;
        }

        bp.add_bank_account(bank_account, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to add bank account: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(AddBusinessPartnerBankAccountResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }

    async fn remove_business_partner_bank_account(
        &self,
        request: Request<RemoveBusinessPartnerBankAccountRequest>,
    ) -> Result<Response<RemoveBusinessPartnerBankAccountResponse>, Status> {
        let req = request.into_inner();
        tracing::info!(tenant_id = %req.tenant_id, bp_id = %req.business_partner_id, "Removing bank account");

        let bp_uuid = Uuid::parse_str(&req.business_partner_id)
            .map_err(|_| Status::invalid_argument("Invalid business partner UUID"))?;
        let bank_uuid = Uuid::parse_str(&req.bank_account_id)
            .map_err(|_| Status::invalid_argument("Invalid bank account UUID"))?;

        let mut bp = self
            .repository
            .find_by_id(&req.tenant_id, BusinessPartnerId::from_uuid(bp_uuid))
            .await
            .map_err(|e| Status::internal(format!("Repository error: {}", e)))?
            .ok_or_else(|| Status::not_found("Business partner not found"))?;

        bp.remove_bank_account(bank_uuid, "grpc-api")
            .map_err(|e| Status::invalid_argument(format!("Failed to remove bank account: {}", e)))?;

        self.repository.update(&bp).await.map_err(|e| {
            Status::internal(format!("Failed to update business partner: {}", e))
        })?;

        Ok(Response::new(RemoveBusinessPartnerBankAccountResponse {
            business_partner: Some(self.to_proto(&bp)),
        }))
    }
}
