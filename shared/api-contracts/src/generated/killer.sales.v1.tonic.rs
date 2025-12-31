// @generated
/// Generated client implementations.
pub mod sales_service_client {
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
    pub struct SalesServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl SalesServiceClient<tonic::transport::Channel> {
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
    impl<T> SalesServiceClient<T>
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
        ) -> SalesServiceClient<InterceptedService<T, F>>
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
            SalesServiceClient::new(InterceptedService::new(inner, interceptor))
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
        pub async fn create_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/CreateSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "CreateSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/GetSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "GetSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/UpdateSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "UpdateSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_sales_orders(
            &mut self,
            request: impl tonic::IntoRequest<super::ListSalesOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSalesOrdersResponse>,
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
                "/killer.sales.v1.SalesService/ListSalesOrders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "ListSalesOrders"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn search_sales_orders(
            &mut self,
            request: impl tonic::IntoRequest<super::SearchSalesOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SearchSalesOrdersResponse>,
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
                "/killer.sales.v1.SalesService/SearchSalesOrders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "SearchSalesOrders"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn cancel_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CancelSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CancelSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/CancelSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "CancelSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn add_sales_order_item(
            &mut self,
            request: impl tonic::IntoRequest<super::AddSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AddSalesOrderItemResponse>,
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
                "/killer.sales.v1.SalesService/AddSalesOrderItem",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "AddSalesOrderItem"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_sales_order_item(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateSalesOrderItemResponse>,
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
                "/killer.sales.v1.SalesService/UpdateSalesOrderItem",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.sales.v1.SalesService",
                        "UpdateSalesOrderItem",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn remove_sales_order_item(
            &mut self,
            request: impl tonic::IntoRequest<super::RemoveSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RemoveSalesOrderItemResponse>,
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
                "/killer.sales.v1.SalesService/RemoveSalesOrderItem",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.sales.v1.SalesService",
                        "RemoveSalesOrderItem",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reject_sales_order_item(
            &mut self,
            request: impl tonic::IntoRequest<super::RejectSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RejectSalesOrderItemResponse>,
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
                "/killer.sales.v1.SalesService/RejectSalesOrderItem",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.sales.v1.SalesService",
                        "RejectSalesOrderItem",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn submit_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::SubmitSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SubmitSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/SubmitSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "SubmitSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn approve_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::ApproveSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ApproveSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/ApproveSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "ApproveSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reject_sales_order(
            &mut self,
            request: impl tonic::IntoRequest<super::RejectSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RejectSalesOrderResponse>,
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
                "/killer.sales.v1.SalesService/RejectSalesOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "RejectSalesOrder"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn check_credit(
            &mut self,
            request: impl tonic::IntoRequest<super::CheckCreditRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckCreditResponse>,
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
                "/killer.sales.v1.SalesService/CheckCredit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.sales.v1.SalesService", "CheckCredit"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn release_credit_block(
            &mut self,
            request: impl tonic::IntoRequest<super::ReleaseCreditBlockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReleaseCreditBlockResponse>,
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
                "/killer.sales.v1.SalesService/ReleaseCreditBlock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "ReleaseCreditBlock"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn recalculate_pricing(
            &mut self,
            request: impl tonic::IntoRequest<super::RecalculatePricingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RecalculatePricingResponse>,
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
                "/killer.sales.v1.SalesService/RecalculatePricing",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "RecalculatePricing"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn simulate_pricing(
            &mut self,
            request: impl tonic::IntoRequest<super::SimulatePricingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SimulatePricingResponse>,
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
                "/killer.sales.v1.SalesService/SimulatePricing",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "SimulatePricing"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_quotation(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateQuotationResponse>,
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
                "/killer.sales.v1.SalesService/CreateQuotation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "CreateQuotation"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_quotation(
            &mut self,
            request: impl tonic::IntoRequest<super::GetQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetQuotationResponse>,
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
                "/killer.sales.v1.SalesService/GetQuotation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("killer.sales.v1.SalesService", "GetQuotation"));
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_quotation(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateQuotationResponse>,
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
                "/killer.sales.v1.SalesService/UpdateQuotation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "UpdateQuotation"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_quotations(
            &mut self,
            request: impl tonic::IntoRequest<super::ListQuotationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListQuotationsResponse>,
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
                "/killer.sales.v1.SalesService/ListQuotations",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "ListQuotations"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn convert_quotation_to_order(
            &mut self,
            request: impl tonic::IntoRequest<super::ConvertQuotationToOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConvertQuotationToOrderResponse>,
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
                "/killer.sales.v1.SalesService/ConvertQuotationToOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.sales.v1.SalesService",
                        "ConvertQuotationToOrder",
                    ),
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
                "/killer.sales.v1.SalesService/CheckAvailability",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.sales.v1.SalesService", "CheckAvailability"),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod sales_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with SalesServiceServer.
    #[async_trait]
    pub trait SalesService: std::marker::Send + std::marker::Sync + 'static {
        async fn create_sales_order(
            &self,
            request: tonic::Request<super::CreateSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSalesOrderResponse>,
            tonic::Status,
        >;
        async fn get_sales_order(
            &self,
            request: tonic::Request<super::GetSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSalesOrderResponse>,
            tonic::Status,
        >;
        async fn update_sales_order(
            &self,
            request: tonic::Request<super::UpdateSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateSalesOrderResponse>,
            tonic::Status,
        >;
        async fn list_sales_orders(
            &self,
            request: tonic::Request<super::ListSalesOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSalesOrdersResponse>,
            tonic::Status,
        >;
        async fn search_sales_orders(
            &self,
            request: tonic::Request<super::SearchSalesOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SearchSalesOrdersResponse>,
            tonic::Status,
        >;
        async fn cancel_sales_order(
            &self,
            request: tonic::Request<super::CancelSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CancelSalesOrderResponse>,
            tonic::Status,
        >;
        async fn add_sales_order_item(
            &self,
            request: tonic::Request<super::AddSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AddSalesOrderItemResponse>,
            tonic::Status,
        >;
        async fn update_sales_order_item(
            &self,
            request: tonic::Request<super::UpdateSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateSalesOrderItemResponse>,
            tonic::Status,
        >;
        async fn remove_sales_order_item(
            &self,
            request: tonic::Request<super::RemoveSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RemoveSalesOrderItemResponse>,
            tonic::Status,
        >;
        async fn reject_sales_order_item(
            &self,
            request: tonic::Request<super::RejectSalesOrderItemRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RejectSalesOrderItemResponse>,
            tonic::Status,
        >;
        async fn submit_sales_order(
            &self,
            request: tonic::Request<super::SubmitSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SubmitSalesOrderResponse>,
            tonic::Status,
        >;
        async fn approve_sales_order(
            &self,
            request: tonic::Request<super::ApproveSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ApproveSalesOrderResponse>,
            tonic::Status,
        >;
        async fn reject_sales_order(
            &self,
            request: tonic::Request<super::RejectSalesOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RejectSalesOrderResponse>,
            tonic::Status,
        >;
        async fn check_credit(
            &self,
            request: tonic::Request<super::CheckCreditRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckCreditResponse>,
            tonic::Status,
        >;
        async fn release_credit_block(
            &self,
            request: tonic::Request<super::ReleaseCreditBlockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReleaseCreditBlockResponse>,
            tonic::Status,
        >;
        async fn recalculate_pricing(
            &self,
            request: tonic::Request<super::RecalculatePricingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RecalculatePricingResponse>,
            tonic::Status,
        >;
        async fn simulate_pricing(
            &self,
            request: tonic::Request<super::SimulatePricingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SimulatePricingResponse>,
            tonic::Status,
        >;
        async fn create_quotation(
            &self,
            request: tonic::Request<super::CreateQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateQuotationResponse>,
            tonic::Status,
        >;
        async fn get_quotation(
            &self,
            request: tonic::Request<super::GetQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetQuotationResponse>,
            tonic::Status,
        >;
        async fn update_quotation(
            &self,
            request: tonic::Request<super::UpdateQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateQuotationResponse>,
            tonic::Status,
        >;
        async fn list_quotations(
            &self,
            request: tonic::Request<super::ListQuotationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListQuotationsResponse>,
            tonic::Status,
        >;
        async fn convert_quotation_to_order(
            &self,
            request: tonic::Request<super::ConvertQuotationToOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConvertQuotationToOrderResponse>,
            tonic::Status,
        >;
        async fn check_availability(
            &self,
            request: tonic::Request<super::CheckAvailabilityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckAvailabilityResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct SalesServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> SalesServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for SalesServiceServer<T>
    where
        T: SalesService,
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
                "/killer.sales.v1.SalesService/CreateSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::CreateSalesOrderRequest>
                    for CreateSalesOrderSvc<T> {
                        type Response = super::CreateSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::create_sales_order(&inner, request)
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
                        let method = CreateSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/GetSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct GetSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::GetSalesOrderRequest>
                    for GetSalesOrderSvc<T> {
                        type Response = super::GetSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::get_sales_order(&inner, request).await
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
                        let method = GetSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/UpdateSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::UpdateSalesOrderRequest>
                    for UpdateSalesOrderSvc<T> {
                        type Response = super::UpdateSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::update_sales_order(&inner, request)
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
                        let method = UpdateSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/ListSalesOrders" => {
                    #[allow(non_camel_case_types)]
                    struct ListSalesOrdersSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::ListSalesOrdersRequest>
                    for ListSalesOrdersSvc<T> {
                        type Response = super::ListSalesOrdersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListSalesOrdersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::list_sales_orders(&inner, request)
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
                        let method = ListSalesOrdersSvc(inner);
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
                "/killer.sales.v1.SalesService/SearchSalesOrders" => {
                    #[allow(non_camel_case_types)]
                    struct SearchSalesOrdersSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::SearchSalesOrdersRequest>
                    for SearchSalesOrdersSvc<T> {
                        type Response = super::SearchSalesOrdersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SearchSalesOrdersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::search_sales_orders(&inner, request)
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
                        let method = SearchSalesOrdersSvc(inner);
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
                "/killer.sales.v1.SalesService/CancelSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CancelSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::CancelSalesOrderRequest>
                    for CancelSalesOrderSvc<T> {
                        type Response = super::CancelSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CancelSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::cancel_sales_order(&inner, request)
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
                        let method = CancelSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/AddSalesOrderItem" => {
                    #[allow(non_camel_case_types)]
                    struct AddSalesOrderItemSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::AddSalesOrderItemRequest>
                    for AddSalesOrderItemSvc<T> {
                        type Response = super::AddSalesOrderItemResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::AddSalesOrderItemRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::add_sales_order_item(&inner, request)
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
                        let method = AddSalesOrderItemSvc(inner);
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
                "/killer.sales.v1.SalesService/UpdateSalesOrderItem" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateSalesOrderItemSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::UpdateSalesOrderItemRequest>
                    for UpdateSalesOrderItemSvc<T> {
                        type Response = super::UpdateSalesOrderItemResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateSalesOrderItemRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::update_sales_order_item(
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
                        let method = UpdateSalesOrderItemSvc(inner);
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
                "/killer.sales.v1.SalesService/RemoveSalesOrderItem" => {
                    #[allow(non_camel_case_types)]
                    struct RemoveSalesOrderItemSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::RemoveSalesOrderItemRequest>
                    for RemoveSalesOrderItemSvc<T> {
                        type Response = super::RemoveSalesOrderItemResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RemoveSalesOrderItemRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::remove_sales_order_item(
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
                        let method = RemoveSalesOrderItemSvc(inner);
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
                "/killer.sales.v1.SalesService/RejectSalesOrderItem" => {
                    #[allow(non_camel_case_types)]
                    struct RejectSalesOrderItemSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::RejectSalesOrderItemRequest>
                    for RejectSalesOrderItemSvc<T> {
                        type Response = super::RejectSalesOrderItemResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RejectSalesOrderItemRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::reject_sales_order_item(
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
                        let method = RejectSalesOrderItemSvc(inner);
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
                "/killer.sales.v1.SalesService/SubmitSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct SubmitSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::SubmitSalesOrderRequest>
                    for SubmitSalesOrderSvc<T> {
                        type Response = super::SubmitSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SubmitSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::submit_sales_order(&inner, request)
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
                        let method = SubmitSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/ApproveSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct ApproveSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::ApproveSalesOrderRequest>
                    for ApproveSalesOrderSvc<T> {
                        type Response = super::ApproveSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ApproveSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::approve_sales_order(&inner, request)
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
                        let method = ApproveSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/RejectSalesOrder" => {
                    #[allow(non_camel_case_types)]
                    struct RejectSalesOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::RejectSalesOrderRequest>
                    for RejectSalesOrderSvc<T> {
                        type Response = super::RejectSalesOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RejectSalesOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::reject_sales_order(&inner, request)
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
                        let method = RejectSalesOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/CheckCredit" => {
                    #[allow(non_camel_case_types)]
                    struct CheckCreditSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::CheckCreditRequest>
                    for CheckCreditSvc<T> {
                        type Response = super::CheckCreditResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CheckCreditRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::check_credit(&inner, request).await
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
                        let method = CheckCreditSvc(inner);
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
                "/killer.sales.v1.SalesService/ReleaseCreditBlock" => {
                    #[allow(non_camel_case_types)]
                    struct ReleaseCreditBlockSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::ReleaseCreditBlockRequest>
                    for ReleaseCreditBlockSvc<T> {
                        type Response = super::ReleaseCreditBlockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReleaseCreditBlockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::release_credit_block(&inner, request)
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
                        let method = ReleaseCreditBlockSvc(inner);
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
                "/killer.sales.v1.SalesService/RecalculatePricing" => {
                    #[allow(non_camel_case_types)]
                    struct RecalculatePricingSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::RecalculatePricingRequest>
                    for RecalculatePricingSvc<T> {
                        type Response = super::RecalculatePricingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RecalculatePricingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::recalculate_pricing(&inner, request)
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
                        let method = RecalculatePricingSvc(inner);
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
                "/killer.sales.v1.SalesService/SimulatePricing" => {
                    #[allow(non_camel_case_types)]
                    struct SimulatePricingSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::SimulatePricingRequest>
                    for SimulatePricingSvc<T> {
                        type Response = super::SimulatePricingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SimulatePricingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::simulate_pricing(&inner, request).await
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
                        let method = SimulatePricingSvc(inner);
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
                "/killer.sales.v1.SalesService/CreateQuotation" => {
                    #[allow(non_camel_case_types)]
                    struct CreateQuotationSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::CreateQuotationRequest>
                    for CreateQuotationSvc<T> {
                        type Response = super::CreateQuotationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateQuotationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::create_quotation(&inner, request).await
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
                        let method = CreateQuotationSvc(inner);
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
                "/killer.sales.v1.SalesService/GetQuotation" => {
                    #[allow(non_camel_case_types)]
                    struct GetQuotationSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::GetQuotationRequest>
                    for GetQuotationSvc<T> {
                        type Response = super::GetQuotationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetQuotationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::get_quotation(&inner, request).await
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
                        let method = GetQuotationSvc(inner);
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
                "/killer.sales.v1.SalesService/UpdateQuotation" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateQuotationSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::UpdateQuotationRequest>
                    for UpdateQuotationSvc<T> {
                        type Response = super::UpdateQuotationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateQuotationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::update_quotation(&inner, request).await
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
                        let method = UpdateQuotationSvc(inner);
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
                "/killer.sales.v1.SalesService/ListQuotations" => {
                    #[allow(non_camel_case_types)]
                    struct ListQuotationsSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::ListQuotationsRequest>
                    for ListQuotationsSvc<T> {
                        type Response = super::ListQuotationsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListQuotationsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::list_quotations(&inner, request).await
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
                        let method = ListQuotationsSvc(inner);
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
                "/killer.sales.v1.SalesService/ConvertQuotationToOrder" => {
                    #[allow(non_camel_case_types)]
                    struct ConvertQuotationToOrderSvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
                    > tonic::server::UnaryService<super::ConvertQuotationToOrderRequest>
                    for ConvertQuotationToOrderSvc<T> {
                        type Response = super::ConvertQuotationToOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ConvertQuotationToOrderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SalesService>::convert_quotation_to_order(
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
                        let method = ConvertQuotationToOrderSvc(inner);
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
                "/killer.sales.v1.SalesService/CheckAvailability" => {
                    #[allow(non_camel_case_types)]
                    struct CheckAvailabilitySvc<T: SalesService>(pub Arc<T>);
                    impl<
                        T: SalesService,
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
                                <T as SalesService>::check_availability(&inner, request)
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
    impl<T> Clone for SalesServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "killer.sales.v1.SalesService";
    impl<T> tonic::server::NamedService for SalesServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
