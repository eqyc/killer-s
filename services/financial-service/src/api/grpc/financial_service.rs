//! 财务服务 gRPC 实现
//!
//! 实现财务会计管理的 gRPC 服务端点。
//! 负责 Protobuf 消息与领域对象的转换。

use std::sync::Arc;

use tonic::{Request, Response, Status};
use tracing::{error, info, instrument};
use uuid::Uuid;

use api_contracts::generated::killer_financial_v1::{
    // Chart of Accounts
    CreateChartOfAccountsRequest, CreateChartOfAccountsResponse,
    GetChartOfAccountsRequest, GetChartOfAccountsResponse,
    ListChartOfAccountsRequest, ListChartOfAccountsResponse,
    // GL Account
    CreateGlAccountRequest, CreateGlAccountResponse,
    UpdateGlAccountRequest, UpdateGlAccountResponse,
    GetGlAccountRequest, GetGlAccountResponse,
    ListGlAccountsRequest, ListGlAccountsResponse,
    // Company Code
    CreateCompanyCodeRequest, CreateCompanyCodeResponse,
    UpdateCompanyCodeRequest, UpdateCompanyCodeResponse,
    GetCompanyCodeRequest, GetCompanyCodeResponse,
    ListCompanyCodesRequest, ListCompanyCodesResponse,
    // Document
    CreateDocumentRequest, CreateDocumentResponse,
    PostDocumentRequest, PostDocumentResponse,
    ReverseDocumentRequest, ReverseDocumentResponse,
    GetDocumentRequest, GetDocumentResponse,
    ListDocumentsRequest, ListDocumentsResponse,
    ClearDocumentsRequest, ClearDocumentsResponse,
    // Balance
    GetGlAccountBalanceRequest, GetGlAccountBalanceResponse,
    // identifier
    get_chart_of_accounts_request::Identifier as ChartIdentifier,
    get_gl_account_request::Identifier as GlAccountIdentifier,
    get_company_code_request::Identifier as CompanyCodeIdentifier,
    get_document_request::Identifier as DocumentIdentifier,
};
use api_contracts::generated::killer_financial_v1_tonic::financial_service_server::FinancialService;

use crate::application::commands::{
    CreateChartOfAccountsHandler,
    CreateGLAccountHandler, UpdateGLAccountHandler,
    CreateCompanyCodeHandler, UpdateCompanyCodeHandler,
    CreateDocumentHandler, PostDocumentHandler, ReverseDocumentHandler, ClearDocumentsHandler,
};
use crate::application::queries::{
    GetChartOfAccountsByIdHandler, GetChartOfAccountsByCodeHandler,
    ListChartOfAccountsHandler, ListChartOfAccountsQuery,
    GetGLAccountByIdHandler, GetGLAccountByNumberHandler,
    ListGLAccountsHandler, ListGLAccountsQuery, ListGLAccountsFilter,
    GetCompanyCodeByIdHandler, GetCompanyCodeByCodeHandler,
    ListCompanyCodesHandler, ListCompanyCodesQuery,
    GetDocumentByIdHandler, GetDocumentByNumberHandler,
    ListDocumentsHandler, ListDocumentsQuery, ListDocumentsFilter,
    GetGLAccountBalanceHandler, GetGLAccountBalanceQuery,
};
use crate::domain::repositories::{
    ChartOfAccountsRepository, GLAccountRepository, CompanyCodeRepository, DocumentRepository,
    Pagination,
};
use crate::domain::value_objects::AccountId;
use cqrs::{QueryHandler, CommandHandler};

use super::converters::{
    chart_of_accounts_to_proto, gl_account_to_proto, company_code_to_proto, accounting_document_to_proto,
    create_chart_of_accounts_request_to_command, create_gl_account_request_to_command,
    create_company_code_request_to_command, create_document_request_to_command,
    datetime_to_timestamp, timestamp_to_datetime, money_to_proto,
};

/// 财务服务 gRPC 实现
pub struct FinancialServiceImpl {
    // 仓储（保留用于扩展）
    #[allow(dead_code)]
    chart_of_accounts_repo: Arc<dyn ChartOfAccountsRepository>,
    #[allow(dead_code)]
    gl_account_repo: Arc<dyn GLAccountRepository>,
    #[allow(dead_code)]
    company_code_repo: Arc<dyn CompanyCodeRepository>,
    #[allow(dead_code)]
    document_repo: Arc<dyn DocumentRepository>,

    // 命令处理器
    create_chart_handler: CreateChartOfAccountsHandler,
    create_gl_account_handler: CreateGLAccountHandler,
    update_gl_account_handler: UpdateGLAccountHandler,
    create_company_code_handler: CreateCompanyCodeHandler,
    update_company_code_handler: UpdateCompanyCodeHandler,
    create_document_handler: CreateDocumentHandler,
    post_document_handler: PostDocumentHandler,
    reverse_document_handler: ReverseDocumentHandler,
    clear_documents_handler: ClearDocumentsHandler,

    // 查询处理器
    get_chart_by_id_handler: GetChartOfAccountsByIdHandler,
    get_chart_by_code_handler: GetChartOfAccountsByCodeHandler,
    list_charts_handler: ListChartOfAccountsHandler,
    get_gl_account_by_id_handler: GetGLAccountByIdHandler,
    get_gl_account_by_number_handler: GetGLAccountByNumberHandler,
    list_gl_accounts_handler: ListGLAccountsHandler,
    get_company_code_by_id_handler: GetCompanyCodeByIdHandler,
    get_company_code_by_code_handler: GetCompanyCodeByCodeHandler,
    list_company_codes_handler: ListCompanyCodesHandler,
    get_document_by_id_handler: GetDocumentByIdHandler,
    get_document_by_number_handler: GetDocumentByNumberHandler,
    list_documents_handler: ListDocumentsHandler,
    get_gl_account_balance_handler: GetGLAccountBalanceHandler,
}

impl FinancialServiceImpl {
    /// 创建服务实例
    pub fn new(
        chart_of_accounts_repo: Arc<dyn ChartOfAccountsRepository>,
        gl_account_repo: Arc<dyn GLAccountRepository>,
        company_code_repo: Arc<dyn CompanyCodeRepository>,
        document_repo: Arc<dyn DocumentRepository>,
    ) -> Self {
        // 创建命令处理器
        let create_chart_handler = CreateChartOfAccountsHandler::new(chart_of_accounts_repo.clone());
        let create_gl_account_handler = CreateGLAccountHandler::new(gl_account_repo.clone());
        let update_gl_account_handler = UpdateGLAccountHandler::new(gl_account_repo.clone());
        let create_company_code_handler = CreateCompanyCodeHandler::new(company_code_repo.clone());
        let update_company_code_handler = UpdateCompanyCodeHandler::new(company_code_repo.clone());
        let create_document_handler = CreateDocumentHandler::new(document_repo.clone());
        let post_document_handler = PostDocumentHandler::new(document_repo.clone());
        let reverse_document_handler = ReverseDocumentHandler::new(document_repo.clone());
        let clear_documents_handler = ClearDocumentsHandler::new(document_repo.clone());

        // 创建查询处理器
        let get_chart_by_id_handler = GetChartOfAccountsByIdHandler::new(chart_of_accounts_repo.clone());
        let get_chart_by_code_handler = GetChartOfAccountsByCodeHandler::new(chart_of_accounts_repo.clone());
        let list_charts_handler = ListChartOfAccountsHandler::new(chart_of_accounts_repo.clone());
        let get_gl_account_by_id_handler = GetGLAccountByIdHandler::new(gl_account_repo.clone());
        let get_gl_account_by_number_handler = GetGLAccountByNumberHandler::new(gl_account_repo.clone());
        let list_gl_accounts_handler = ListGLAccountsHandler::new(gl_account_repo.clone());
        let get_company_code_by_id_handler = GetCompanyCodeByIdHandler::new(company_code_repo.clone());
        let get_company_code_by_code_handler = GetCompanyCodeByCodeHandler::new(company_code_repo.clone());
        let list_company_codes_handler = ListCompanyCodesHandler::new(company_code_repo.clone());
        let get_document_by_id_handler = GetDocumentByIdHandler::new(document_repo.clone());
        let get_document_by_number_handler = GetDocumentByNumberHandler::new(document_repo.clone());
        let list_documents_handler = ListDocumentsHandler::new(document_repo.clone());
        let get_gl_account_balance_handler = GetGLAccountBalanceHandler::new(document_repo.clone());

        Self {
            chart_of_accounts_repo,
            gl_account_repo,
            company_code_repo,
            document_repo,
            create_chart_handler,
            create_gl_account_handler,
            update_gl_account_handler,
            create_company_code_handler,
            update_company_code_handler,
            create_document_handler,
            post_document_handler,
            reverse_document_handler,
            clear_documents_handler,
            get_chart_by_id_handler,
            get_chart_by_code_handler,
            list_charts_handler,
            get_gl_account_by_id_handler,
            get_gl_account_by_number_handler,
            list_gl_accounts_handler,
            get_company_code_by_id_handler,
            get_company_code_by_code_handler,
            list_company_codes_handler,
            get_document_by_id_handler,
            get_document_by_number_handler,
            list_documents_handler,
            get_gl_account_balance_handler,
        }
    }

    /// 从请求元数据中提取用户ID
    fn extract_user_id<T>(request: &Request<T>) -> String {
        request
            .metadata()
            .get("x-user-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("system")
            .to_string()
    }
}

#[tonic::async_trait]
impl FinancialService for FinancialServiceImpl {
    // ========================================================================
    // Chart of Accounts（科目表）
    // ========================================================================

    #[instrument(skip(self, request), fields(tenant_id))]
    async fn create_chart_of_accounts(
        &self,
        request: Request<CreateChartOfAccountsRequest>,
    ) -> Result<Response<CreateChartOfAccountsResponse>, Status> {
        let req = request.into_inner();
        info!("Creating chart of accounts: {} for tenant: {}", req.code, req.tenant_id);

        // 转换请求为命令
        let command = create_chart_of_accounts_request_to_command(req)?;

        // 执行命令
        self.create_chart_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to create chart of accounts: {}", e);
                Status::internal(format!("创建科目表失败: {}", e))
            })?;

        // TODO: 改进 CommandHandler 返回创建结果
        Ok(Response::new(CreateChartOfAccountsResponse {
            chart_of_accounts: None,
        }))
    }

    #[instrument(skip(self, request))]
    async fn get_chart_of_accounts(
        &self,
        request: Request<GetChartOfAccountsRequest>,
    ) -> Result<Response<GetChartOfAccountsResponse>, Status> {
        let req = request.into_inner();

        let chart = match req.identifier {
            Some(ChartIdentifier::Id(id)) => {
                info!("Getting chart of accounts by ID: {}", id);
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("无效的科目表ID"))?;
                self.get_chart_by_id_handler
                    .handle(AccountId::from(uuid))
                    .await
                    .map_err(|e| {
                        error!("Failed to get chart of accounts: {}", e);
                        Status::internal(format!("查询科目表失败: {}", e))
                    })?
            }
            Some(ChartIdentifier::Code(code)) => {
                info!("Getting chart of accounts by code: {}", code);
                self.get_chart_by_code_handler
                    .handle(code)
                    .await
                    .map_err(|e| {
                        error!("Failed to get chart of accounts: {}", e);
                        Status::internal(format!("查询科目表失败: {}", e))
                    })?
            }
            None => {
                return Err(Status::invalid_argument("必须提供科目表ID或代码"));
            }
        };

        match chart {
            Some(chart) => Ok(Response::new(GetChartOfAccountsResponse {
                chart_of_accounts: Some(chart_of_accounts_to_proto(&chart)),
            })),
            None => Err(Status::not_found("科目表不存在")),
        }
    }

    #[instrument(skip(self, request))]
    async fn list_chart_of_accounts(
        &self,
        request: Request<ListChartOfAccountsRequest>,
    ) -> Result<Response<ListChartOfAccountsResponse>, Status> {
        let req = request.into_inner();
        info!("Listing charts of accounts for tenant: {}", req.tenant_id);

        let pagination = req.pagination.as_ref().map(|p| Pagination {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let query = ListChartOfAccountsQuery {
            tenant_id: req.tenant_id,
            pagination,
        };

        let result = self.list_charts_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to list charts of accounts: {}", e);
                Status::internal(format!("查询科目表列表失败: {}", e))
            })?;

        let charts = result.items
            .iter()
            .map(chart_of_accounts_to_proto)
            .collect();

        Ok(Response::new(ListChartOfAccountsResponse {
            chart_of_accounts: charts,
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: result.total_count as i32,
                total_pages: result.total_pages as i32,
                current_page: result.current_page as i32,
                page_size: result.page_size as i32,
            }),
        }))
    }

    // ========================================================================
    // GL Account（总账科目）
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn create_gl_account(
        &self,
        request: Request<CreateGlAccountRequest>,
    ) -> Result<Response<CreateGlAccountResponse>, Status> {
        let req = request.into_inner();
        info!("Creating GL account: {} for tenant: {}", req.account_number, req.tenant_id);

        // 转换请求为命令
        let command = create_gl_account_request_to_command(req)?;

        // 执行命令
        self.create_gl_account_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to create GL account: {}", e);
                Status::internal(format!("创建总账科目失败: {}", e))
            })?;

        Ok(Response::new(CreateGlAccountResponse {
            gl_account: None,
        }))
    }

    #[instrument(skip(self, request))]
    async fn update_gl_account(
        &self,
        request: Request<UpdateGlAccountRequest>,
    ) -> Result<Response<UpdateGlAccountResponse>, Status> {
        let _req = request.into_inner();
        // TODO: 实现 UpdateGLAccount
        Err(Status::unimplemented("UpdateGLAccount 尚未实现"))
    }

    #[instrument(skip(self, request))]
    async fn get_gl_account(
        &self,
        request: Request<GetGlAccountRequest>,
    ) -> Result<Response<GetGlAccountResponse>, Status> {
        let req = request.into_inner();

        let account = match req.identifier {
            Some(GlAccountIdentifier::Id(id)) => {
                info!("Getting GL account by ID: {}", id);
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("无效的科目ID"))?;
                self.get_gl_account_by_id_handler
                    .handle(AccountId::from(uuid))
                    .await
                    .map_err(|e| {
                        error!("Failed to get GL account: {}", e);
                        Status::internal(format!("查询总账科目失败: {}", e))
                    })?
            }
            Some(GlAccountIdentifier::AccountNumber(number)) => {
                info!("Getting GL account by number: {}", number);
                // 需要 chart_of_accounts_id
                let chart_id = Uuid::parse_str(&req.chart_of_accounts_id)
                    .map_err(|_| Status::invalid_argument("查询科目编号时需要提供科目表ID"))?;
                self.get_gl_account_by_number_handler
                    .handle((AccountId::from(chart_id), number))
                    .await
                    .map_err(|e| {
                        error!("Failed to get GL account: {}", e);
                        Status::internal(format!("查询总账科目失败: {}", e))
                    })?
            }
            None => {
                return Err(Status::invalid_argument("必须提供科目ID或科目编号"));
            }
        };

        match account {
            Some(account) => Ok(Response::new(GetGlAccountResponse {
                gl_account: Some(gl_account_to_proto(&account)),
            })),
            None => Err(Status::not_found("总账科目不存在")),
        }
    }

    #[instrument(skip(self, request))]
    async fn list_gl_accounts(
        &self,
        request: Request<ListGlAccountsRequest>,
    ) -> Result<Response<ListGlAccountsResponse>, Status> {
        let req = request.into_inner();
        info!("Listing GL accounts for tenant: {}", req.tenant_id);

        let pagination = req.pagination.as_ref().map(|p| Pagination {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let filter = req.filter.map(|f| ListGLAccountsFilter {
            account_types: vec![], // TODO: 转换 account_types
            account_group: if f.account_group.is_empty() { None } else { Some(f.account_group) },
            only_posting_allowed: f.only_posting_allowed,
            only_with_line_items: f.only_with_line_items,
            search_term: if f.search_term.is_empty() { None } else { Some(f.search_term) },
        }).unwrap_or_default();

        let chart_id = Uuid::parse_str(&req.chart_of_accounts_id)
            .map_err(|_| Status::invalid_argument("无效的科目表ID"))?;

        let query = ListGLAccountsQuery {
            tenant_id: req.tenant_id,
            chart_of_accounts_id: AccountId::from(chart_id),
            filter,
            pagination,
        };

        let result = self.list_gl_accounts_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to list GL accounts: {}", e);
                Status::internal(format!("查询总账科目列表失败: {}", e))
            })?;

        let accounts = result.items
            .iter()
            .map(gl_account_to_proto)
            .collect();

        Ok(Response::new(ListGlAccountsResponse {
            gl_accounts: accounts,
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: result.total_count as i32,
                total_pages: result.total_pages as i32,
                current_page: result.current_page as i32,
                page_size: result.page_size as i32,
            }),
        }))
    }

    #[instrument(skip(self, request))]
    async fn get_gl_account_hierarchy(
        &self,
        request: Request<api_contracts::generated::killer_financial_v1::GetGlAccountHierarchyRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetGlAccountHierarchyResponse>, Status> {
        let _req = request.into_inner();
        // TODO: 实现科目层次结构查询
        Err(Status::unimplemented("GetGLAccountHierarchy 尚未实现"))
    }

    // ========================================================================
    // Company Code（公司代码）
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn create_company_code(
        &self,
        request: Request<CreateCompanyCodeRequest>,
    ) -> Result<Response<CreateCompanyCodeResponse>, Status> {
        let req = request.into_inner();
        info!("Creating company code: {} for tenant: {}", req.code, req.tenant_id);

        // 转换请求为命令
        let command = create_company_code_request_to_command(req)?;

        // 执行命令
        self.create_company_code_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to create company code: {}", e);
                Status::internal(format!("创建公司代码失败: {}", e))
            })?;

        Ok(Response::new(CreateCompanyCodeResponse {
            company_code: None,
        }))
    }

    #[instrument(skip(self, request))]
    async fn update_company_code(
        &self,
        request: Request<UpdateCompanyCodeRequest>,
    ) -> Result<Response<UpdateCompanyCodeResponse>, Status> {
        let _req = request.into_inner();
        // TODO: 实现 UpdateCompanyCode
        Err(Status::unimplemented("UpdateCompanyCode 尚未实现"))
    }

    #[instrument(skip(self, request))]
    async fn get_company_code(
        &self,
        request: Request<GetCompanyCodeRequest>,
    ) -> Result<Response<GetCompanyCodeResponse>, Status> {
        let req = request.into_inner();

        let company_code = match req.identifier {
            Some(CompanyCodeIdentifier::Id(id)) => {
                info!("Getting company code by ID: {}", id);
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("无效的公司代码ID"))?;
                self.get_company_code_by_id_handler
                    .handle(AccountId::from(uuid))
                    .await
                    .map_err(|e| {
                        error!("Failed to get company code: {}", e);
                        Status::internal(format!("查询公司代码失败: {}", e))
                    })?
            }
            Some(CompanyCodeIdentifier::Code(code)) => {
                info!("Getting company code by code: {}", code);
                self.get_company_code_by_code_handler
                    .handle(code)
                    .await
                    .map_err(|e| {
                        error!("Failed to get company code: {}", e);
                        Status::internal(format!("查询公司代码失败: {}", e))
                    })?
            }
            None => {
                return Err(Status::invalid_argument("必须提供公司代码ID或代码"));
            }
        };

        match company_code {
            Some(company_code) => Ok(Response::new(GetCompanyCodeResponse {
                company_code: Some(company_code_to_proto(&company_code)),
            })),
            None => Err(Status::not_found("公司代码不存在")),
        }
    }

    #[instrument(skip(self, request))]
    async fn list_company_codes(
        &self,
        request: Request<ListCompanyCodesRequest>,
    ) -> Result<Response<ListCompanyCodesResponse>, Status> {
        let req = request.into_inner();
        info!("Listing company codes for tenant: {}", req.tenant_id);

        let pagination = req.pagination.as_ref().map(|p| Pagination {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let query = ListCompanyCodesQuery {
            tenant_id: req.tenant_id,
            pagination,
        };

        let result = self.list_company_codes_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to list company codes: {}", e);
                Status::internal(format!("查询公司代码列表失败: {}", e))
            })?;

        let company_codes = result.items
            .iter()
            .map(company_code_to_proto)
            .collect();

        Ok(Response::new(ListCompanyCodesResponse {
            company_codes,
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: result.total_count as i32,
                total_pages: result.total_pages as i32,
                current_page: result.current_page as i32,
                page_size: result.page_size as i32,
            }),
        }))
    }

    // ========================================================================
    // Accounting Document（会计凭证）
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn create_document(
        &self,
        request: Request<CreateDocumentRequest>,
    ) -> Result<Response<CreateDocumentResponse>, Status> {
        let req = request.into_inner();
        info!("Creating accounting document for company code: {} in tenant: {}", req.company_code, req.tenant_id);

        // 转换请求为命令
        let command = create_document_request_to_command(req)?;

        // 执行命令
        self.create_document_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to create document: {}", e);
                Status::internal(format!("创建会计凭证失败: {}", e))
            })?;

        Ok(Response::new(CreateDocumentResponse {
            document: None,
        }))
    }

    #[instrument(skip(self, request))]
    async fn post_document(
        &self,
        request: Request<PostDocumentRequest>,
    ) -> Result<Response<PostDocumentResponse>, Status> {
        let _req = request.into_inner();
        // TODO: 实现 PostDocument
        Err(Status::unimplemented("PostDocument 尚未实现"))
    }

    #[instrument(skip(self, request))]
    async fn reverse_document(
        &self,
        request: Request<ReverseDocumentRequest>,
    ) -> Result<Response<ReverseDocumentResponse>, Status> {
        let _req = request.into_inner();
        // TODO: 实现 ReverseDocument
        Err(Status::unimplemented("ReverseDocument 尚未实现"))
    }

    #[instrument(skip(self, request))]
    async fn get_document(
        &self,
        request: Request<GetDocumentRequest>,
    ) -> Result<Response<GetDocumentResponse>, Status> {
        let req = request.into_inner();

        let document = match req.identifier {
            Some(DocumentIdentifier::Id(id)) => {
                info!("Getting document by ID: {}", id);
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("无效的凭证ID"))?;
                self.get_document_by_id_handler
                    .handle(AccountId::from(uuid))
                    .await
                    .map_err(|e| {
                        error!("Failed to get document: {}", e);
                        Status::internal(format!("查询会计凭证失败: {}", e))
                    })?
            }
            Some(DocumentIdentifier::DocumentNumber(doc_num)) => {
                info!("Getting document by number: {}", doc_num.document_number);
                self.get_document_by_number_handler
                    .handle((
                        doc_num.company_code,
                        doc_num.fiscal_year,
                        doc_num.document_number,
                    ))
                    .await
                    .map_err(|e| {
                        error!("Failed to get document: {}", e);
                        Status::internal(format!("查询会计凭证失败: {}", e))
                    })?
            }
            None => {
                return Err(Status::invalid_argument("必须提供凭证ID或凭证号"));
            }
        };

        match document {
            Some(document) => Ok(Response::new(GetDocumentResponse {
                document: Some(accounting_document_to_proto(&document)),
            })),
            None => Err(Status::not_found("会计凭证不存在")),
        }
    }

    #[instrument(skip(self, request))]
    async fn list_documents(
        &self,
        request: Request<ListDocumentsRequest>,
    ) -> Result<Response<ListDocumentsResponse>, Status> {
        let req = request.into_inner();
        info!("Listing documents for company code: {} in tenant: {}", req.company_code, req.tenant_id);

        let pagination = req.pagination.as_ref().map(|p| Pagination {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let filter = req.filter.map(|f| ListDocumentsFilter {
            fiscal_year: if f.fiscal_year == 0 { None } else { Some(f.fiscal_year) },
            statuses: vec![], // TODO: 转换状态
            document_type: if f.document_type.is_empty() { None } else { Some(f.document_type) },
            posting_date_from: f.posting_date_from.as_ref().and_then(timestamp_to_datetime),
            posting_date_to: f.posting_date_to.as_ref().and_then(timestamp_to_datetime),
            gl_account: if f.gl_account.is_empty() { None } else { Some(f.gl_account) },
            business_partner_id: if f.business_partner_id.is_empty() { None } else { Some(f.business_partner_id) },
        }).unwrap_or_default();

        let query = ListDocumentsQuery {
            tenant_id: req.tenant_id,
            company_code: req.company_code,
            filter,
            pagination,
        };

        let result = self.list_documents_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to list documents: {}", e);
                Status::internal(format!("查询会计凭证列表失败: {}", e))
            })?;

        let documents = result.items
            .iter()
            .map(accounting_document_to_proto)
            .collect();

        Ok(Response::new(ListDocumentsResponse {
            documents,
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: result.total_count as i32,
                total_pages: result.total_pages as i32,
                current_page: result.current_page as i32,
                page_size: result.page_size as i32,
            }),
        }))
    }

    #[instrument(skip(self, request))]
    async fn clear_documents(
        &self,
        request: Request<ClearDocumentsRequest>,
    ) -> Result<Response<ClearDocumentsResponse>, Status> {
        let _req = request.into_inner();
        // TODO: 实现 ClearDocuments
        Err(Status::unimplemented("ClearDocuments 尚未实现"))
    }

    // ========================================================================
    // Balance & Line Items（余额和明细）
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn get_gl_account_balance(
        &self,
        request: Request<GetGlAccountBalanceRequest>,
    ) -> Result<Response<GetGlAccountBalanceResponse>, Status> {
        let req = request.into_inner();
        info!("Getting GL account balance for account: {} in company code: {}", req.gl_account, req.company_code);

        let query = GetGLAccountBalanceQuery {
            tenant_id: req.tenant_id,
            company_code: req.company_code,
            gl_account: req.gl_account,
            fiscal_year: req.fiscal_year,
            period: req.period,
        };

        let balance = self.get_gl_account_balance_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to get GL account balance: {}", e);
                Status::internal(format!("查询科目余额失败: {}", e))
            })?;

        let proto_balance = api_contracts::generated::killer_financial_v1::GlAccountBalance {
            gl_account: balance.gl_account,
            account_name: balance.account_name,
            opening_balance: Some(money_to_proto(&balance.opening_balance)),
            debit_total: Some(money_to_proto(&balance.debit_total)),
            credit_total: Some(money_to_proto(&balance.credit_total)),
            closing_balance: Some(money_to_proto(&balance.closing_balance)),
        };

        Ok(Response::new(GetGlAccountBalanceResponse {
            balance: Some(proto_balance),
        }))
    }

    // ========================================================================
    // 其他未实现的方法（返回 Unimplemented）
    // ========================================================================

    async fn create_fiscal_year_variant(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::CreateFiscalYearVariantRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateFiscalYearVariantResponse>, Status> {
        Err(Status::unimplemented("CreateFiscalYearVariant 尚未实现"))
    }

    async fn get_fiscal_year_variant(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetFiscalYearVariantRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetFiscalYearVariantResponse>, Status> {
        Err(Status::unimplemented("GetFiscalYearVariant 尚未实现"))
    }

    async fn list_fiscal_year_variants(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::ListFiscalYearVariantsRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::ListFiscalYearVariantsResponse>, Status> {
        Err(Status::unimplemented("ListFiscalYearVariants 尚未实现"))
    }

    async fn create_exchange_rate(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::CreateExchangeRateRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateExchangeRateResponse>, Status> {
        Err(Status::unimplemented("CreateExchangeRate 尚未实现"))
    }

    async fn get_exchange_rate(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetExchangeRateRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetExchangeRateResponse>, Status> {
        Err(Status::unimplemented("GetExchangeRate 尚未实现"))
    }

    async fn list_exchange_rates(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::ListExchangeRatesRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::ListExchangeRatesResponse>, Status> {
        Err(Status::unimplemented("ListExchangeRates 尚未实现"))
    }

    async fn update_exchange_rates_auto(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::UpdateExchangeRatesAutoRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateExchangeRatesAutoResponse>, Status> {
        Err(Status::unimplemented("UpdateExchangeRatesAuto 尚未实现"))
    }

    async fn get_gl_account_line_items(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetGlAccountLineItemsRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetGlAccountLineItemsResponse>, Status> {
        Err(Status::unimplemented("GetGLAccountLineItems 尚未实现"))
    }

    async fn get_customer_balance(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetCustomerBalanceRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetCustomerBalanceResponse>, Status> {
        Err(Status::unimplemented("GetCustomerBalance 尚未实现"))
    }

    async fn get_vendor_balance(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetVendorBalanceRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetVendorBalanceResponse>, Status> {
        Err(Status::unimplemented("GetVendorBalance 尚未实现"))
    }

    // 成本中心相关方法
    async fn create_cost_center(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::CreateCostCenterRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateCostCenterResponse>, Status> {
        Err(Status::unimplemented("CreateCostCenter 尚未实现"))
    }

    async fn update_cost_center(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::UpdateCostCenterRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateCostCenterResponse>, Status> {
        Err(Status::unimplemented("UpdateCostCenter 尚未实现"))
    }

    async fn get_cost_center(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetCostCenterRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetCostCenterResponse>, Status> {
        Err(Status::unimplemented("GetCostCenter 尚未实现"))
    }

    async fn list_cost_centers(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::ListCostCentersRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::ListCostCentersResponse>, Status> {
        Err(Status::unimplemented("ListCostCenters 尚未实现"))
    }

    async fn get_cost_center_hierarchy(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetCostCenterHierarchyRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetCostCenterHierarchyResponse>, Status> {
        Err(Status::unimplemented("GetCostCenterHierarchy 尚未实现"))
    }

    // 利润中心相关方法
    async fn create_profit_center(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::CreateProfitCenterRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateProfitCenterResponse>, Status> {
        Err(Status::unimplemented("CreateProfitCenter 尚未实现"))
    }

    async fn update_profit_center(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::UpdateProfitCenterRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateProfitCenterResponse>, Status> {
        Err(Status::unimplemented("UpdateProfitCenter 尚未实现"))
    }

    async fn get_profit_center(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetProfitCenterRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetProfitCenterResponse>, Status> {
        Err(Status::unimplemented("GetProfitCenter 尚未实现"))
    }

    async fn list_profit_centers(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::ListProfitCentersRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::ListProfitCentersResponse>, Status> {
        Err(Status::unimplemented("ListProfitCenters 尚未实现"))
    }

    async fn get_profit_center_hierarchy(
        &self,
        _request: Request<api_contracts::generated::killer_financial_v1::GetProfitCenterHierarchyRequest>,
    ) -> Result<Response<api_contracts::generated::killer_financial_v1::GetProfitCenterHierarchyResponse>, Status> {
        Err(Status::unimplemented("GetProfitCenterHierarchy 尚未实现"))
    }

    // 其余所有方法都返回 Unimplemented（由于篇幅限制，这里省略具体实现）
    // 包括: DocumentType, PostingPeriodVariant, TaxCode, Ledger, Asset,
    // Vendor/Customer, AccountDeterminationRule, InternalOrder, BankAccount,
    // Treasury, Closing, GroupReporting, Budget, Material, Inventory, SpecialGL,
    // NumberRange, ForeignCurrency, BalanceCarryForward, FSV, ChartAssignment,
    // FieldStatus, FunctionalArea, BusinessArea, BadDebt, Reconciliation, etc.

    // 这里只列出方法签名,实现全部返回 Unimplemented
    async fn create_document_type(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateDocumentTypeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateDocumentTypeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_document_type(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateDocumentTypeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateDocumentTypeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_document_type(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetDocumentTypeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetDocumentTypeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_document_types(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListDocumentTypesRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListDocumentTypesResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_posting_period_variant(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreatePostingPeriodVariantRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreatePostingPeriodVariantResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_posting_period_variant(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdatePostingPeriodVariantRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdatePostingPeriodVariantResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_posting_period_variant(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetPostingPeriodVariantRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetPostingPeriodVariantResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_posting_period_variants(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListPostingPeriodVariantsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListPostingPeriodVariantsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn open_posting_periods(&self, _request: Request<api_contracts::generated::killer_financial_v1::OpenPostingPeriodsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::OpenPostingPeriodsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn close_posting_periods(&self, _request: Request<api_contracts::generated::killer_financial_v1::ClosePostingPeriodsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ClosePostingPeriodsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_tax_code(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateTaxCodeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateTaxCodeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_tax_code(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateTaxCodeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateTaxCodeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_tax_code(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetTaxCodeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetTaxCodeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_tax_codes(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListTaxCodesRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListTaxCodesResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_ledger(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateLedgerRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateLedgerResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_ledger(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateLedgerRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateLedgerResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_ledger(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetLedgerRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetLedgerResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_ledgers(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListLedgersRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListLedgersResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn assign_ledger_to_company_code(&self, _request: Request<api_contracts::generated::killer_financial_v1::AssignLedgerToCompanyCodeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::AssignLedgerToCompanyCodeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_asset(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateAssetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateAssetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_asset(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateAssetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateAssetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_asset(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetAssetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetAssetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_assets(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListAssetsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListAssetsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn depreciate_assets(&self, _request: Request<api_contracts::generated::killer_financial_v1::DepreciateAssetsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::DepreciateAssetsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn retire_asset(&self, _request: Request<api_contracts::generated::killer_financial_v1::RetireAssetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::RetireAssetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_asset_balance(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetAssetBalanceRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetAssetBalanceResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_vendor(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateVendorRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateVendorResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_customer(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateCustomerRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateCustomerResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_invoice(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateInvoiceRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateInvoiceResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn process_payment(&self, _request: Request<api_contracts::generated::killer_financial_v1::ProcessPaymentRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ProcessPaymentResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn dunning_process(&self, _request: Request<api_contracts::generated::killer_financial_v1::DunningProcessRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::DunningProcessResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_overdue_invoices(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetOverdueInvoicesRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetOverdueInvoicesResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_account_determination_rule(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateAccountDeterminationRuleRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateAccountDeterminationRuleResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_account_determination_rule(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateAccountDeterminationRuleRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateAccountDeterminationRuleResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_account_determination_rule(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetAccountDeterminationRuleRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetAccountDeterminationRuleResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_account_determination_rules(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListAccountDeterminationRulesRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListAccountDeterminationRulesResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_internal_order(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateInternalOrderRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateInternalOrderResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_internal_order(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateInternalOrderRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateInternalOrderResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_internal_order(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetInternalOrderRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetInternalOrderResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_internal_orders(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListInternalOrdersRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListInternalOrdersResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn settle_internal_order(&self, _request: Request<api_contracts::generated::killer_financial_v1::SettleInternalOrderRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::SettleInternalOrderResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_bank_account(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateBankAccountRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateBankAccountResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_bank_account(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateBankAccountRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateBankAccountResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_bank_account(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetBankAccountRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetBankAccountResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_bank_accounts(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListBankAccountsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListBankAccountsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn reconcile_bank_statement(&self, _request: Request<api_contracts::generated::killer_financial_v1::ReconcileBankStatementRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ReconcileBankStatementResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_cash_position(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateCashPositionRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateCashPositionResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_cash_position(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetCashPositionRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetCashPositionResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn forecast_liquidity(&self, _request: Request<api_contracts::generated::killer_financial_v1::ForecastLiquidityRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ForecastLiquidityResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_hedging_instrument(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateHedgingInstrumentRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateHedgingInstrumentResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn value_hedging_instrument(&self, _request: Request<api_contracts::generated::killer_financial_v1::ValueHedgingInstrumentRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ValueHedgingInstrumentResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn run_period_end_closing(&self, _request: Request<api_contracts::generated::killer_financial_v1::RunPeriodEndClosingRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::RunPeriodEndClosingResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn generate_financial_statements(&self, _request: Request<api_contracts::generated::killer_financial_v1::GenerateFinancialStatementsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GenerateFinancialStatementsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_consolidation_entry(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateConsolidationEntryRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateConsolidationEntryResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_consolidation_unit(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateConsolidationUnitRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateConsolidationUnitResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn run_consolidation(&self, _request: Request<api_contracts::generated::killer_financial_v1::RunConsolidationRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::RunConsolidationResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_consolidated_report(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetConsolidatedReportRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetConsolidatedReportResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_budget(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateBudgetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateBudgetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_budget(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateBudgetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateBudgetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_budget(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetBudgetRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetBudgetResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_budgets(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListBudgetsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListBudgetsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn check_budget_availability(&self, _request: Request<api_contracts::generated::killer_financial_v1::CheckBudgetAvailabilityRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CheckBudgetAvailabilityResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_material(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateMaterialRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateMaterialResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_material(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateMaterialRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateMaterialResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_material(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetMaterialRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetMaterialResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_materials(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListMaterialsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListMaterialsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn post_inventory_movement(&self, _request: Request<api_contracts::generated::killer_financial_v1::PostInventoryMovementRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::PostInventoryMovementResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_inventory_balance(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetInventoryBalanceRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetInventoryBalanceResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn value_inventory(&self, _request: Request<api_contracts::generated::killer_financial_v1::ValueInventoryRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ValueInventoryResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_special_gl_indicator(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateSpecialGlIndicatorRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateSpecialGlIndicatorResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_special_gl_indicator(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetSpecialGlIndicatorRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetSpecialGlIndicatorResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_special_gl_indicators(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListSpecialGlIndicatorsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListSpecialGlIndicatorsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn post_special_gl_document(&self, _request: Request<api_contracts::generated::killer_financial_v1::PostSpecialGlDocumentRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::PostSpecialGlDocumentResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_number_range(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateNumberRangeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateNumberRangeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_number_range(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateNumberRangeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateNumberRangeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_number_range(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetNumberRangeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetNumberRangeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_number_ranges(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListNumberRangesRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListNumberRangesResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn run_foreign_currency_valuation(&self, _request: Request<api_contracts::generated::killer_financial_v1::RunForeignCurrencyValuationRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::RunForeignCurrencyValuationResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn run_balance_carry_forward(&self, _request: Request<api_contracts::generated::killer_financial_v1::RunBalanceCarryForwardRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::RunBalanceCarryForwardResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_financial_statement_version(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateFinancialStatementVersionRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateFinancialStatementVersionResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_financial_statement_version(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetFinancialStatementVersionRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetFinancialStatementVersionResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_financial_statement_versions(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListFinancialStatementVersionsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListFinancialStatementVersionsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn assign_charts_of_accounts_to_company_code(&self, _request: Request<api_contracts::generated::killer_financial_v1::AssignChartsOfAccountsToCompanyCodeRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::AssignChartsOfAccountsToCompanyCodeResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_field_status_variant(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateFieldStatusVariantRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateFieldStatusVariantResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn update_field_status_variant(&self, _request: Request<api_contracts::generated::killer_financial_v1::UpdateFieldStatusVariantRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::UpdateFieldStatusVariantResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_field_status_variant(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetFieldStatusVariantRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetFieldStatusVariantResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_field_status_variants(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListFieldStatusVariantsRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListFieldStatusVariantsResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_functional_area(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateFunctionalAreaRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateFunctionalAreaResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_functional_area(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetFunctionalAreaRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetFunctionalAreaResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_functional_areas(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListFunctionalAreasRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListFunctionalAreasResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn create_business_area(&self, _request: Request<api_contracts::generated::killer_financial_v1::CreateBusinessAreaRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::CreateBusinessAreaResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn get_business_area(&self, _request: Request<api_contracts::generated::killer_financial_v1::GetBusinessAreaRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GetBusinessAreaResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn list_business_areas(&self, _request: Request<api_contracts::generated::killer_financial_v1::ListBusinessAreasRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ListBusinessAreasResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn run_bad_debt_provision(&self, _request: Request<api_contracts::generated::killer_financial_v1::RunBadDebtProvisionRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::RunBadDebtProvisionResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn generate_reconciliation_statement(&self, _request: Request<api_contracts::generated::killer_financial_v1::GenerateReconciliationStatementRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::GenerateReconciliationStatementResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn clear_documents_advanced(&self, _request: Request<api_contracts::generated::killer_financial_v1::ClearDocumentsAdvancedRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ClearDocumentsAdvancedResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn reset_clearing(&self, _request: Request<api_contracts::generated::killer_financial_v1::ResetClearingRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ResetClearingResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
    async fn reverse_document_advanced(&self, _request: Request<api_contracts::generated::killer_financial_v1::ReverseDocumentAdvancedRequest>) -> Result<Response<api_contracts::generated::killer_financial_v1::ReverseDocumentAdvancedResponse>, Status> { Err(Status::unimplemented("尚未实现")) }
}
