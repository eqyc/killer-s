// @generated
/// Generated client implementations.
pub mod scm_service_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    #[derive(Debug, Clone)]
    pub struct ScmServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl ScmServiceClient<tonic::transport::Channel> {
        /// Attempt to create a new client by connecting to a given endpoint.
        pub async fn connect<D>(dst: D) -> Result<Self, tonic::transport::Error>
        where
            D: TryInto<tonic::transport::Endpoint>,
            D::Error: Into<StdError>,
        {
            let conn = tonic::transport::Endpoint::new(dst)?.connect().await?;
            Ok(Self::new(conn))
        }
    }
    impl<T> ScmServiceClient<T>
    where
        T: tonic::client::GrpcService<tonic::body::BoxBody>,
        T::Error: Into<StdError>,
        T::ResponseBody: Body<Data = Bytes> + std::marker::Send + 'static,
        <T::ResponseBody as Body>::Error: Into<StdError> + std::marker::Send,
    {
        pub fn new(inner: T) -> Self {
            let inner = tonic::client::Grpc::new(inner);
            Self { inner }
        }
        pub fn with_origin(inner: T, origin: Uri) -> Self {
            let inner = tonic::client::Grpc::with_origin(inner, origin);
            Self { inner }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> ScmServiceClient<InterceptedService<T, F>>
        where
            F: tonic::service::Interceptor,
            T::ResponseBody: Default,
            T: tonic::codegen::Service<
                http::Request<tonic::body::BoxBody>,
                Response = http::Response<
                    <T as tonic::client::GrpcService<tonic::body::BoxBody>>::ResponseBody,
                >,
            >,
            <T as tonic::codegen::Service<
                http::Request<tonic::body::BoxBody>,
            >>::Error: Into<StdError> + std::marker::Send + std::marker::Sync,
        {
            ScmServiceClient::new(InterceptedService::new(inner, interceptor))
        }
        /// Compress requests with the given encoding.
        ///
        /// This requires the server to support it otherwise it might respond with an
        /// error.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.send_compressed(encoding);
            self
        }
        /// Enable decompressing responses.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.accept_compressed(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_decoding_message_size(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_encoding_message_size(limit);
            self
        }
        pub async fn create_demand_forecast(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateDemandForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDemandForecastResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateDemandForecast",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateDemandForecast"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_demand_forecast(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateDemandForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateDemandForecastResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/UpdateDemandForecast",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "UpdateDemandForecast"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_demand_forecast(
            &mut self,
            request: impl tonic::IntoRequest<super::GetDemandForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDemandForecastResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetDemandForecast",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "GetDemandForecast"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_demand_forecasts(
            &mut self,
            request: impl tonic::IntoRequest<super::ListDemandForecastsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListDemandForecastsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ListDemandForecasts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "ListDemandForecasts"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_statistical_forecast(
            &mut self,
            request: impl tonic::IntoRequest<super::RunStatisticalForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunStatisticalForecastResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunStatisticalForecast",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "RunStatisticalForecast"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_sop_plan(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSopPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSopPlanResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateSOPPlan",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "CreateSOPPlan"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_sop_simulation(
            &mut self,
            request: impl tonic::IntoRequest<super::RunSopSimulationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSopSimulationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunSOPSimulation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "RunSOPSimulation"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn approve_sop_plan(
            &mut self,
            request: impl tonic::IntoRequest<super::ApproveSopPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ApproveSopPlanResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ApproveSOPPlan",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "ApproveSOPPlan"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_sop_plan(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSopPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSopPlanResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetSOPPlan",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "GetSOPPlan"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_inventory_policy(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateInventoryPolicyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInventoryPolicyResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateInventoryPolicy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateInventoryPolicy"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_multi_echelon_inventory_optimization(
            &mut self,
            request: impl tonic::IntoRequest<
                super::RunMultiEchelonInventoryOptimizationRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::RunMultiEchelonInventoryOptimizationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunMultiEchelonInventoryOptimization",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "RunMultiEchelonInventoryOptimization",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_safety_stock_recommendation(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSafetyStockRecommendationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSafetyStockRecommendationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetSafetyStockRecommendation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "GetSafetyStockRecommendation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_supply_planning_heuristic(
            &mut self,
            request: impl tonic::IntoRequest<super::RunSupplyPlanningHeuristicRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSupplyPlanningHeuristicResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunSupplyPlanningHeuristic",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "RunSupplyPlanningHeuristic",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_supply_planning_optimizer(
            &mut self,
            request: impl tonic::IntoRequest<super::RunSupplyPlanningOptimizerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSupplyPlanningOptimizerResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunSupplyPlanningOptimizer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "RunSupplyPlanningOptimizer",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_planned_order(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPlannedOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPlannedOrderResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetPlannedOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "GetPlannedOrder"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_planned_orders(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPlannedOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPlannedOrdersResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ListPlannedOrders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "ListPlannedOrders"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn check_availability(
            &mut self,
            request: impl tonic::IntoRequest<super::CheckAvailabilityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckAvailabilityResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CheckAvailability",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CheckAvailability"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn perform_alternative_based_confirmation(
            &mut self,
            request: impl tonic::IntoRequest<
                super::PerformAlternativeBasedConfirmationRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::PerformAlternativeBasedConfirmationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/PerformAlternativeBasedConfirmation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "PerformAlternativeBasedConfirmation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_supply_assignment_run(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSupplyAssignmentRunRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSupplyAssignmentRunResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateSupplyAssignmentRun",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "CreateSupplyAssignmentRun",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_supplier_collaboration(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSupplierCollaborationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSupplierCollaborationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateSupplierCollaboration",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "CreateSupplierCollaboration",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn confirm_supplier_commitment(
            &mut self,
            request: impl tonic::IntoRequest<super::ConfirmSupplierCommitmentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmSupplierCommitmentResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ConfirmSupplierCommitment",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "ConfirmSupplierCommitment",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_supply_chain_alert(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSupplyChainAlertRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSupplyChainAlertResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetSupplyChainAlert",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "GetSupplyChainAlert"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_supply_chain_alerts(
            &mut self,
            request: impl tonic::IntoRequest<super::ListSupplyChainAlertsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSupplyChainAlertsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ListSupplyChainAlerts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "ListSupplyChainAlerts"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_network_node(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateNetworkNodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNetworkNodeResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateNetworkNode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateNetworkNode"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_network_node(
            &mut self,
            request: impl tonic::IntoRequest<super::GetNetworkNodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetNetworkNodeResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetNetworkNode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "GetNetworkNode"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_network_nodes(
            &mut self,
            request: impl tonic::IntoRequest<super::ListNetworkNodesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListNetworkNodesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ListNetworkNodes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "ListNetworkNodes"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_network_lane(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateNetworkLaneRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNetworkLaneResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateNetworkLane",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateNetworkLane"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_network_lane(
            &mut self,
            request: impl tonic::IntoRequest<super::GetNetworkLaneRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetNetworkLaneResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetNetworkLane",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "GetNetworkLane"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_network_lanes(
            &mut self,
            request: impl tonic::IntoRequest<super::ListNetworkLanesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListNetworkLanesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ListNetworkLanes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "ListNetworkLanes"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_multi_level_bom(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateMultiLevelBomRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMultiLevelBomResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateMultiLevelBOM",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateMultiLevelBOM"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn explode_bom(
            &mut self,
            request: impl tonic::IntoRequest<super::ExplodeBomRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExplodeBomResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ExplodeBOM",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "ExplodeBOM"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_constrained_planning(
            &mut self,
            request: impl tonic::IntoRequest<super::RunConstrainedPlanningRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunConstrainedPlanningResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunConstrainedPlanning",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "RunConstrainedPlanning"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_ddmrp_buffer(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateDdmrpBufferRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDdmrpBufferResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateDDMRPBuffer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateDDMRPBuffer"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn adjust_ddmrp_buffer(
            &mut self,
            request: impl tonic::IntoRequest<super::AdjustDdmrpBufferRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AdjustDdmrpBufferResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/AdjustDDMRPBuffer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "AdjustDDMRPBuffer"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_ddmrp_buffer(
            &mut self,
            request: impl tonic::IntoRequest<super::GetDdmrpBufferRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDdmrpBufferResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetDDMRPBuffer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "GetDDMRPBuffer"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_alert_rule(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateAlertRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateAlertRuleResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateAlertRule",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "CreateAlertRule"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_alert_rule(
            &mut self,
            request: impl tonic::IntoRequest<super::GetAlertRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAlertRuleResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetAlertRule",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "GetAlertRule"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_alert_rules(
            &mut self,
            request: impl tonic::IntoRequest<super::ListAlertRulesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListAlertRulesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ListAlertRules",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "ListAlertRules"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_supply_chain_kpi(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSupplyChainKpiRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSupplyChainKpiResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetSupplyChainKPI",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "GetSupplyChainKPI"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_what_if_scenario(
            &mut self,
            request: impl tonic::IntoRequest<super::RunWhatIfScenarioRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunWhatIfScenarioResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunWhatIfScenario",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "RunWhatIfScenario"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_vmi_collaboration(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateVmiCollaborationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVmiCollaborationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateVMICollaboration",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "CreateVMICollaboration"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn share_forecast_with_supplier(
            &mut self,
            request: impl tonic::IntoRequest<super::ShareForecastWithSupplierRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ShareForecastWithSupplierResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/ShareForecastWithSupplier",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "ShareForecastWithSupplier",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_customer_collaboration(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateCustomerCollaborationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCustomerCollaborationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CreateCustomerCollaboration",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "CreateCustomerCollaboration",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_sustainability_optimization(
            &mut self,
            request: impl tonic::IntoRequest<super::RunSustainabilityOptimizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSustainabilityOptimizationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunSustainabilityOptimization",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "RunSustainabilityOptimization",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_carbon_footprint(
            &mut self,
            request: impl tonic::IntoRequest<super::GetCarbonFootprintRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCarbonFootprintResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/GetCarbonFootprint",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.scm.v1.SCMService", "GetCarbonFootprint"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn integrate_with_edi(
            &mut self,
            request: impl tonic::IntoRequest<super::IntegrateWithEdiRequest>,
        ) -> std::result::Result<
            tonic::Response<super::IntegrateWithEdiResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/IntegrateWithEDI",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.scm.v1.SCMService", "IntegrateWithEDI"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn calculate_forecast_accuracy(
            &mut self,
            request: impl tonic::IntoRequest<super::CalculateForecastAccuracyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CalculateForecastAccuracyResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/CalculateForecastAccuracy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "CalculateForecastAccuracy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_promotion_decomposition(
            &mut self,
            request: impl tonic::IntoRequest<super::RunPromotionDecompositionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunPromotionDecompositionResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunPromotionDecomposition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "RunPromotionDecomposition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_network_design_optimization(
            &mut self,
            request: impl tonic::IntoRequest<super::RunNetworkDesignOptimizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunNetworkDesignOptimizationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.scm.v1.SCMService/RunNetworkDesignOptimization",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.scm.v1.SCMService",
                        "RunNetworkDesignOptimization",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod scm_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with ScmServiceServer.
    #[async_trait]
    pub trait ScmService: std::marker::Send + std::marker::Sync + 'static {
        async fn create_demand_forecast(
            &self,
            request: tonic::Request<super::CreateDemandForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDemandForecastResponse>,
            tonic::Status,
        >;
        async fn update_demand_forecast(
            &self,
            request: tonic::Request<super::UpdateDemandForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateDemandForecastResponse>,
            tonic::Status,
        >;
        async fn get_demand_forecast(
            &self,
            request: tonic::Request<super::GetDemandForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDemandForecastResponse>,
            tonic::Status,
        >;
        async fn list_demand_forecasts(
            &self,
            request: tonic::Request<super::ListDemandForecastsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListDemandForecastsResponse>,
            tonic::Status,
        >;
        async fn run_statistical_forecast(
            &self,
            request: tonic::Request<super::RunStatisticalForecastRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunStatisticalForecastResponse>,
            tonic::Status,
        >;
        async fn create_sop_plan(
            &self,
            request: tonic::Request<super::CreateSopPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSopPlanResponse>,
            tonic::Status,
        >;
        async fn run_sop_simulation(
            &self,
            request: tonic::Request<super::RunSopSimulationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSopSimulationResponse>,
            tonic::Status,
        >;
        async fn approve_sop_plan(
            &self,
            request: tonic::Request<super::ApproveSopPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ApproveSopPlanResponse>,
            tonic::Status,
        >;
        async fn get_sop_plan(
            &self,
            request: tonic::Request<super::GetSopPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSopPlanResponse>,
            tonic::Status,
        >;
        async fn create_inventory_policy(
            &self,
            request: tonic::Request<super::CreateInventoryPolicyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInventoryPolicyResponse>,
            tonic::Status,
        >;
        async fn run_multi_echelon_inventory_optimization(
            &self,
            request: tonic::Request<super::RunMultiEchelonInventoryOptimizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunMultiEchelonInventoryOptimizationResponse>,
            tonic::Status,
        >;
        async fn get_safety_stock_recommendation(
            &self,
            request: tonic::Request<super::GetSafetyStockRecommendationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSafetyStockRecommendationResponse>,
            tonic::Status,
        >;
        async fn run_supply_planning_heuristic(
            &self,
            request: tonic::Request<super::RunSupplyPlanningHeuristicRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSupplyPlanningHeuristicResponse>,
            tonic::Status,
        >;
        async fn run_supply_planning_optimizer(
            &self,
            request: tonic::Request<super::RunSupplyPlanningOptimizerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSupplyPlanningOptimizerResponse>,
            tonic::Status,
        >;
        async fn get_planned_order(
            &self,
            request: tonic::Request<super::GetPlannedOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPlannedOrderResponse>,
            tonic::Status,
        >;
        async fn list_planned_orders(
            &self,
            request: tonic::Request<super::ListPlannedOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPlannedOrdersResponse>,
            tonic::Status,
        >;
        async fn check_availability(
            &self,
            request: tonic::Request<super::CheckAvailabilityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckAvailabilityResponse>,
            tonic::Status,
        >;
        async fn perform_alternative_based_confirmation(
            &self,
            request: tonic::Request<super::PerformAlternativeBasedConfirmationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PerformAlternativeBasedConfirmationResponse>,
            tonic::Status,
        >;
        async fn create_supply_assignment_run(
            &self,
            request: tonic::Request<super::CreateSupplyAssignmentRunRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSupplyAssignmentRunResponse>,
            tonic::Status,
        >;
        async fn create_supplier_collaboration(
            &self,
            request: tonic::Request<super::CreateSupplierCollaborationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSupplierCollaborationResponse>,
            tonic::Status,
        >;
        async fn confirm_supplier_commitment(
            &self,
            request: tonic::Request<super::ConfirmSupplierCommitmentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmSupplierCommitmentResponse>,
            tonic::Status,
        >;
        async fn get_supply_chain_alert(
            &self,
            request: tonic::Request<super::GetSupplyChainAlertRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSupplyChainAlertResponse>,
            tonic::Status,
        >;
        async fn list_supply_chain_alerts(
            &self,
            request: tonic::Request<super::ListSupplyChainAlertsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSupplyChainAlertsResponse>,
            tonic::Status,
        >;
        async fn create_network_node(
            &self,
            request: tonic::Request<super::CreateNetworkNodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNetworkNodeResponse>,
            tonic::Status,
        >;
        async fn get_network_node(
            &self,
            request: tonic::Request<super::GetNetworkNodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetNetworkNodeResponse>,
            tonic::Status,
        >;
        async fn list_network_nodes(
            &self,
            request: tonic::Request<super::ListNetworkNodesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListNetworkNodesResponse>,
            tonic::Status,
        >;
        async fn create_network_lane(
            &self,
            request: tonic::Request<super::CreateNetworkLaneRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNetworkLaneResponse>,
            tonic::Status,
        >;
        async fn get_network_lane(
            &self,
            request: tonic::Request<super::GetNetworkLaneRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetNetworkLaneResponse>,
            tonic::Status,
        >;
        async fn list_network_lanes(
            &self,
            request: tonic::Request<super::ListNetworkLanesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListNetworkLanesResponse>,
            tonic::Status,
        >;
        async fn create_multi_level_bom(
            &self,
            request: tonic::Request<super::CreateMultiLevelBomRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMultiLevelBomResponse>,
            tonic::Status,
        >;
        async fn explode_bom(
            &self,
            request: tonic::Request<super::ExplodeBomRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExplodeBomResponse>,
            tonic::Status,
        >;
        async fn run_constrained_planning(
            &self,
            request: tonic::Request<super::RunConstrainedPlanningRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunConstrainedPlanningResponse>,
            tonic::Status,
        >;
        async fn create_ddmrp_buffer(
            &self,
            request: tonic::Request<super::CreateDdmrpBufferRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDdmrpBufferResponse>,
            tonic::Status,
        >;
        async fn adjust_ddmrp_buffer(
            &self,
            request: tonic::Request<super::AdjustDdmrpBufferRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AdjustDdmrpBufferResponse>,
            tonic::Status,
        >;
        async fn get_ddmrp_buffer(
            &self,
            request: tonic::Request<super::GetDdmrpBufferRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDdmrpBufferResponse>,
            tonic::Status,
        >;
        async fn create_alert_rule(
            &self,
            request: tonic::Request<super::CreateAlertRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateAlertRuleResponse>,
            tonic::Status,
        >;
        async fn get_alert_rule(
            &self,
            request: tonic::Request<super::GetAlertRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAlertRuleResponse>,
            tonic::Status,
        >;
        async fn list_alert_rules(
            &self,
            request: tonic::Request<super::ListAlertRulesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListAlertRulesResponse>,
            tonic::Status,
        >;
        async fn get_supply_chain_kpi(
            &self,
            request: tonic::Request<super::GetSupplyChainKpiRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSupplyChainKpiResponse>,
            tonic::Status,
        >;
        async fn run_what_if_scenario(
            &self,
            request: tonic::Request<super::RunWhatIfScenarioRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunWhatIfScenarioResponse>,
            tonic::Status,
        >;
        async fn create_vmi_collaboration(
            &self,
            request: tonic::Request<super::CreateVmiCollaborationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVmiCollaborationResponse>,
            tonic::Status,
        >;
        async fn share_forecast_with_supplier(
            &self,
            request: tonic::Request<super::ShareForecastWithSupplierRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ShareForecastWithSupplierResponse>,
            tonic::Status,
        >;
        async fn create_customer_collaboration(
            &self,
            request: tonic::Request<super::CreateCustomerCollaborationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCustomerCollaborationResponse>,
            tonic::Status,
        >;
        async fn run_sustainability_optimization(
            &self,
            request: tonic::Request<super::RunSustainabilityOptimizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSustainabilityOptimizationResponse>,
            tonic::Status,
        >;
        async fn get_carbon_footprint(
            &self,
            request: tonic::Request<super::GetCarbonFootprintRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCarbonFootprintResponse>,
            tonic::Status,
        >;
        async fn integrate_with_edi(
            &self,
            request: tonic::Request<super::IntegrateWithEdiRequest>,
        ) -> std::result::Result<
            tonic::Response<super::IntegrateWithEdiResponse>,
            tonic::Status,
        >;
        async fn calculate_forecast_accuracy(
            &self,
            request: tonic::Request<super::CalculateForecastAccuracyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CalculateForecastAccuracyResponse>,
            tonic::Status,
        >;
        async fn run_promotion_decomposition(
            &self,
            request: tonic::Request<super::RunPromotionDecompositionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunPromotionDecompositionResponse>,
            tonic::Status,
        >;
        async fn run_network_design_optimization(
            &self,
            request: tonic::Request<super::RunNetworkDesignOptimizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunNetworkDesignOptimizationResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct ScmServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> ScmServiceServer<T> {
        pub fn new(inner: T) -> Self {
            Self::from_arc(Arc::new(inner))
        }
        pub fn from_arc(inner: Arc<T>) -> Self {
            Self {
                inner,
                accept_compression_encodings: Default::default(),
                send_compression_encodings: Default::default(),
                max_decoding_message_size: None,
                max_encoding_message_size: None,
            }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> InterceptedService<Self, F>
        where
            F: tonic::service::Interceptor,
        {
            InterceptedService::new(Self::new(inner), interceptor)
        }
        /// Enable decompressing requests with the given encoding.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.accept_compression_encodings.enable(encoding);
            self
        }
        /// Compress responses with the given encoding, if the client supports it.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.send_compression_encodings.enable(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.max_decoding_message_size = Some(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.max_encoding_message_size = Some(limit);
            self
        }
    }
    impl<T, B> tonic::codegen::Service<http::Request<B>> for ScmServiceServer<T>
    where
        T: ScmService,
        B: Body + std::marker::Send + 'static,
        B::Error: Into<StdError> + std::marker::Send + 'static,
    {
        type Response = http::Response<tonic::body::BoxBody>;
        type Error = std::convert::Infallible;
        type Future = BoxFuture<Self::Response, Self::Error>;
        fn poll_ready(
            &mut self,
            _cx: &mut Context<'_>,
        ) -> Poll<std::result::Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }
        fn call(&mut self, req: http::Request<B>) -> Self::Future {
            match req.uri().path() {
                "/killer.scm.v1.SCMService/CreateDemandForecast" => {
                    #[allow(non_camel_case_types)]
                    struct CreateDemandForecastSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateDemandForecastRequest>
                    for CreateDemandForecastSvc<T> {
                        type Response = super::CreateDemandForecastResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateDemandForecastRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_demand_forecast(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateDemandForecastSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/UpdateDemandForecast" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateDemandForecastSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::UpdateDemandForecastRequest>
                    for UpdateDemandForecastSvc<T> {
                        type Response = super::UpdateDemandForecastResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateDemandForecastRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::update_demand_forecast(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UpdateDemandForecastSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetDemandForecast" => {
                    #[allow(non_camel_case_types)]
                    struct GetDemandForecastSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetDemandForecastRequest>
                    for GetDemandForecastSvc<T> {
                        type Response = super::GetDemandForecastResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetDemandForecastRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_demand_forecast(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetDemandForecastSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ListDemandForecasts" => {
                    #[allow(non_camel_case_types)]
                    struct ListDemandForecastsSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ListDemandForecastsRequest>
                    for ListDemandForecastsSvc<T> {
                        type Response = super::ListDemandForecastsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListDemandForecastsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::list_demand_forecasts(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListDemandForecastsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunStatisticalForecast" => {
                    #[allow(non_camel_case_types)]
                    struct RunStatisticalForecastSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::RunStatisticalForecastRequest>
                    for RunStatisticalForecastSvc<T> {
                        type Response = super::RunStatisticalForecastResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunStatisticalForecastRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_statistical_forecast(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunStatisticalForecastSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateSOPPlan" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSOPPlanSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateSopPlanRequest>
                    for CreateSOPPlanSvc<T> {
                        type Response = super::CreateSopPlanResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateSopPlanRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_sop_plan(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateSOPPlanSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunSOPSimulation" => {
                    #[allow(non_camel_case_types)]
                    struct RunSOPSimulationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::RunSopSimulationRequest>
                    for RunSOPSimulationSvc<T> {
                        type Response = super::RunSopSimulationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunSopSimulationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_sop_simulation(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunSOPSimulationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ApproveSOPPlan" => {
                    #[allow(non_camel_case_types)]
                    struct ApproveSOPPlanSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ApproveSopPlanRequest>
                    for ApproveSOPPlanSvc<T> {
                        type Response = super::ApproveSopPlanResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ApproveSopPlanRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::approve_sop_plan(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ApproveSOPPlanSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetSOPPlan" => {
                    #[allow(non_camel_case_types)]
                    struct GetSOPPlanSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetSopPlanRequest>
                    for GetSOPPlanSvc<T> {
                        type Response = super::GetSopPlanResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSopPlanRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_sop_plan(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetSOPPlanSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateInventoryPolicy" => {
                    #[allow(non_camel_case_types)]
                    struct CreateInventoryPolicySvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateInventoryPolicyRequest>
                    for CreateInventoryPolicySvc<T> {
                        type Response = super::CreateInventoryPolicyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateInventoryPolicyRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_inventory_policy(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateInventoryPolicySvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunMultiEchelonInventoryOptimization" => {
                    #[allow(non_camel_case_types)]
                    struct RunMultiEchelonInventoryOptimizationSvc<T: ScmService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::RunMultiEchelonInventoryOptimizationRequest,
                    > for RunMultiEchelonInventoryOptimizationSvc<T> {
                        type Response = super::RunMultiEchelonInventoryOptimizationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunMultiEchelonInventoryOptimizationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_multi_echelon_inventory_optimization(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunMultiEchelonInventoryOptimizationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetSafetyStockRecommendation" => {
                    #[allow(non_camel_case_types)]
                    struct GetSafetyStockRecommendationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::GetSafetyStockRecommendationRequest,
                    > for GetSafetyStockRecommendationSvc<T> {
                        type Response = super::GetSafetyStockRecommendationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetSafetyStockRecommendationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_safety_stock_recommendation(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetSafetyStockRecommendationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunSupplyPlanningHeuristic" => {
                    #[allow(non_camel_case_types)]
                    struct RunSupplyPlanningHeuristicSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::RunSupplyPlanningHeuristicRequest,
                    > for RunSupplyPlanningHeuristicSvc<T> {
                        type Response = super::RunSupplyPlanningHeuristicResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunSupplyPlanningHeuristicRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_supply_planning_heuristic(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunSupplyPlanningHeuristicSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunSupplyPlanningOptimizer" => {
                    #[allow(non_camel_case_types)]
                    struct RunSupplyPlanningOptimizerSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::RunSupplyPlanningOptimizerRequest,
                    > for RunSupplyPlanningOptimizerSvc<T> {
                        type Response = super::RunSupplyPlanningOptimizerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunSupplyPlanningOptimizerRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_supply_planning_optimizer(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunSupplyPlanningOptimizerSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetPlannedOrder" => {
                    #[allow(non_camel_case_types)]
                    struct GetPlannedOrderSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetPlannedOrderRequest>
                    for GetPlannedOrderSvc<T> {
                        type Response = super::GetPlannedOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPlannedOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_planned_order(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetPlannedOrderSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ListPlannedOrders" => {
                    #[allow(non_camel_case_types)]
                    struct ListPlannedOrdersSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ListPlannedOrdersRequest>
                    for ListPlannedOrdersSvc<T> {
                        type Response = super::ListPlannedOrdersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPlannedOrdersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::list_planned_orders(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListPlannedOrdersSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CheckAvailability" => {
                    #[allow(non_camel_case_types)]
                    struct CheckAvailabilitySvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CheckAvailabilityRequest>
                    for CheckAvailabilitySvc<T> {
                        type Response = super::CheckAvailabilityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CheckAvailabilityRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::check_availability(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CheckAvailabilitySvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/PerformAlternativeBasedConfirmation" => {
                    #[allow(non_camel_case_types)]
                    struct PerformAlternativeBasedConfirmationSvc<T: ScmService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::PerformAlternativeBasedConfirmationRequest,
                    > for PerformAlternativeBasedConfirmationSvc<T> {
                        type Response = super::PerformAlternativeBasedConfirmationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::PerformAlternativeBasedConfirmationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::perform_alternative_based_confirmation(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = PerformAlternativeBasedConfirmationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateSupplyAssignmentRun" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSupplyAssignmentRunSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::CreateSupplyAssignmentRunRequest,
                    > for CreateSupplyAssignmentRunSvc<T> {
                        type Response = super::CreateSupplyAssignmentRunResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateSupplyAssignmentRunRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_supply_assignment_run(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateSupplyAssignmentRunSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateSupplierCollaboration" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSupplierCollaborationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::CreateSupplierCollaborationRequest,
                    > for CreateSupplierCollaborationSvc<T> {
                        type Response = super::CreateSupplierCollaborationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateSupplierCollaborationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_supplier_collaboration(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateSupplierCollaborationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ConfirmSupplierCommitment" => {
                    #[allow(non_camel_case_types)]
                    struct ConfirmSupplierCommitmentSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::ConfirmSupplierCommitmentRequest,
                    > for ConfirmSupplierCommitmentSvc<T> {
                        type Response = super::ConfirmSupplierCommitmentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ConfirmSupplierCommitmentRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::confirm_supplier_commitment(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ConfirmSupplierCommitmentSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetSupplyChainAlert" => {
                    #[allow(non_camel_case_types)]
                    struct GetSupplyChainAlertSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetSupplyChainAlertRequest>
                    for GetSupplyChainAlertSvc<T> {
                        type Response = super::GetSupplyChainAlertResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSupplyChainAlertRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_supply_chain_alert(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetSupplyChainAlertSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ListSupplyChainAlerts" => {
                    #[allow(non_camel_case_types)]
                    struct ListSupplyChainAlertsSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ListSupplyChainAlertsRequest>
                    for ListSupplyChainAlertsSvc<T> {
                        type Response = super::ListSupplyChainAlertsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListSupplyChainAlertsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::list_supply_chain_alerts(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListSupplyChainAlertsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateNetworkNode" => {
                    #[allow(non_camel_case_types)]
                    struct CreateNetworkNodeSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateNetworkNodeRequest>
                    for CreateNetworkNodeSvc<T> {
                        type Response = super::CreateNetworkNodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateNetworkNodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_network_node(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateNetworkNodeSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetNetworkNode" => {
                    #[allow(non_camel_case_types)]
                    struct GetNetworkNodeSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetNetworkNodeRequest>
                    for GetNetworkNodeSvc<T> {
                        type Response = super::GetNetworkNodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetNetworkNodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_network_node(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetNetworkNodeSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ListNetworkNodes" => {
                    #[allow(non_camel_case_types)]
                    struct ListNetworkNodesSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ListNetworkNodesRequest>
                    for ListNetworkNodesSvc<T> {
                        type Response = super::ListNetworkNodesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListNetworkNodesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::list_network_nodes(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListNetworkNodesSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateNetworkLane" => {
                    #[allow(non_camel_case_types)]
                    struct CreateNetworkLaneSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateNetworkLaneRequest>
                    for CreateNetworkLaneSvc<T> {
                        type Response = super::CreateNetworkLaneResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateNetworkLaneRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_network_lane(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateNetworkLaneSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetNetworkLane" => {
                    #[allow(non_camel_case_types)]
                    struct GetNetworkLaneSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetNetworkLaneRequest>
                    for GetNetworkLaneSvc<T> {
                        type Response = super::GetNetworkLaneResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetNetworkLaneRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_network_lane(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetNetworkLaneSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ListNetworkLanes" => {
                    #[allow(non_camel_case_types)]
                    struct ListNetworkLanesSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ListNetworkLanesRequest>
                    for ListNetworkLanesSvc<T> {
                        type Response = super::ListNetworkLanesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListNetworkLanesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::list_network_lanes(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListNetworkLanesSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateMultiLevelBOM" => {
                    #[allow(non_camel_case_types)]
                    struct CreateMultiLevelBOMSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateMultiLevelBomRequest>
                    for CreateMultiLevelBOMSvc<T> {
                        type Response = super::CreateMultiLevelBomResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateMultiLevelBomRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_multi_level_bom(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateMultiLevelBOMSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ExplodeBOM" => {
                    #[allow(non_camel_case_types)]
                    struct ExplodeBOMSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ExplodeBomRequest>
                    for ExplodeBOMSvc<T> {
                        type Response = super::ExplodeBomResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ExplodeBomRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::explode_bom(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ExplodeBOMSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunConstrainedPlanning" => {
                    #[allow(non_camel_case_types)]
                    struct RunConstrainedPlanningSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::RunConstrainedPlanningRequest>
                    for RunConstrainedPlanningSvc<T> {
                        type Response = super::RunConstrainedPlanningResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunConstrainedPlanningRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_constrained_planning(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunConstrainedPlanningSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateDDMRPBuffer" => {
                    #[allow(non_camel_case_types)]
                    struct CreateDDMRPBufferSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateDdmrpBufferRequest>
                    for CreateDDMRPBufferSvc<T> {
                        type Response = super::CreateDdmrpBufferResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateDdmrpBufferRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_ddmrp_buffer(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateDDMRPBufferSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/AdjustDDMRPBuffer" => {
                    #[allow(non_camel_case_types)]
                    struct AdjustDDMRPBufferSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::AdjustDdmrpBufferRequest>
                    for AdjustDDMRPBufferSvc<T> {
                        type Response = super::AdjustDdmrpBufferResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::AdjustDdmrpBufferRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::adjust_ddmrp_buffer(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = AdjustDDMRPBufferSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetDDMRPBuffer" => {
                    #[allow(non_camel_case_types)]
                    struct GetDDMRPBufferSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetDdmrpBufferRequest>
                    for GetDDMRPBufferSvc<T> {
                        type Response = super::GetDdmrpBufferResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetDdmrpBufferRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_ddmrp_buffer(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetDDMRPBufferSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateAlertRule" => {
                    #[allow(non_camel_case_types)]
                    struct CreateAlertRuleSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateAlertRuleRequest>
                    for CreateAlertRuleSvc<T> {
                        type Response = super::CreateAlertRuleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateAlertRuleRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_alert_rule(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateAlertRuleSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetAlertRule" => {
                    #[allow(non_camel_case_types)]
                    struct GetAlertRuleSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetAlertRuleRequest>
                    for GetAlertRuleSvc<T> {
                        type Response = super::GetAlertRuleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetAlertRuleRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_alert_rule(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetAlertRuleSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ListAlertRules" => {
                    #[allow(non_camel_case_types)]
                    struct ListAlertRulesSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::ListAlertRulesRequest>
                    for ListAlertRulesSvc<T> {
                        type Response = super::ListAlertRulesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListAlertRulesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::list_alert_rules(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListAlertRulesSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetSupplyChainKPI" => {
                    #[allow(non_camel_case_types)]
                    struct GetSupplyChainKPISvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetSupplyChainKpiRequest>
                    for GetSupplyChainKPISvc<T> {
                        type Response = super::GetSupplyChainKpiResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSupplyChainKpiRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_supply_chain_kpi(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetSupplyChainKPISvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunWhatIfScenario" => {
                    #[allow(non_camel_case_types)]
                    struct RunWhatIfScenarioSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::RunWhatIfScenarioRequest>
                    for RunWhatIfScenarioSvc<T> {
                        type Response = super::RunWhatIfScenarioResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunWhatIfScenarioRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_what_if_scenario(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunWhatIfScenarioSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateVMICollaboration" => {
                    #[allow(non_camel_case_types)]
                    struct CreateVMICollaborationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::CreateVmiCollaborationRequest>
                    for CreateVMICollaborationSvc<T> {
                        type Response = super::CreateVmiCollaborationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateVmiCollaborationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_vmi_collaboration(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateVMICollaborationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/ShareForecastWithSupplier" => {
                    #[allow(non_camel_case_types)]
                    struct ShareForecastWithSupplierSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::ShareForecastWithSupplierRequest,
                    > for ShareForecastWithSupplierSvc<T> {
                        type Response = super::ShareForecastWithSupplierResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ShareForecastWithSupplierRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::share_forecast_with_supplier(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ShareForecastWithSupplierSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CreateCustomerCollaboration" => {
                    #[allow(non_camel_case_types)]
                    struct CreateCustomerCollaborationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::CreateCustomerCollaborationRequest,
                    > for CreateCustomerCollaborationSvc<T> {
                        type Response = super::CreateCustomerCollaborationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateCustomerCollaborationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::create_customer_collaboration(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateCustomerCollaborationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunSustainabilityOptimization" => {
                    #[allow(non_camel_case_types)]
                    struct RunSustainabilityOptimizationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::RunSustainabilityOptimizationRequest,
                    > for RunSustainabilityOptimizationSvc<T> {
                        type Response = super::RunSustainabilityOptimizationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunSustainabilityOptimizationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_sustainability_optimization(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunSustainabilityOptimizationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/GetCarbonFootprint" => {
                    #[allow(non_camel_case_types)]
                    struct GetCarbonFootprintSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::GetCarbonFootprintRequest>
                    for GetCarbonFootprintSvc<T> {
                        type Response = super::GetCarbonFootprintResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetCarbonFootprintRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::get_carbon_footprint(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetCarbonFootprintSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/IntegrateWithEDI" => {
                    #[allow(non_camel_case_types)]
                    struct IntegrateWithEDISvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<super::IntegrateWithEdiRequest>
                    for IntegrateWithEDISvc<T> {
                        type Response = super::IntegrateWithEdiResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::IntegrateWithEdiRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::integrate_with_edi(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = IntegrateWithEDISvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/CalculateForecastAccuracy" => {
                    #[allow(non_camel_case_types)]
                    struct CalculateForecastAccuracySvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::CalculateForecastAccuracyRequest,
                    > for CalculateForecastAccuracySvc<T> {
                        type Response = super::CalculateForecastAccuracyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CalculateForecastAccuracyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::calculate_forecast_accuracy(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CalculateForecastAccuracySvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunPromotionDecomposition" => {
                    #[allow(non_camel_case_types)]
                    struct RunPromotionDecompositionSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::RunPromotionDecompositionRequest,
                    > for RunPromotionDecompositionSvc<T> {
                        type Response = super::RunPromotionDecompositionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunPromotionDecompositionRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_promotion_decomposition(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunPromotionDecompositionSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.scm.v1.SCMService/RunNetworkDesignOptimization" => {
                    #[allow(non_camel_case_types)]
                    struct RunNetworkDesignOptimizationSvc<T: ScmService>(pub Arc<T>);
                    impl<
                        T: ScmService,
                    > tonic::server::UnaryService<
                        super::RunNetworkDesignOptimizationRequest,
                    > for RunNetworkDesignOptimizationSvc<T> {
                        type Response = super::RunNetworkDesignOptimizationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunNetworkDesignOptimizationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as ScmService>::run_network_design_optimization(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RunNetworkDesignOptimizationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                _ => {
                    Box::pin(async move {
                        let mut response = http::Response::new(empty_body());
                        let headers = response.headers_mut();
                        headers
                            .insert(
                                tonic::Status::GRPC_STATUS,
                                (tonic::Code::Unimplemented as i32).into(),
                            );
                        headers
                            .insert(
                                http::header::CONTENT_TYPE,
                                tonic::metadata::GRPC_CONTENT_TYPE,
                            );
                        Ok(response)
                    })
                }
            }
        }
    }
    impl<T> Clone for ScmServiceServer<T> {
        fn clone(&self) -> Self {
            let inner = self.inner.clone();
            Self {
                inner,
                accept_compression_encodings: self.accept_compression_encodings,
                send_compression_encodings: self.send_compression_encodings,
                max_decoding_message_size: self.max_decoding_message_size,
                max_encoding_message_size: self.max_encoding_message_size,
            }
        }
    }
    /// Generated gRPC service name
    pub const SERVICE_NAME: &str = "killer.scm.v1.SCMService";
    impl<T> tonic::server::NamedService for ScmServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
