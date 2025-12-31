//! 销售服务 gRPC 实现
//!
//! 实现销售订单管理的 gRPC 服务端点。
//! 负责 Protobuf 消息与领域对象的转换。

use std::sync::Arc;

use chrono::TimeZone;
use tonic::{Request, Response, Status};
use tracing::{error, info, instrument};
use uuid::Uuid;

use api_contracts::generated::killer_sales_v1::{
    // 销售订单
    CreateSalesOrderRequest, CreateSalesOrderResponse,
    GetSalesOrderRequest, GetSalesOrderResponse,
    UpdateSalesOrderRequest, UpdateSalesOrderResponse,
    ListSalesOrdersRequest, ListSalesOrdersResponse,
    SearchSalesOrdersRequest, SearchSalesOrdersResponse,
    CancelSalesOrderRequest, CancelSalesOrderResponse,
    // 行项目
    AddSalesOrderItemRequest, AddSalesOrderItemResponse,
    UpdateSalesOrderItemRequest, UpdateSalesOrderItemResponse,
    RemoveSalesOrderItemRequest, RemoveSalesOrderItemResponse,
    RejectSalesOrderItemRequest, RejectSalesOrderItemResponse,
    // 状态管理
    SubmitSalesOrderRequest, SubmitSalesOrderResponse,
    ApproveSalesOrderRequest, ApproveSalesOrderResponse,
    RejectSalesOrderRequest, RejectSalesOrderResponse,
    // 信用检查
    CheckCreditRequest, CheckCreditResponse,
    ReleaseCreditBlockRequest, ReleaseCreditBlockResponse,
    // 定价
    RecalculatePricingRequest, RecalculatePricingResponse,
    SimulatePricingRequest, SimulatePricingResponse,
    // 报价单
    CreateQuotationRequest, CreateQuotationResponse,
    GetQuotationRequest, GetQuotationResponse,
    UpdateQuotationRequest, UpdateQuotationResponse,
    ListQuotationsRequest, ListQuotationsResponse,
    ConvertQuotationToOrderRequest, ConvertQuotationToOrderResponse,
    // ATP
    CheckAvailabilityRequest, CheckAvailabilityResponse,
    // 搜索结果
    SalesOrderSearchResult,
    // identifier
    get_sales_order_request::Identifier,
};
use api_contracts::generated::killer_sales_v1_tonic::sales_service_server::SalesService;

use crate::application::commands::{
    CreateSalesOrderHandler,
    SubmitSalesOrderCommand, SubmitSalesOrderHandler,
    ApproveSalesOrderCommand, ApproveSalesOrderHandler,
    RejectSalesOrderCommand, RejectSalesOrderHandler,
    CancelSalesOrderCommand, CancelSalesOrderHandler,
    AddItemCommand, AddItemHandler,
    UpdateItemQuantityCommand, UpdateItemQuantityHandler,
    RemoveItemCommand, RemoveItemHandler,
    RejectItemCommand, RejectItemHandler,
    ReleaseCreditBlockCommand, ReleaseCreditBlockHandler,
    UpdateSalesOrderCommand, UpdateSalesOrderHandler, UpdateSalesOrderData,
    CheckCreditCommand, CheckCreditHandler,
    RecalculatePricingCommand, RecalculatePricingHandler,
    CreateQuotationCommand, CreateQuotationHandler, CreateQuotationItemInput,
    ConvertQuotationToOrderCommand, ConvertQuotationToOrderHandler,
    UpdateQuotationCommand, UpdateQuotationHandler, UpdateQuotationData,
};
use crate::application::queries::{
    GetSalesOrderByIdQuery, GetSalesOrderByIdHandler,
    GetSalesOrderByNumberQuery, GetSalesOrderByNumberHandler,
    ListSalesOrdersQuery, ListSalesOrdersHandler, ListSalesOrdersFilter, PaginationInput,
    SearchSalesOrdersQuery, SearchSalesOrdersHandler,
    GetQuotationByIdQuery, GetQuotationByIdHandler,
    GetQuotationByNumberQuery, GetQuotationByNumberHandler,
    ListQuotationsQuery, ListQuotationsHandler, QuotationPaginationInput, ListQuotationsFilterInput,
};
use crate::domain::aggregates::{QuotationId, QuotationNumber};
use crate::domain::repositories::{OrderNumberGenerator, SalesOrderRepository, QuotationRepository, QuotationNumberGenerator};
use crate::domain::value_objects::{Incoterms, OrderNumber, Quantity, SalesOrderId};
use cqrs::QueryHandler;

use super::converters::{create_request_to_command, sales_order_to_proto, credit_check_to_proto, quotation_to_proto, proto_to_quotation_status};

/// 销售服务 gRPC 实现
pub struct SalesServiceImpl {
    // 仓储（保留用于扩展）
    #[allow(dead_code)]
    repository: Arc<dyn SalesOrderRepository>,
    #[allow(dead_code)]
    order_number_generator: Arc<dyn OrderNumberGenerator>,
    #[allow(dead_code)]
    quotation_repository: Arc<dyn QuotationRepository>,
    #[allow(dead_code)]
    quotation_number_generator: Arc<dyn QuotationNumberGenerator>,

    // 命令处理器
    create_handler: CreateSalesOrderHandler,
    submit_handler: SubmitSalesOrderHandler,
    approve_handler: ApproveSalesOrderHandler,
    reject_handler: RejectSalesOrderHandler,
    cancel_handler: CancelSalesOrderHandler,
    add_item_handler: AddItemHandler,
    update_item_handler: UpdateItemQuantityHandler,
    remove_item_handler: RemoveItemHandler,
    reject_item_handler: RejectItemHandler,
    release_credit_handler: ReleaseCreditBlockHandler,
    update_order_handler: UpdateSalesOrderHandler,
    check_credit_handler: CheckCreditHandler,
    recalculate_pricing_handler: RecalculatePricingHandler,
    // Quotation 命令处理器
    create_quotation_handler: CreateQuotationHandler,
    convert_quotation_handler: ConvertQuotationToOrderHandler,
    update_quotation_handler: UpdateQuotationHandler,

    // 查询处理器
    get_by_id_handler: GetSalesOrderByIdHandler,
    get_by_number_handler: GetSalesOrderByNumberHandler,
    list_handler: ListSalesOrdersHandler,
    search_handler: SearchSalesOrdersHandler,
    // Quotation 查询处理器
    get_quotation_by_id_handler: GetQuotationByIdHandler,
    get_quotation_by_number_handler: GetQuotationByNumberHandler,
    list_quotations_handler: ListQuotationsHandler,
}

impl SalesServiceImpl {
    /// 创建服务实例
    pub fn new(
        repository: Arc<dyn SalesOrderRepository>,
        order_number_generator: Arc<dyn OrderNumberGenerator>,
        quotation_repository: Arc<dyn QuotationRepository>,
        quotation_number_generator: Arc<dyn QuotationNumberGenerator>,
    ) -> Self {
        // 创建命令处理器
        let create_handler = CreateSalesOrderHandler::new(
            repository.clone(),
            order_number_generator.clone(),
        );
        let submit_handler = SubmitSalesOrderHandler::new(repository.clone());
        let approve_handler = ApproveSalesOrderHandler::new(repository.clone());
        let reject_handler = RejectSalesOrderHandler::new(repository.clone());
        let cancel_handler = CancelSalesOrderHandler::new(repository.clone());
        let add_item_handler = AddItemHandler::new(repository.clone());
        let update_item_handler = UpdateItemQuantityHandler::new(repository.clone());
        let remove_item_handler = RemoveItemHandler::new(repository.clone());
        let reject_item_handler = RejectItemHandler::new(repository.clone());
        let release_credit_handler = ReleaseCreditBlockHandler::new(repository.clone());
        let update_order_handler = UpdateSalesOrderHandler::new(repository.clone());
        let check_credit_handler = CheckCreditHandler::new(repository.clone());
        let recalculate_pricing_handler = RecalculatePricingHandler::new(repository.clone());

        // Quotation 命令处理器
        let create_quotation_handler = CreateQuotationHandler::new(
            quotation_repository.clone(),
            quotation_number_generator.clone(),
        );
        let convert_quotation_handler = ConvertQuotationToOrderHandler::new(
            quotation_repository.clone(),
            repository.clone(),
            order_number_generator.clone(),
        );
        let update_quotation_handler = UpdateQuotationHandler::new(quotation_repository.clone());

        // 创建查询处理器
        let get_by_id_handler = GetSalesOrderByIdHandler::new(repository.clone());
        let get_by_number_handler = GetSalesOrderByNumberHandler::new(repository.clone());
        let list_handler = ListSalesOrdersHandler::new(repository.clone());
        let search_handler = SearchSalesOrdersHandler::new(repository.clone());

        // Quotation 查询处理器
        let get_quotation_by_id_handler = GetQuotationByIdHandler::new(quotation_repository.clone());
        let get_quotation_by_number_handler = GetQuotationByNumberHandler::new(quotation_repository.clone());
        let list_quotations_handler = ListQuotationsHandler::new(quotation_repository.clone());

        Self {
            repository,
            order_number_generator,
            quotation_repository,
            quotation_number_generator,
            create_handler,
            submit_handler,
            approve_handler,
            reject_handler,
            cancel_handler,
            add_item_handler,
            update_item_handler,
            remove_item_handler,
            reject_item_handler,
            release_credit_handler,
            update_order_handler,
            check_credit_handler,
            recalculate_pricing_handler,
            create_quotation_handler,
            convert_quotation_handler,
            update_quotation_handler,
            get_by_id_handler,
            get_by_number_handler,
            list_handler,
            search_handler,
            get_quotation_by_id_handler,
            get_quotation_by_number_handler,
            list_quotations_handler,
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
impl SalesService for SalesServiceImpl {
    // ========================================================================
    // 销售订单 CRUD
    // ========================================================================

    #[instrument(skip(self, request), fields(tenant_id))]
    async fn create_sales_order(
        &self,
        request: Request<CreateSalesOrderRequest>,
    ) -> Result<Response<CreateSalesOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();

        info!("Creating sales order for customer: {} in tenant: {}", req.sold_to_party_id, req.tenant_id);

        // 转换请求为命令
        let command = create_request_to_command(req, &user_id)?;

        // 执行命令
        use cqrs::CommandHandler;
        self.create_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to create sales order: {}", e);
                Status::internal(format!("创建订单失败: {}", e))
            })?;

        // 注意: 当前的 CommandHandler 返回 Result<()>，不返回创建的订单
        // 我们需要查询最新创建的订单来返回
        // TODO: 改进 CommandHandler 返回创建结果

        Ok(Response::new(CreateSalesOrderResponse {
            sales_order: None, // 暂时返回空，需要改进命令处理器
        }))
    }

    #[instrument(skip(self, request), fields(order_id))]
    async fn get_sales_order(
        &self,
        request: Request<GetSalesOrderRequest>,
    ) -> Result<Response<GetSalesOrderResponse>, Status> {
        let req = request.into_inner();

        let order = match req.identifier {
            Some(Identifier::Id(id)) => {
                info!("Getting sales order by ID: {}", id);
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("无效的订单ID"))?;
                let query = GetSalesOrderByIdQuery {
                    tenant_id: req.tenant_id.clone(),
                    id: SalesOrderId::from(uuid),
                };
                use cqrs::QueryHandler;
                self.get_by_id_handler
                    .handle(query)
                    .await
                    .map_err(|e| {
                        error!("Failed to get sales order: {}", e);
                        Status::internal(format!("查询订单失败: {}", e))
                    })?
            }
            Some(Identifier::OrderNumber(number)) => {
                info!("Getting sales order by number: {}", number);
                let order_number = OrderNumber::parse(&number)
                    .map_err(|e| Status::invalid_argument(format!("无效的订单编号: {}", e)))?;
                let query = GetSalesOrderByNumberQuery {
                    tenant_id: req.tenant_id.clone(),
                    order_number,
                };
                use cqrs::QueryHandler;
                self.get_by_number_handler
                    .handle(query)
                    .await
                    .map_err(|e| {
                        error!("Failed to get sales order: {}", e);
                        Status::internal(format!("查询订单失败: {}", e))
                    })?
            }
            None => {
                return Err(Status::invalid_argument("必须提供订单ID或订单编号"));
            }
        };

        match order {
            Some(order) => {
                let proto_order = sales_order_to_proto(&order);
                Ok(Response::new(GetSalesOrderResponse {
                    sales_order: Some(proto_order),
                }))
            }
            None => Err(Status::not_found("订单不存在")),
        }
    }

    #[instrument(skip(self, request), fields(order_id))]
    async fn update_sales_order(
        &self,
        request: Request<UpdateSalesOrderRequest>,
    ) -> Result<Response<UpdateSalesOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Updating sales order: {}", req.id);

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        // 解析 FieldMask 获取要更新的字段
        let update_fields: Vec<String> = req
            .update_mask
            .map(|m| m.paths)
            .unwrap_or_default();

        // 构建更新数据
        let mut update_data = UpdateSalesOrderData::default();
        if let Some(ref order) = req.sales_order {
            // 解析请求交货日期
            if let Some(ref ts) = order.requested_delivery_date {
                update_data.requested_delivery_date = chrono::Utc
                    .timestamp_opt(ts.seconds, ts.nanos as u32)
                    .single()
                    .map(|dt| dt.naive_utc());
            }
            // 解析定价日期
            if let Some(ref ts) = order.pricing_date {
                update_data.pricing_date = chrono::Utc
                    .timestamp_opt(ts.seconds, ts.nanos as u32)
                    .single()
                    .map(|dt| dt.naive_utc());
            }
            // 付款条件
            if !order.payment_terms.is_empty() {
                update_data.payment_terms = Some(order.payment_terms.clone());
            }
            // 国际贸易条款
            if let Some(ref inco) = order.incoterms {
                if let Some(code) = crate::domain::value_objects::IncotermsCode::from_str(&inco.code) {
                    update_data.incoterms = Some(Incoterms::new(code, &inco.location));
                }
            }
            // 客户参考号
            if !order.customer_reference.is_empty() {
                update_data.customer_reference = Some(order.customer_reference.clone());
            }
        }

        let command = UpdateSalesOrderCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            update_fields,
            update_data,
            updated_by: user_id,
        };

        use cqrs::CommandHandler;
        self.update_order_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to update sales order: {}", e);
                Status::internal(format!("更新订单失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(UpdateSalesOrderResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request))]
    async fn list_sales_orders(
        &self,
        request: Request<ListSalesOrdersRequest>,
    ) -> Result<Response<ListSalesOrdersResponse>, Status> {
        let req = request.into_inner();
        info!("Listing sales orders, tenant: {}", req.tenant_id);

        let pagination = req.pagination.as_ref().map(|p| PaginationInput {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let query = ListSalesOrdersQuery {
            tenant_id: req.tenant_id,
            filter: ListSalesOrdersFilter::default(),
            pagination,
            sort: None,
        };

        use cqrs::QueryHandler;
        let result = self.list_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to list sales orders: {}", e);
                Status::internal(format!("查询订单列表失败: {}", e))
            })?;

        let orders = result.items
            .iter()
            .map(sales_order_to_proto)
            .collect();

        Ok(Response::new(ListSalesOrdersResponse {
            sales_orders: orders,
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: result.total_count as i32,
                total_pages: result.total_pages as i32,
                current_page: result.current_page as i32,
                page_size: result.page_size as i32,
            }),
        }))
    }

    #[instrument(skip(self, request))]
    async fn search_sales_orders(
        &self,
        request: Request<SearchSalesOrdersRequest>,
    ) -> Result<Response<SearchSalesOrdersResponse>, Status> {
        let req = request.into_inner();
        info!("Searching sales orders with query: {}", req.query);

        let pagination = req.pagination.as_ref().map(|p| PaginationInput {
            page: p.page as u32,
            page_size: p.page_size as u32,
        }).unwrap_or_default();

        let query = SearchSalesOrdersQuery {
            tenant_id: req.tenant_id,
            query: req.query,
            filter: None, // 可以从 req.filter 转换
            pagination,
        };

        use cqrs::QueryHandler;
        let result = self.search_handler
            .handle(query)
            .await
            .map_err(|e| {
                error!("Failed to search sales orders: {}", e);
                Status::internal(format!("搜索订单失败: {}", e))
            })?;

        let results = result.items
            .iter()
            .map(|item| SalesOrderSearchResult {
                sales_order: Some(sales_order_to_proto(&item.sales_order)),
                relevance_score: item.relevance_score,
                matched_fields: item.matched_fields.clone(),
            })
            .collect();

        Ok(Response::new(SearchSalesOrdersResponse {
            results,
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: result.total_count as i32,
                total_pages: result.total_pages as i32,
                current_page: result.current_page as i32,
                page_size: result.page_size as i32,
            }),
        }))
    }

    #[instrument(skip(self, request), fields(order_id))]
    async fn cancel_sales_order(
        &self,
        request: Request<CancelSalesOrderRequest>,
    ) -> Result<Response<CancelSalesOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Cancelling sales order: {}", req.id);

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        let command = CancelSalesOrderCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            reason: req.reason,
            cancelled_by: user_id,
        };

        use cqrs::CommandHandler;
        self.cancel_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to cancel sales order: {}", e);
                Status::internal(format!("取消订单失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(CancelSalesOrderResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    // ========================================================================
    // 行项目管理
    // ========================================================================

    #[instrument(skip(self, request), fields(order_id))]
    async fn add_sales_order_item(
        &self,
        request: Request<AddSalesOrderItemRequest>,
    ) -> Result<Response<AddSalesOrderItemResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Adding item to sales order: {}", req.order_id);

        let order_uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;
        let material_uuid = Uuid::parse_str(&req.item.as_ref().map(|i| i.material_id.as_str()).unwrap_or(""))
            .map_err(|_| Status::invalid_argument("无效的物料ID"))?;

        let item = req.item.ok_or_else(|| Status::invalid_argument("缺少行项目信息"))?;
        let quantity = item.quantity
            .as_ref()
            .and_then(|q| q.value.parse::<rust_decimal::Decimal>().ok())
            .unwrap_or(rust_decimal::Decimal::ZERO);

        let command = AddItemCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(order_uuid),
            expected_version: req.expected_version,
            material_id: material_uuid,
            material_number: item.material_id.clone(), // 临时
            material_description: String::new(),
            quantity,
            unit: item.quantity.as_ref().map(|q| q.unit.clone()).unwrap_or_else(|| "EA".to_string()),
            plant: item.plant,
            updated_by: user_id,
        };

        use cqrs::CommandHandler;
        self.add_item_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to add item: {}", e);
                Status::internal(format!("添加行项目失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(order_uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(AddSalesOrderItemResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request), fields(order_id, item_id))]
    async fn update_sales_order_item(
        &self,
        request: Request<UpdateSalesOrderItemRequest>,
    ) -> Result<Response<UpdateSalesOrderItemResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Updating item {} in order {}", req.item_id, req.order_id);

        let order_uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;
        let item_uuid = Uuid::parse_str(&req.item_id)
            .map_err(|_| Status::invalid_argument("无效的行项目ID"))?;

        let item = req.item.ok_or_else(|| Status::invalid_argument("缺少行项目信息"))?;
        let ordered_quantity = item.ordered_quantity
            .as_ref()
            .ok_or_else(|| Status::invalid_argument("缺少数量信息"))?;
        let quantity = ordered_quantity.value.parse::<rust_decimal::Decimal>()
            .map_err(|_| Status::invalid_argument("无效的数量"))?;

        let command = UpdateItemQuantityCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(order_uuid),
            expected_version: req.expected_version,
            item_id: item_uuid,
            quantity,
            unit: ordered_quantity.unit.clone(),
            updated_by: user_id,
        };

        use cqrs::CommandHandler;
        self.update_item_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to update item: {}", e);
                Status::internal(format!("更新行项目失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(order_uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(UpdateSalesOrderItemResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request), fields(order_id, item_id))]
    async fn remove_sales_order_item(
        &self,
        request: Request<RemoveSalesOrderItemRequest>,
    ) -> Result<Response<RemoveSalesOrderItemResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Removing item {} from order {}", req.item_id, req.order_id);

        let order_uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;
        let item_uuid = Uuid::parse_str(&req.item_id)
            .map_err(|_| Status::invalid_argument("无效的行项目ID"))?;

        let command = RemoveItemCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(order_uuid),
            expected_version: req.expected_version,
            item_id: item_uuid,
            updated_by: user_id,
        };

        use cqrs::CommandHandler;
        self.remove_item_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to remove item: {}", e);
                Status::internal(format!("删除行项目失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(order_uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(RemoveSalesOrderItemResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request), fields(order_id, item_id))]
    async fn reject_sales_order_item(
        &self,
        request: Request<RejectSalesOrderItemRequest>,
    ) -> Result<Response<RejectSalesOrderItemResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Rejecting item {} in order {}", req.item_id, req.order_id);

        let order_uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;
        let item_uuid = Uuid::parse_str(&req.item_id)
            .map_err(|_| Status::invalid_argument("无效的行项目ID"))?;

        let command = RejectItemCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(order_uuid),
            expected_version: req.expected_version,
            item_id: item_uuid,
            rejection_reason: req.rejection_reason.clone(),
            rejection_reason_text: None,
            rejected_by: user_id,
        };

        use cqrs::CommandHandler;
        self.reject_item_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to reject item: {}", e);
                Status::internal(format!("拒绝行项目失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(order_uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(RejectSalesOrderItemResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    // ========================================================================
    // 状态管理
    // ========================================================================

    #[instrument(skip(self, request), fields(order_id))]
    async fn submit_sales_order(
        &self,
        request: Request<SubmitSalesOrderRequest>,
    ) -> Result<Response<SubmitSalesOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Submitting sales order: {}", req.id);

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        let command = SubmitSalesOrderCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            submitted_by: user_id,
        };

        use cqrs::CommandHandler;
        self.submit_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to submit sales order: {}", e);
                Status::internal(format!("提交订单失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(SubmitSalesOrderResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request), fields(order_id))]
    async fn approve_sales_order(
        &self,
        request: Request<ApproveSalesOrderRequest>,
    ) -> Result<Response<ApproveSalesOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Approving sales order: {}", req.id);

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        let command = ApproveSalesOrderCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            comment: if req.comment.is_empty() { None } else { Some(req.comment) },
            approved_by: user_id,
        };

        use cqrs::CommandHandler;
        self.approve_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to approve sales order: {}", e);
                Status::internal(format!("审批订单失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(ApproveSalesOrderResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request), fields(order_id))]
    async fn reject_sales_order(
        &self,
        request: Request<RejectSalesOrderRequest>,
    ) -> Result<Response<RejectSalesOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Rejecting sales order: {}", req.id);

        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        let command = RejectSalesOrderCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            reason: req.reason,
            rejected_by: user_id,
        };

        use cqrs::CommandHandler;
        self.reject_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to reject sales order: {}", e);
                Status::internal(format!("拒绝订单失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(RejectSalesOrderResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    // ========================================================================
    // 信用检查
    // ========================================================================

    #[instrument(skip(self, request), fields(order_id))]
    async fn check_credit(
        &self,
        request: Request<CheckCreditRequest>,
    ) -> Result<Response<CheckCreditResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Checking credit for order: {}", req.order_id);

        let uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        let command = CheckCreditCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            checked_by: user_id,
        };

        use cqrs::CommandHandler;
        self.check_credit_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to check credit: {}", e);
                Status::internal(format!("信用检查失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(CheckCreditResponse {
            result: Some(credit_check_to_proto(order.credit_check())),
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request), fields(order_id))]
    async fn release_credit_block(
        &self,
        request: Request<ReleaseCreditBlockRequest>,
    ) -> Result<Response<ReleaseCreditBlockResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Releasing credit block for order: {}", req.order_id);

        let uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        let command = ReleaseCreditBlockCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            reason: req.reason,
            released_by: user_id,
        };

        use cqrs::CommandHandler;
        self.release_credit_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to release credit block: {}", e);
                Status::internal(format!("放行信用冻结失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(ReleaseCreditBlockResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    // ========================================================================
    // 定价
    // ========================================================================

    #[instrument(skip(self, request), fields(order_id))]
    async fn recalculate_pricing(
        &self,
        request: Request<RecalculatePricingRequest>,
    ) -> Result<Response<RecalculatePricingResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Recalculating pricing for order: {}", req.order_id);

        let uuid = Uuid::parse_str(&req.order_id)
            .map_err(|_| Status::invalid_argument("无效的订单ID"))?;

        // 解析定价日期
        let pricing_date = req.pricing_date.as_ref().and_then(|ts| {
            chrono::Utc
                .timestamp_opt(ts.seconds, ts.nanos as u32)
                .single()
                .map(|dt| dt.naive_utc())
        });

        let command = RecalculatePricingCommand {
            tenant_id: req.tenant_id.clone(),
            order_id: SalesOrderId::from(uuid),
            expected_version: req.expected_version,
            pricing_date,
            updated_by: user_id,
        };

        use cqrs::CommandHandler;
        self.recalculate_pricing_handler
            .handle(command)
            .await
            .map_err(|e| {
                error!("Failed to recalculate pricing: {}", e);
                Status::internal(format!("重新计算定价失败: {}", e))
            })?;

        // 查询更新后的订单
        let query = GetSalesOrderByIdQuery {
            tenant_id: req.tenant_id,
            id: SalesOrderId::from(uuid),
        };
        use cqrs::QueryHandler;
        let order = self.get_by_id_handler
            .handle(query)
            .await
            .map_err(|e| Status::internal(format!("查询订单失败: {}", e)))?
            .ok_or_else(|| Status::not_found("订单不存在"))?;

        Ok(Response::new(RecalculatePricingResponse {
            sales_order: Some(sales_order_to_proto(&order)),
        }))
    }

    #[instrument(skip(self, request))]
    async fn simulate_pricing(
        &self,
        request: Request<SimulatePricingRequest>,
    ) -> Result<Response<SimulatePricingResponse>, Status> {
        let req = request.into_inner();
        info!("Simulating pricing for {} items", req.items.len());

        // 模拟定价计算（不保存到数据库）
        // 实际生产环境应该调用定价引擎服务
        use rust_decimal::Decimal;
        use crate::domain::value_objects::{ConditionCategory, Money, PricingCondition, PricingSummary};

        let currency = if req.currency_code.is_empty() { "CNY" } else { &req.currency_code };
        let item_count = req.items.len();

        // 模拟基础价格
        let base_price = Decimal::from(1000 * item_count as i64);
        let discount_rate = Decimal::new(5, 2);
        let discount = base_price * discount_rate;
        let net_value = base_price - discount;
        let tax_rate = Decimal::new(13, 2);
        let tax = net_value * tax_rate;
        let gross_value = net_value + tax;

        // 构建抬头定价
        let mut header_pricing = PricingSummary::new(currency);
        header_pricing.net_value = Money::new(net_value, currency);
        header_pricing.gross_value = Money::new(gross_value, currency);
        header_pricing.tax_amount = Money::new(tax, currency);
        header_pricing.discount_amount = Money::new(discount, currency);

        header_pricing.add_condition(PricingCondition::new_amount(
            10, "PR00", "基础价格", ConditionCategory::Price,
            Money::new(base_price, currency),
        ));
        header_pricing.add_condition(PricingCondition::new_percentage(
            20, "K004", "客户折扣", ConditionCategory::Discount,
            discount_rate * Decimal::from(100),
            Money::new(discount, currency),
        ));
        header_pricing.add_condition(PricingCondition::new_percentage(
            100, "MWST", "增值税", ConditionCategory::Tax,
            tax_rate * Decimal::from(100),
            Money::new(tax, currency),
        ));

        // 构建行项目定价
        let item_pricing: Vec<api_contracts::generated::killer_sales_v1::SalesOrderItemPricing> = req.items
            .iter()
            .map(|_item| {
                let item_base = Decimal::from(1000);
                let item_discount = item_base * discount_rate;
                let item_net = item_base - item_discount;
                let item_tax = item_net * tax_rate;

                api_contracts::generated::killer_sales_v1::SalesOrderItemPricing {
                    net_value: Some(api_contracts::generated::killer_common_v1::Money {
                        amount: item_net.to_string(),
                        currency_code: currency.to_string(),
                    }),
                    net_price: Some(api_contracts::generated::killer_common_v1::Money {
                        amount: item_net.to_string(),
                        currency_code: currency.to_string(),
                    }),
                    gross_price: Some(api_contracts::generated::killer_common_v1::Money {
                        amount: item_base.to_string(),
                        currency_code: currency.to_string(),
                    }),
                    tax_amount: Some(api_contracts::generated::killer_common_v1::Money {
                        amount: item_tax.to_string(),
                        currency_code: currency.to_string(),
                    }),
                    conditions: vec![],
                }
            })
            .collect();

        // 转换为 proto 格式
        let header_proto = api_contracts::generated::killer_sales_v1::SalesOrderPricing {
            net_value: Some(api_contracts::generated::killer_common_v1::Money {
                amount: header_pricing.net_value.amount().to_string(),
                currency_code: currency.to_string(),
            }),
            gross_value: Some(api_contracts::generated::killer_common_v1::Money {
                amount: header_pricing.gross_value.amount().to_string(),
                currency_code: currency.to_string(),
            }),
            tax_amount: Some(api_contracts::generated::killer_common_v1::Money {
                amount: header_pricing.tax_amount.amount().to_string(),
                currency_code: currency.to_string(),
            }),
            freight_amount: None,
            discount_amount: Some(api_contracts::generated::killer_common_v1::Money {
                amount: header_pricing.discount_amount.amount().to_string(),
                currency_code: currency.to_string(),
            }),
            surcharge_amount: None,
            conditions: vec![],
        };

        Ok(Response::new(SimulatePricingResponse {
            header_pricing: Some(header_proto),
            item_pricing,
        }))
    }

    // ========================================================================
    // 报价单
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn create_quotation(
        &self,
        request: Request<CreateQuotationRequest>,
    ) -> Result<Response<CreateQuotationResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Creating quotation for tenant: {}", req.tenant_id);

        // 解析有效期
        let valid_from = req.valid_from
            .as_ref()
            .and_then(|ts| super::converters::timestamp_to_datetime(ts))
            .ok_or_else(|| Status::invalid_argument("valid_from is required"))?;

        let valid_to = req.valid_to
            .as_ref()
            .and_then(|ts| super::converters::timestamp_to_datetime(ts))
            .ok_or_else(|| Status::invalid_argument("valid_to is required"))?;

        // 解析行项目
        let items: Vec<CreateQuotationItemInput> = req.items
            .into_iter()
            .map(|item| {
                let material_id = Uuid::parse_str(&item.material_id)
                    .map_err(|_| Status::invalid_argument("Invalid material_id"))?;
                let quantity = item.quantity
                    .as_ref()
                    .map(|q| Quantity::new(
                        q.value.parse().unwrap_or_default(),
                        &q.unit,
                    ))
                    .ok_or_else(|| Status::invalid_argument("quantity is required"))?;
                let delivery_date = item.delivery_date
                    .as_ref()
                    .and_then(|ts| super::converters::timestamp_to_datetime(ts));

                Ok(CreateQuotationItemInput {
                    material_id,
                    material_number: String::new(), // proto 中没有此字段
                    material_description: String::new(), // proto 中没有此字段
                    quantity,
                    delivery_date,
                })
            })
            .collect::<Result<Vec<_>, Status>>()?;

        // 解析合作伙伴
        let (sold_to_party_id, sold_to_party_name) = if !req.sold_to_party_id.is_empty() {
            (
                Uuid::parse_str(&req.sold_to_party_id).ok(),
                None, // proto 中没有 name 字段
            )
        } else {
            (None, None)
        };

        let (ship_to_party_id, ship_to_party_name) = if !req.ship_to_party_id.is_empty() {
            (
                Uuid::parse_str(&req.ship_to_party_id).ok(),
                None, // proto 中没有 name 字段
            )
        } else {
            (None, None)
        };

        let command = CreateQuotationCommand {
            tenant_id: req.tenant_id,
            sales_organization: req.sales_organization,
            distribution_channel: req.distribution_channel,
            division: req.division,
            currency_code: req.currency_code,
            valid_from,
            valid_to,
            sold_to_party_id,
            sold_to_party_name,
            ship_to_party_id,
            ship_to_party_name,
            customer_reference: if req.customer_reference.is_empty() { None } else { Some(req.customer_reference) },
            inquiry_id: None, // proto 中没有此字段
            items,
            created_by: user_id,
        };

        let quotation = self.create_quotation_handler.execute(command).await
            .map_err(|e| {
                error!("Failed to create quotation: {}", e);
                Status::internal(format!("创建报价单失败: {}", e))
            })?;

        Ok(Response::new(CreateQuotationResponse {
            quotation: Some(quotation_to_proto(&quotation)),
        }))
    }

    #[instrument(skip(self, request), fields(quotation_id))]
    async fn get_quotation(
        &self,
        request: Request<GetQuotationRequest>,
    ) -> Result<Response<GetQuotationResponse>, Status> {
        let req = request.into_inner();
        info!("Getting quotation: {:?}", req.identifier);

        use api_contracts::generated::killer_sales_v1::get_quotation_request::Identifier as QuotationIdentifier;

        let quotation = match req.identifier {
            Some(QuotationIdentifier::Id(id)) => {
                let quotation_id = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("Invalid quotation ID"))?;
                self.get_quotation_by_id_handler
                    .handle(GetQuotationByIdQuery {
                        tenant_id: req.tenant_id,
                        id: QuotationId::from(quotation_id),
                    })
                    .await
                    .map_err(|e| Status::internal(e.to_string()))?
            }
            Some(QuotationIdentifier::QuotationNumber(number)) => {
                self.get_quotation_by_number_handler
                    .handle(GetQuotationByNumberQuery {
                        tenant_id: req.tenant_id,
                        quotation_number: QuotationNumber::new(number),
                    })
                    .await
                    .map_err(|e| Status::internal(e.to_string()))?
            }
            None => return Err(Status::invalid_argument("identifier is required")),
        };

        match quotation {
            Some(q) => Ok(Response::new(GetQuotationResponse {
                quotation: Some(quotation_to_proto(&q)),
            })),
            None => Err(Status::not_found("报价单不存在")),
        }
    }

    #[instrument(skip(self, request), fields(quotation_id))]
    async fn update_quotation(
        &self,
        request: Request<UpdateQuotationRequest>,
    ) -> Result<Response<UpdateQuotationResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Updating quotation: {}", req.id);

        let quotation_id = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("无效的报价单ID"))?;

        // 解析 FieldMask 获取要更新的字段
        let update_fields: Vec<String> = req
            .update_mask
            .map(|m| m.paths)
            .unwrap_or_default();

        // 构建更新数据
        let mut update_data = UpdateQuotationData::default();
        if let Some(ref quotation) = req.quotation {
            // 解析有效期
            if let Some(ref ts) = quotation.valid_from {
                update_data.valid_from = chrono::Utc
                    .timestamp_opt(ts.seconds, ts.nanos as u32)
                    .single()
                    .map(|dt| dt.naive_utc());
            }
            if let Some(ref ts) = quotation.valid_to {
                update_data.valid_to = chrono::Utc
                    .timestamp_opt(ts.seconds, ts.nanos as u32)
                    .single()
                    .map(|dt| dt.naive_utc());
            }
            // 客户参考号
            if !quotation.customer_reference.is_empty() {
                update_data.customer_reference = Some(quotation.customer_reference.clone());
            }
            // 售达方
            if let Some(ref party) = quotation.sold_to_party {
                update_data.sold_to_party_id = Uuid::parse_str(&party.business_partner_id).ok();
                update_data.sold_to_party_name = Some(party.name.clone());
            }
            // 送达方
            if let Some(ref party) = quotation.ship_to_party {
                update_data.ship_to_party_id = Uuid::parse_str(&party.business_partner_id).ok();
                update_data.ship_to_party_name = Some(party.name.clone());
            }
        }

        let command = UpdateQuotationCommand {
            tenant_id: req.tenant_id.clone(),
            quotation_id: QuotationId::from(quotation_id),
            expected_version: req.expected_version,
            update_fields,
            update_data,
            updated_by: user_id,
        };

        let quotation = self.update_quotation_handler.execute(command).await
            .map_err(|e| {
                error!("Failed to update quotation: {}", e);
                Status::internal(format!("更新报价单失败: {}", e))
            })?;

        Ok(Response::new(UpdateQuotationResponse {
            quotation: Some(quotation_to_proto(&quotation)),
        }))
    }

    #[instrument(skip(self, request))]
    async fn list_quotations(
        &self,
        request: Request<ListQuotationsRequest>,
    ) -> Result<Response<ListQuotationsResponse>, Status> {
        let req = request.into_inner();
        info!("Listing quotations, tenant: {}", req.tenant_id);

        use api_contracts::generated::killer_sales_v1 as proto;

        // 构建过滤器
        let filter = req.filter.map(|f| {
            let statuses = if f.statuses.is_empty() {
                None
            } else {
                Some(f.statuses.iter().filter_map(|s| {
                    proto::QuotationStatus::try_from(*s).ok().map(proto_to_quotation_status)
                }).collect())
            };

            ListQuotationsFilterInput {
                statuses,
                sales_organization: if f.sales_organization.is_empty() { None } else { Some(f.sales_organization) },
                sold_to_party_id: Uuid::parse_str(&f.sold_to_party_id).ok(),
                valid_from: None, // proto 使用 created_after
                valid_to: f.valid_to_before.as_ref().and_then(|ts| super::converters::timestamp_to_datetime(ts)),
                customer_reference: None, // proto 中没有此字段
            }
        });

        let pagination = req.pagination.as_ref().map(|p| QuotationPaginationInput {
            page: p.page.max(1) as u32,
            page_size: p.page_size.clamp(1, 100) as u32,
        }).unwrap_or_default();

        let query = ListQuotationsQuery {
            tenant_id: req.tenant_id,
            filter,
            pagination,
        };

        let page = self.list_quotations_handler.handle(query).await
            .map_err(|e| {
                error!("Failed to list quotations: {}", e);
                Status::internal(format!("查询报价单列表失败: {}", e))
            })?;

        Ok(Response::new(ListQuotationsResponse {
            quotations: page.items.iter().map(quotation_to_proto).collect(),
            pagination: Some(api_contracts::generated::killer_common_v1::PageResponse {
                total_count: page.total_count as i32,
                total_pages: page.total_pages as i32,
                current_page: page.current_page as i32,
                page_size: page.page_size as i32,
            }),
        }))
    }

    #[instrument(skip(self, request), fields(quotation_id))]
    async fn convert_quotation_to_order(
        &self,
        request: Request<ConvertQuotationToOrderRequest>,
    ) -> Result<Response<ConvertQuotationToOrderResponse>, Status> {
        let user_id = Self::extract_user_id(&request);
        let req = request.into_inner();
        info!("Converting quotation to order: {}", req.quotation_id);

        let quotation_id = Uuid::parse_str(&req.quotation_id)
            .map_err(|_| Status::invalid_argument("Invalid quotation_id"))?;

        // proto 中没有 order_type 字段，使用默认值
        let order_type = None;

        let command = ConvertQuotationToOrderCommand {
            tenant_id: req.tenant_id,
            quotation_id: QuotationId::from(quotation_id),
            order_type,
            converted_by: user_id,
        };

        let result = self.convert_quotation_handler.execute(command).await
            .map_err(|e| {
                error!("Failed to convert quotation to order: {}", e);
                Status::internal(format!("转换报价单失败: {}", e))
            })?;

        // 获取更新后的报价单
        let quotation = self.get_quotation_by_id_handler
            .handle(GetQuotationByIdQuery {
                tenant_id: result.sales_order.tenant_id().to_string(),
                id: result.quotation_id,
            })
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::internal("报价单不存在"))?;

        Ok(Response::new(ConvertQuotationToOrderResponse {
            sales_order: Some(sales_order_to_proto(&result.sales_order)),
            quotation: Some(quotation_to_proto(&quotation)),
        }))
    }

    // ========================================================================
    // ATP 检查
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn check_availability(
        &self,
        request: Request<CheckAvailabilityRequest>,
    ) -> Result<Response<CheckAvailabilityResponse>, Status> {
        let req = request.into_inner();
        info!("Checking availability for material: {} in plant: {}", req.material_id, req.plant);

        // 模拟 ATP 检查（实际应该调用库存/ATP 服务）
        // 这里返回模拟数据
        use rust_decimal::Decimal;

        let requested_qty = req.quantity
            .as_ref()
            .and_then(|q| q.value.parse::<Decimal>().ok())
            .unwrap_or(Decimal::ZERO);
        let unit = req.quantity
            .as_ref()
            .map(|q| q.unit.clone())
            .unwrap_or_else(|| "EA".to_string());

        // 模拟可用数量（假设有 80% 的请求数量可用）
        let available_qty = requested_qty * Decimal::new(80, 2);
        let is_available = available_qty >= requested_qty;

        // 模拟确认日期（如果数量不足，延迟 7 天）
        let confirmed_date = if is_available {
            req.requested_date.clone()
        } else {
            req.requested_date.as_ref().map(|ts| {
                prost_types::Timestamp {
                    seconds: ts.seconds + 7 * 24 * 60 * 60, // 加 7 天
                    nanos: ts.nanos,
                }
            })
        };

        // 构建可用性结果
        let availability_by_date = vec![
            api_contracts::generated::killer_sales_v1::AvailabilityResult {
                date: req.requested_date.clone(),
                available_quantity: Some(api_contracts::generated::killer_common_v1::Quantity {
                    value: available_qty.to_string(),
                    unit: unit.clone(),
                }),
                cumulative_quantity: Some(api_contracts::generated::killer_common_v1::Quantity {
                    value: available_qty.to_string(),
                    unit: unit.clone(),
                }),
            },
        ];

        // 如果请求检查替代工厂
        let alternative_plants = if req.check_alternative_plants {
            vec![
                api_contracts::generated::killer_sales_v1::AlternativePlantAvailability {
                    plant: "2000".to_string(),
                    plant_name: "备用工厂".to_string(),
                    available_quantity: Some(api_contracts::generated::killer_common_v1::Quantity {
                        value: requested_qty.to_string(),
                        unit: unit.clone(),
                    }),
                    available_date: req.requested_date.clone(),
                },
            ]
        } else {
            vec![]
        };

        Ok(Response::new(CheckAvailabilityResponse {
            is_available,
            confirmed_quantity: Some(api_contracts::generated::killer_common_v1::Quantity {
                value: available_qty.min(requested_qty).to_string(),
                unit: unit.clone(),
            }),
            confirmed_date,
            availability_by_date,
            alternative_plants,
        }))
    }
}
