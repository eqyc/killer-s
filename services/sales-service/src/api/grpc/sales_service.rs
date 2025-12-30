//! 销售服务 gRPC 实现
//!
//! 实现销售订单管理的 gRPC 服务端点。
//! 负责 Protobuf 消息与领域对象的转换。

use std::sync::Arc;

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
    ReleaseCreditBlockCommand, ReleaseCreditBlockHandler,
};
use crate::application::queries::{
    GetSalesOrderByIdQuery, GetSalesOrderByIdHandler,
    GetSalesOrderByNumberQuery, GetSalesOrderByNumberHandler,
    ListSalesOrdersQuery, ListSalesOrdersHandler, ListSalesOrdersFilter, PaginationInput,
};
use crate::domain::repositories::{OrderNumberGenerator, SalesOrderRepository};
use crate::domain::value_objects::{OrderNumber, SalesOrderId};

use super::converters::{create_request_to_command, sales_order_to_proto};

/// 销售服务 gRPC 实现
pub struct SalesServiceImpl {
    // 仓储（保留用于扩展）
    #[allow(dead_code)]
    repository: Arc<dyn SalesOrderRepository>,
    #[allow(dead_code)]
    order_number_generator: Arc<dyn OrderNumberGenerator>,

    // 命令处理器
    create_handler: CreateSalesOrderHandler,
    submit_handler: SubmitSalesOrderHandler,
    approve_handler: ApproveSalesOrderHandler,
    reject_handler: RejectSalesOrderHandler,
    cancel_handler: CancelSalesOrderHandler,
    add_item_handler: AddItemHandler,
    update_item_handler: UpdateItemQuantityHandler,
    remove_item_handler: RemoveItemHandler,
    release_credit_handler: ReleaseCreditBlockHandler,

    // 查询处理器
    get_by_id_handler: GetSalesOrderByIdHandler,
    get_by_number_handler: GetSalesOrderByNumberHandler,
    list_handler: ListSalesOrdersHandler,
}

impl SalesServiceImpl {
    /// 创建服务实例
    pub fn new(
        repository: Arc<dyn SalesOrderRepository>,
        order_number_generator: Arc<dyn OrderNumberGenerator>,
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
        let release_credit_handler = ReleaseCreditBlockHandler::new(repository.clone());

        // 创建查询处理器
        let get_by_id_handler = GetSalesOrderByIdHandler::new(repository.clone());
        let get_by_number_handler = GetSalesOrderByNumberHandler::new(repository.clone());
        let list_handler = ListSalesOrdersHandler::new(repository.clone());

        Self {
            repository,
            order_number_generator,
            create_handler,
            submit_handler,
            approve_handler,
            reject_handler,
            cancel_handler,
            add_item_handler,
            update_item_handler,
            remove_item_handler,
            release_credit_handler,
            get_by_id_handler,
            get_by_number_handler,
            list_handler,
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
        let req = request.into_inner();
        info!("Updating sales order: {}", req.id);

        // TODO: 实现订单更新逻辑
        Err(Status::unimplemented("update_sales_order not yet implemented"))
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
        let _req = request.into_inner();
        info!("Searching sales orders");

        // TODO: 实现订单搜索逻辑
        Err(Status::unimplemented("search_sales_orders not yet implemented"))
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
        let req = request.into_inner();
        info!("Rejecting item {} in order {}", req.item_id, req.order_id);

        // TODO: 实现拒绝行项目逻辑
        Err(Status::unimplemented("reject_sales_order_item not yet implemented"))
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
        let req = request.into_inner();
        info!("Checking credit for order: {}", req.order_id);

        // TODO: 实现信用检查逻辑
        Err(Status::unimplemented("check_credit not yet implemented"))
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
        let req = request.into_inner();
        info!("Recalculating pricing for order: {}", req.order_id);

        // TODO: 实现重新计算定价逻辑
        Err(Status::unimplemented("recalculate_pricing not yet implemented"))
    }

    #[instrument(skip(self, request))]
    async fn simulate_pricing(
        &self,
        request: Request<SimulatePricingRequest>,
    ) -> Result<Response<SimulatePricingResponse>, Status> {
        let _req = request.into_inner();
        info!("Simulating pricing");

        // TODO: 实现模拟定价逻辑
        Err(Status::unimplemented("simulate_pricing not yet implemented"))
    }

    // ========================================================================
    // 报价单
    // ========================================================================

    #[instrument(skip(self, request))]
    async fn create_quotation(
        &self,
        request: Request<CreateQuotationRequest>,
    ) -> Result<Response<CreateQuotationResponse>, Status> {
        let _req = request.into_inner();
        info!("Creating quotation");

        // TODO: 实现创建报价单逻辑
        Err(Status::unimplemented("create_quotation not yet implemented"))
    }

    #[instrument(skip(self, request), fields(quotation_id))]
    async fn get_quotation(
        &self,
        request: Request<GetQuotationRequest>,
    ) -> Result<Response<GetQuotationResponse>, Status> {
        let req = request.into_inner();
        info!("Getting quotation: {:?}", req.identifier);

        // TODO: 实现查询报价单逻辑
        Err(Status::unimplemented("get_quotation not yet implemented"))
    }

    #[instrument(skip(self, request), fields(quotation_id))]
    async fn update_quotation(
        &self,
        request: Request<UpdateQuotationRequest>,
    ) -> Result<Response<UpdateQuotationResponse>, Status> {
        let _req = request.into_inner();
        info!("Updating quotation");

        // TODO: 实现更新报价单逻辑
        Err(Status::unimplemented("update_quotation not yet implemented"))
    }

    #[instrument(skip(self, request))]
    async fn list_quotations(
        &self,
        request: Request<ListQuotationsRequest>,
    ) -> Result<Response<ListQuotationsResponse>, Status> {
        let req = request.into_inner();
        info!("Listing quotations, tenant: {}", req.tenant_id);

        // TODO: 实现报价单列表查询逻辑
        Err(Status::unimplemented("list_quotations not yet implemented"))
    }

    #[instrument(skip(self, request), fields(quotation_id))]
    async fn convert_quotation_to_order(
        &self,
        request: Request<ConvertQuotationToOrderRequest>,
    ) -> Result<Response<ConvertQuotationToOrderResponse>, Status> {
        let req = request.into_inner();
        info!("Converting quotation to order: {}", req.quotation_id);

        // TODO: 实现报价单转订单逻辑
        Err(Status::unimplemented("convert_quotation_to_order not yet implemented"))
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
        info!("Checking availability for material: {}", req.material_id);

        // TODO: 实现ATP检查逻辑
        Err(Status::unimplemented("check_availability not yet implemented"))
    }
}
