// @generated
/// Generated client implementations.
pub mod warehouse_service_client {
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
    pub struct WarehouseServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl WarehouseServiceClient<tonic::transport::Channel> {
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
    impl<T> WarehouseServiceClient<T>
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
        ) -> WarehouseServiceClient<InterceptedService<T, F>>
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
            WarehouseServiceClient::new(InterceptedService::new(inner, interceptor))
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
        pub async fn create_warehouse(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateWarehouseRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateWarehouseResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateWarehouse",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateWarehouse",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_warehouse(
            &mut self,
            request: impl tonic::IntoRequest<super::GetWarehouseRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetWarehouseResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetWarehouse",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetWarehouse",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_warehouses(
            &mut self,
            request: impl tonic::IntoRequest<super::ListWarehousesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWarehousesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListWarehouses",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListWarehouses",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_storage_type(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStorageTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageTypeResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateStorageType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_storage_type(
            &mut self,
            request: impl tonic::IntoRequest<super::GetStorageTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageTypeResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetStorageType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetStorageType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_storage_types(
            &mut self,
            request: impl tonic::IntoRequest<super::ListStorageTypesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageTypesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListStorageTypes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListStorageTypes",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_storage_section(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStorageSectionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageSectionResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageSection",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateStorageSection",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_storage_section(
            &mut self,
            request: impl tonic::IntoRequest<super::GetStorageSectionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageSectionResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetStorageSection",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetStorageSection",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_storage_sections(
            &mut self,
            request: impl tonic::IntoRequest<super::ListStorageSectionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageSectionsResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListStorageSections",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListStorageSections",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_storage_bin(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStorageBinRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageBinResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageBin",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateStorageBin",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_storage_bin(
            &mut self,
            request: impl tonic::IntoRequest<super::GetStorageBinRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageBinResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetStorageBin",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetStorageBin",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_storage_bins(
            &mut self,
            request: impl tonic::IntoRequest<super::ListStorageBinsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageBinsResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListStorageBins",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListStorageBins",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_handling_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateHandlingUnitResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateHandlingUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateHandlingUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn pack_handling_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::PackHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PackHandlingUnitResponse>,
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
                "/killer.warehouse.v1.WarehouseService/PackHandlingUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "PackHandlingUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn unpack_handling_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::UnpackHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UnpackHandlingUnitResponse>,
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
                "/killer.warehouse.v1.WarehouseService/UnpackHandlingUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "UnpackHandlingUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_handling_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::GetHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetHandlingUnitResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetHandlingUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetHandlingUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_handling_units(
            &mut self,
            request: impl tonic::IntoRequest<super::ListHandlingUnitsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListHandlingUnitsResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListHandlingUnits",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListHandlingUnits",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_inbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateInboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInboundDeliveryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateInboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateInboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn confirm_inbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::ConfirmInboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmInboundDeliveryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ConfirmInboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ConfirmInboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn putaway_stock(
            &mut self,
            request: impl tonic::IntoRequest<super::PutawayStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PutawayStockResponse>,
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
                "/killer.warehouse.v1.WarehouseService/PutawayStock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "PutawayStock",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_inbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::GetInboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetInboundDeliveryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetInboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetInboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_inbound_deliveries(
            &mut self,
            request: impl tonic::IntoRequest<super::ListInboundDeliveriesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListInboundDeliveriesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListInboundDeliveries",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListInboundDeliveries",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_outbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateOutboundDeliveryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateOutboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateOutboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn pick_stock(
            &mut self,
            request: impl tonic::IntoRequest<super::PickStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PickStockResponse>,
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
                "/killer.warehouse.v1.WarehouseService/PickStock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.warehouse.v1.WarehouseService", "PickStock"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn pack_outbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::PackOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PackOutboundDeliveryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/PackOutboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "PackOutboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_goods_issue_outbound(
            &mut self,
            request: impl tonic::IntoRequest<super::PostGoodsIssueOutboundRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostGoodsIssueOutboundResponse>,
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
                "/killer.warehouse.v1.WarehouseService/PostGoodsIssueOutbound",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "PostGoodsIssueOutbound",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_outbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::GetOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetOutboundDeliveryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetOutboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetOutboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_outbound_deliveries(
            &mut self,
            request: impl tonic::IntoRequest<super::ListOutboundDeliveriesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListOutboundDeliveriesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListOutboundDeliveries",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListOutboundDeliveries",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_warehouse_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateWarehouseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateWarehouseOrderResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateWarehouseOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateWarehouseOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn confirm_warehouse_task(
            &mut self,
            request: impl tonic::IntoRequest<super::ConfirmWarehouseTaskRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmWarehouseTaskResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ConfirmWarehouseTask",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ConfirmWarehouseTask",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_warehouse_order(
            &mut self,
            request: impl tonic::IntoRequest<super::GetWarehouseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetWarehouseOrderResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetWarehouseOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetWarehouseOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_warehouse_orders(
            &mut self,
            request: impl tonic::IntoRequest<super::ListWarehouseOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWarehouseOrdersResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListWarehouseOrders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListWarehouseOrders",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_stock_overview(
            &mut self,
            request: impl tonic::IntoRequest<super::GetStockOverviewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStockOverviewResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetStockOverview",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetStockOverview",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn adjust_stock(
            &mut self,
            request: impl tonic::IntoRequest<super::AdjustStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AdjustStockResponse>,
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
                "/killer.warehouse.v1.WarehouseService/AdjustStock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "AdjustStock",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn transfer_stock(
            &mut self,
            request: impl tonic::IntoRequest<super::TransferStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::TransferStockResponse>,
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
                "/killer.warehouse.v1.WarehouseService/TransferStock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "TransferStock",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_physical_inventory(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePhysicalInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePhysicalInventoryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreatePhysicalInventory",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreatePhysicalInventory",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn count_physical_inventory(
            &mut self,
            request: impl tonic::IntoRequest<super::CountPhysicalInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CountPhysicalInventoryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CountPhysicalInventory",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CountPhysicalInventory",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_physical_inventory_differences(
            &mut self,
            request: impl tonic::IntoRequest<
                super::PostPhysicalInventoryDifferencesRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::PostPhysicalInventoryDifferencesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/PostPhysicalInventoryDifferences",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "PostPhysicalInventoryDifferences",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_physical_inventory(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPhysicalInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPhysicalInventoryResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetPhysicalInventory",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetPhysicalInventory",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_resource(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateResourceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateResourceResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateResource",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateResource",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_resource(
            &mut self,
            request: impl tonic::IntoRequest<super::GetResourceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetResourceResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetResource",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetResource",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_resources(
            &mut self,
            request: impl tonic::IntoRequest<super::ListResourcesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListResourcesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListResources",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListResources",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_wave(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateWaveRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateWaveResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateWave",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.warehouse.v1.WarehouseService", "CreateWave"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn release_wave(
            &mut self,
            request: impl tonic::IntoRequest<super::ReleaseWaveRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReleaseWaveResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ReleaseWave",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ReleaseWave",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_wave(
            &mut self,
            request: impl tonic::IntoRequest<super::GetWaveRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetWaveResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetWave",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.warehouse.v1.WarehouseService", "GetWave"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_waves(
            &mut self,
            request: impl tonic::IntoRequest<super::ListWavesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWavesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListWaves",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.warehouse.v1.WarehouseService", "ListWaves"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_vas_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateVasOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVasOrderResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateVASOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateVASOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn confirm_vas(
            &mut self,
            request: impl tonic::IntoRequest<super::ConfirmVasRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmVasResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ConfirmVAS",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.warehouse.v1.WarehouseService", "ConfirmVAS"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn check_in_vehicle(
            &mut self,
            request: impl tonic::IntoRequest<super::CheckInVehicleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckInVehicleResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CheckInVehicle",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CheckInVehicle",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn check_out_vehicle(
            &mut self,
            request: impl tonic::IntoRequest<super::CheckOutVehicleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckOutVehicleResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CheckOutVehicle",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CheckOutVehicle",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn integrate_with_quality(
            &mut self,
            request: impl tonic::IntoRequest<super::IntegrateWithQualityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::IntegrateWithQualityResponse>,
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
                "/killer.warehouse.v1.WarehouseService/IntegrateWithQuality",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "IntegrateWithQuality",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_putaway_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePutawayStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePutawayStrategyResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreatePutawayStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreatePutawayStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_putaway_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPutawayStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPutawayStrategyResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetPutawayStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetPutawayStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_putaway_strategies(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPutawayStrategiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPutawayStrategiesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListPutawayStrategies",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListPutawayStrategies",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_stock_removal_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStockRemovalStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStockRemovalStrategyResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateStockRemovalStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateStockRemovalStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_stock_removal_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::GetStockRemovalStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStockRemovalStrategyResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetStockRemovalStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetStockRemovalStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_stock_removal_strategies(
            &mut self,
            request: impl tonic::IntoRequest<super::ListStockRemovalStrategiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStockRemovalStrategiesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListStockRemovalStrategies",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListStockRemovalStrategies",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_replenishment_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateReplenishmentStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateReplenishmentStrategyResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateReplenishmentStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateReplenishmentStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_replenishment_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::GetReplenishmentStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetReplenishmentStrategyResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetReplenishmentStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetReplenishmentStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_replenishment_strategies(
            &mut self,
            request: impl tonic::IntoRequest<super::ListReplenishmentStrategiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListReplenishmentStrategiesResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListReplenishmentStrategies",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListReplenishmentStrategies",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_storage_type_search_sequence(
            &mut self,
            request: impl tonic::IntoRequest<
                super::CreateStorageTypeSearchSequenceRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageTypeSearchSequenceResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageTypeSearchSequence",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateStorageTypeSearchSequence",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_storage_bin_search_rule(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStorageBinSearchRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageBinSearchRuleResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageBinSearchRule",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateStorageBinSearchRule",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_slotting(
            &mut self,
            request: impl tonic::IntoRequest<super::RunSlottingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSlottingResponse>,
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
                "/killer.warehouse.v1.WarehouseService/RunSlotting",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "RunSlotting",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_slotting_recommendation(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSlottingRecommendationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSlottingRecommendationResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetSlottingRecommendation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetSlottingRecommendation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_packaging_specification(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePackagingSpecificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePackagingSpecificationResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreatePackagingSpecification",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreatePackagingSpecification",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_packaging_specification(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPackagingSpecificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPackagingSpecificationResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetPackagingSpecification",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetPackagingSpecification",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_packaging_specifications(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPackagingSpecificationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPackagingSpecificationsResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ListPackagingSpecifications",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ListPackagingSpecifications",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_cross_docking_plan(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateCrossDockingPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCrossDockingPlanResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateCrossDockingPlan",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateCrossDockingPlan",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn execute_cross_docking(
            &mut self,
            request: impl tonic::IntoRequest<super::ExecuteCrossDockingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExecuteCrossDockingResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ExecuteCrossDocking",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ExecuteCrossDocking",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn record_labor_time(
            &mut self,
            request: impl tonic::IntoRequest<super::RecordLaborTimeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RecordLaborTimeResponse>,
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
                "/killer.warehouse.v1.WarehouseService/RecordLaborTime",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "RecordLaborTime",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_labor_performance(
            &mut self,
            request: impl tonic::IntoRequest<super::GetLaborPerformanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetLaborPerformanceResponse>,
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
                "/killer.warehouse.v1.WarehouseService/GetLaborPerformance",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "GetLaborPerformance",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_losc_process(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateLoscProcessRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateLoscProcessResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateLOSCProcess",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateLOSCProcess",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_transportation_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateTransportationUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateTransportationUnitResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateTransportationUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateTransportationUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn load_transportation_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::LoadTransportationUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::LoadTransportationUnitResponse>,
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
                "/killer.warehouse.v1.WarehouseService/LoadTransportationUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "LoadTransportationUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_freight_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateFreightOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFreightOrderResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateFreightOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateFreightOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_nested_hu(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateNestedHuRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNestedHuResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateNestedHU",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateNestedHU",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn check_bin_capacity(
            &mut self,
            request: impl tonic::IntoRequest<super::CheckBinCapacityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckBinCapacityResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CheckBinCapacity",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CheckBinCapacity",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_kit_component(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateKitComponentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateKitComponentResponse>,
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
                "/killer.warehouse.v1.WarehouseService/CreateKitComponent",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "CreateKitComponent",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn execute_kitting(
            &mut self,
            request: impl tonic::IntoRequest<super::ExecuteKittingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExecuteKittingResponse>,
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
                "/killer.warehouse.v1.WarehouseService/ExecuteKitting",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.warehouse.v1.WarehouseService",
                        "ExecuteKitting",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod warehouse_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with WarehouseServiceServer.
    #[async_trait]
    pub trait WarehouseService: std::marker::Send + std::marker::Sync + 'static {
        async fn create_warehouse(
            &self,
            request: tonic::Request<super::CreateWarehouseRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateWarehouseResponse>,
            tonic::Status,
        >;
        async fn get_warehouse(
            &self,
            request: tonic::Request<super::GetWarehouseRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetWarehouseResponse>,
            tonic::Status,
        >;
        async fn list_warehouses(
            &self,
            request: tonic::Request<super::ListWarehousesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWarehousesResponse>,
            tonic::Status,
        >;
        async fn create_storage_type(
            &self,
            request: tonic::Request<super::CreateStorageTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageTypeResponse>,
            tonic::Status,
        >;
        async fn get_storage_type(
            &self,
            request: tonic::Request<super::GetStorageTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageTypeResponse>,
            tonic::Status,
        >;
        async fn list_storage_types(
            &self,
            request: tonic::Request<super::ListStorageTypesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageTypesResponse>,
            tonic::Status,
        >;
        async fn create_storage_section(
            &self,
            request: tonic::Request<super::CreateStorageSectionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageSectionResponse>,
            tonic::Status,
        >;
        async fn get_storage_section(
            &self,
            request: tonic::Request<super::GetStorageSectionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageSectionResponse>,
            tonic::Status,
        >;
        async fn list_storage_sections(
            &self,
            request: tonic::Request<super::ListStorageSectionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageSectionsResponse>,
            tonic::Status,
        >;
        async fn create_storage_bin(
            &self,
            request: tonic::Request<super::CreateStorageBinRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageBinResponse>,
            tonic::Status,
        >;
        async fn get_storage_bin(
            &self,
            request: tonic::Request<super::GetStorageBinRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageBinResponse>,
            tonic::Status,
        >;
        async fn list_storage_bins(
            &self,
            request: tonic::Request<super::ListStorageBinsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageBinsResponse>,
            tonic::Status,
        >;
        async fn create_handling_unit(
            &self,
            request: tonic::Request<super::CreateHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateHandlingUnitResponse>,
            tonic::Status,
        >;
        async fn pack_handling_unit(
            &self,
            request: tonic::Request<super::PackHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PackHandlingUnitResponse>,
            tonic::Status,
        >;
        async fn unpack_handling_unit(
            &self,
            request: tonic::Request<super::UnpackHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UnpackHandlingUnitResponse>,
            tonic::Status,
        >;
        async fn get_handling_unit(
            &self,
            request: tonic::Request<super::GetHandlingUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetHandlingUnitResponse>,
            tonic::Status,
        >;
        async fn list_handling_units(
            &self,
            request: tonic::Request<super::ListHandlingUnitsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListHandlingUnitsResponse>,
            tonic::Status,
        >;
        async fn create_inbound_delivery(
            &self,
            request: tonic::Request<super::CreateInboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn confirm_inbound_delivery(
            &self,
            request: tonic::Request<super::ConfirmInboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmInboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn putaway_stock(
            &self,
            request: tonic::Request<super::PutawayStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PutawayStockResponse>,
            tonic::Status,
        >;
        async fn get_inbound_delivery(
            &self,
            request: tonic::Request<super::GetInboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetInboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn list_inbound_deliveries(
            &self,
            request: tonic::Request<super::ListInboundDeliveriesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListInboundDeliveriesResponse>,
            tonic::Status,
        >;
        async fn create_outbound_delivery(
            &self,
            request: tonic::Request<super::CreateOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateOutboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn pick_stock(
            &self,
            request: tonic::Request<super::PickStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PickStockResponse>,
            tonic::Status,
        >;
        async fn pack_outbound_delivery(
            &self,
            request: tonic::Request<super::PackOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PackOutboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn post_goods_issue_outbound(
            &self,
            request: tonic::Request<super::PostGoodsIssueOutboundRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostGoodsIssueOutboundResponse>,
            tonic::Status,
        >;
        async fn get_outbound_delivery(
            &self,
            request: tonic::Request<super::GetOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetOutboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn list_outbound_deliveries(
            &self,
            request: tonic::Request<super::ListOutboundDeliveriesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListOutboundDeliveriesResponse>,
            tonic::Status,
        >;
        async fn create_warehouse_order(
            &self,
            request: tonic::Request<super::CreateWarehouseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateWarehouseOrderResponse>,
            tonic::Status,
        >;
        async fn confirm_warehouse_task(
            &self,
            request: tonic::Request<super::ConfirmWarehouseTaskRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmWarehouseTaskResponse>,
            tonic::Status,
        >;
        async fn get_warehouse_order(
            &self,
            request: tonic::Request<super::GetWarehouseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetWarehouseOrderResponse>,
            tonic::Status,
        >;
        async fn list_warehouse_orders(
            &self,
            request: tonic::Request<super::ListWarehouseOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWarehouseOrdersResponse>,
            tonic::Status,
        >;
        async fn get_stock_overview(
            &self,
            request: tonic::Request<super::GetStockOverviewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStockOverviewResponse>,
            tonic::Status,
        >;
        async fn adjust_stock(
            &self,
            request: tonic::Request<super::AdjustStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AdjustStockResponse>,
            tonic::Status,
        >;
        async fn transfer_stock(
            &self,
            request: tonic::Request<super::TransferStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::TransferStockResponse>,
            tonic::Status,
        >;
        async fn create_physical_inventory(
            &self,
            request: tonic::Request<super::CreatePhysicalInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePhysicalInventoryResponse>,
            tonic::Status,
        >;
        async fn count_physical_inventory(
            &self,
            request: tonic::Request<super::CountPhysicalInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CountPhysicalInventoryResponse>,
            tonic::Status,
        >;
        async fn post_physical_inventory_differences(
            &self,
            request: tonic::Request<super::PostPhysicalInventoryDifferencesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostPhysicalInventoryDifferencesResponse>,
            tonic::Status,
        >;
        async fn get_physical_inventory(
            &self,
            request: tonic::Request<super::GetPhysicalInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPhysicalInventoryResponse>,
            tonic::Status,
        >;
        async fn create_resource(
            &self,
            request: tonic::Request<super::CreateResourceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateResourceResponse>,
            tonic::Status,
        >;
        async fn get_resource(
            &self,
            request: tonic::Request<super::GetResourceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetResourceResponse>,
            tonic::Status,
        >;
        async fn list_resources(
            &self,
            request: tonic::Request<super::ListResourcesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListResourcesResponse>,
            tonic::Status,
        >;
        async fn create_wave(
            &self,
            request: tonic::Request<super::CreateWaveRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateWaveResponse>,
            tonic::Status,
        >;
        async fn release_wave(
            &self,
            request: tonic::Request<super::ReleaseWaveRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReleaseWaveResponse>,
            tonic::Status,
        >;
        async fn get_wave(
            &self,
            request: tonic::Request<super::GetWaveRequest>,
        ) -> std::result::Result<tonic::Response<super::GetWaveResponse>, tonic::Status>;
        async fn list_waves(
            &self,
            request: tonic::Request<super::ListWavesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWavesResponse>,
            tonic::Status,
        >;
        async fn create_vas_order(
            &self,
            request: tonic::Request<super::CreateVasOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVasOrderResponse>,
            tonic::Status,
        >;
        async fn confirm_vas(
            &self,
            request: tonic::Request<super::ConfirmVasRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmVasResponse>,
            tonic::Status,
        >;
        async fn check_in_vehicle(
            &self,
            request: tonic::Request<super::CheckInVehicleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckInVehicleResponse>,
            tonic::Status,
        >;
        async fn check_out_vehicle(
            &self,
            request: tonic::Request<super::CheckOutVehicleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckOutVehicleResponse>,
            tonic::Status,
        >;
        async fn integrate_with_quality(
            &self,
            request: tonic::Request<super::IntegrateWithQualityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::IntegrateWithQualityResponse>,
            tonic::Status,
        >;
        async fn create_putaway_strategy(
            &self,
            request: tonic::Request<super::CreatePutawayStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePutawayStrategyResponse>,
            tonic::Status,
        >;
        async fn get_putaway_strategy(
            &self,
            request: tonic::Request<super::GetPutawayStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPutawayStrategyResponse>,
            tonic::Status,
        >;
        async fn list_putaway_strategies(
            &self,
            request: tonic::Request<super::ListPutawayStrategiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPutawayStrategiesResponse>,
            tonic::Status,
        >;
        async fn create_stock_removal_strategy(
            &self,
            request: tonic::Request<super::CreateStockRemovalStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStockRemovalStrategyResponse>,
            tonic::Status,
        >;
        async fn get_stock_removal_strategy(
            &self,
            request: tonic::Request<super::GetStockRemovalStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStockRemovalStrategyResponse>,
            tonic::Status,
        >;
        async fn list_stock_removal_strategies(
            &self,
            request: tonic::Request<super::ListStockRemovalStrategiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStockRemovalStrategiesResponse>,
            tonic::Status,
        >;
        async fn create_replenishment_strategy(
            &self,
            request: tonic::Request<super::CreateReplenishmentStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateReplenishmentStrategyResponse>,
            tonic::Status,
        >;
        async fn get_replenishment_strategy(
            &self,
            request: tonic::Request<super::GetReplenishmentStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetReplenishmentStrategyResponse>,
            tonic::Status,
        >;
        async fn list_replenishment_strategies(
            &self,
            request: tonic::Request<super::ListReplenishmentStrategiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListReplenishmentStrategiesResponse>,
            tonic::Status,
        >;
        async fn create_storage_type_search_sequence(
            &self,
            request: tonic::Request<super::CreateStorageTypeSearchSequenceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageTypeSearchSequenceResponse>,
            tonic::Status,
        >;
        async fn create_storage_bin_search_rule(
            &self,
            request: tonic::Request<super::CreateStorageBinSearchRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageBinSearchRuleResponse>,
            tonic::Status,
        >;
        async fn run_slotting(
            &self,
            request: tonic::Request<super::RunSlottingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunSlottingResponse>,
            tonic::Status,
        >;
        async fn get_slotting_recommendation(
            &self,
            request: tonic::Request<super::GetSlottingRecommendationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSlottingRecommendationResponse>,
            tonic::Status,
        >;
        async fn create_packaging_specification(
            &self,
            request: tonic::Request<super::CreatePackagingSpecificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePackagingSpecificationResponse>,
            tonic::Status,
        >;
        async fn get_packaging_specification(
            &self,
            request: tonic::Request<super::GetPackagingSpecificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPackagingSpecificationResponse>,
            tonic::Status,
        >;
        async fn list_packaging_specifications(
            &self,
            request: tonic::Request<super::ListPackagingSpecificationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPackagingSpecificationsResponse>,
            tonic::Status,
        >;
        async fn create_cross_docking_plan(
            &self,
            request: tonic::Request<super::CreateCrossDockingPlanRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCrossDockingPlanResponse>,
            tonic::Status,
        >;
        async fn execute_cross_docking(
            &self,
            request: tonic::Request<super::ExecuteCrossDockingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExecuteCrossDockingResponse>,
            tonic::Status,
        >;
        async fn record_labor_time(
            &self,
            request: tonic::Request<super::RecordLaborTimeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RecordLaborTimeResponse>,
            tonic::Status,
        >;
        async fn get_labor_performance(
            &self,
            request: tonic::Request<super::GetLaborPerformanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetLaborPerformanceResponse>,
            tonic::Status,
        >;
        async fn create_losc_process(
            &self,
            request: tonic::Request<super::CreateLoscProcessRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateLoscProcessResponse>,
            tonic::Status,
        >;
        async fn create_transportation_unit(
            &self,
            request: tonic::Request<super::CreateTransportationUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateTransportationUnitResponse>,
            tonic::Status,
        >;
        async fn load_transportation_unit(
            &self,
            request: tonic::Request<super::LoadTransportationUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::LoadTransportationUnitResponse>,
            tonic::Status,
        >;
        async fn create_freight_order(
            &self,
            request: tonic::Request<super::CreateFreightOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFreightOrderResponse>,
            tonic::Status,
        >;
        async fn create_nested_hu(
            &self,
            request: tonic::Request<super::CreateNestedHuRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNestedHuResponse>,
            tonic::Status,
        >;
        async fn check_bin_capacity(
            &self,
            request: tonic::Request<super::CheckBinCapacityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckBinCapacityResponse>,
            tonic::Status,
        >;
        async fn create_kit_component(
            &self,
            request: tonic::Request<super::CreateKitComponentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateKitComponentResponse>,
            tonic::Status,
        >;
        async fn execute_kitting(
            &self,
            request: tonic::Request<super::ExecuteKittingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExecuteKittingResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct WarehouseServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> WarehouseServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for WarehouseServiceServer<T>
    where
        T: WarehouseService,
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
                "/killer.warehouse.v1.WarehouseService/CreateWarehouse" => {
                    #[allow(non_camel_case_types)]
                    struct CreateWarehouseSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateWarehouseRequest>
                    for CreateWarehouseSvc<T> {
                        type Response = super::CreateWarehouseResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateWarehouseRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_warehouse(&inner, request)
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
                        let method = CreateWarehouseSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetWarehouse" => {
                    #[allow(non_camel_case_types)]
                    struct GetWarehouseSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetWarehouseRequest>
                    for GetWarehouseSvc<T> {
                        type Response = super::GetWarehouseResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetWarehouseRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_warehouse(&inner, request)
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
                        let method = GetWarehouseSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListWarehouses" => {
                    #[allow(non_camel_case_types)]
                    struct ListWarehousesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListWarehousesRequest>
                    for ListWarehousesSvc<T> {
                        type Response = super::ListWarehousesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListWarehousesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_warehouses(&inner, request)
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
                        let method = ListWarehousesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageType" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStorageTypeSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateStorageTypeRequest>
                    for CreateStorageTypeSvc<T> {
                        type Response = super::CreateStorageTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateStorageTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_storage_type(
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
                        let method = CreateStorageTypeSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetStorageType" => {
                    #[allow(non_camel_case_types)]
                    struct GetStorageTypeSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetStorageTypeRequest>
                    for GetStorageTypeSvc<T> {
                        type Response = super::GetStorageTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetStorageTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_storage_type(&inner, request)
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
                        let method = GetStorageTypeSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListStorageTypes" => {
                    #[allow(non_camel_case_types)]
                    struct ListStorageTypesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListStorageTypesRequest>
                    for ListStorageTypesSvc<T> {
                        type Response = super::ListStorageTypesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListStorageTypesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_storage_types(&inner, request)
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
                        let method = ListStorageTypesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageSection" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStorageSectionSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateStorageSectionRequest>
                    for CreateStorageSectionSvc<T> {
                        type Response = super::CreateStorageSectionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateStorageSectionRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_storage_section(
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
                        let method = CreateStorageSectionSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetStorageSection" => {
                    #[allow(non_camel_case_types)]
                    struct GetStorageSectionSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetStorageSectionRequest>
                    for GetStorageSectionSvc<T> {
                        type Response = super::GetStorageSectionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetStorageSectionRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_storage_section(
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
                        let method = GetStorageSectionSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListStorageSections" => {
                    #[allow(non_camel_case_types)]
                    struct ListStorageSectionsSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListStorageSectionsRequest>
                    for ListStorageSectionsSvc<T> {
                        type Response = super::ListStorageSectionsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListStorageSectionsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_storage_sections(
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
                        let method = ListStorageSectionsSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageBin" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStorageBinSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateStorageBinRequest>
                    for CreateStorageBinSvc<T> {
                        type Response = super::CreateStorageBinResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateStorageBinRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_storage_bin(&inner, request)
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
                        let method = CreateStorageBinSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetStorageBin" => {
                    #[allow(non_camel_case_types)]
                    struct GetStorageBinSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetStorageBinRequest>
                    for GetStorageBinSvc<T> {
                        type Response = super::GetStorageBinResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetStorageBinRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_storage_bin(&inner, request)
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
                        let method = GetStorageBinSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListStorageBins" => {
                    #[allow(non_camel_case_types)]
                    struct ListStorageBinsSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListStorageBinsRequest>
                    for ListStorageBinsSvc<T> {
                        type Response = super::ListStorageBinsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListStorageBinsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_storage_bins(&inner, request)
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
                        let method = ListStorageBinsSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateHandlingUnit" => {
                    #[allow(non_camel_case_types)]
                    struct CreateHandlingUnitSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateHandlingUnitRequest>
                    for CreateHandlingUnitSvc<T> {
                        type Response = super::CreateHandlingUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateHandlingUnitRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_handling_unit(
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
                        let method = CreateHandlingUnitSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/PackHandlingUnit" => {
                    #[allow(non_camel_case_types)]
                    struct PackHandlingUnitSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::PackHandlingUnitRequest>
                    for PackHandlingUnitSvc<T> {
                        type Response = super::PackHandlingUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PackHandlingUnitRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::pack_handling_unit(&inner, request)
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
                        let method = PackHandlingUnitSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/UnpackHandlingUnit" => {
                    #[allow(non_camel_case_types)]
                    struct UnpackHandlingUnitSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::UnpackHandlingUnitRequest>
                    for UnpackHandlingUnitSvc<T> {
                        type Response = super::UnpackHandlingUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UnpackHandlingUnitRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::unpack_handling_unit(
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
                        let method = UnpackHandlingUnitSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetHandlingUnit" => {
                    #[allow(non_camel_case_types)]
                    struct GetHandlingUnitSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetHandlingUnitRequest>
                    for GetHandlingUnitSvc<T> {
                        type Response = super::GetHandlingUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetHandlingUnitRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_handling_unit(&inner, request)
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
                        let method = GetHandlingUnitSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListHandlingUnits" => {
                    #[allow(non_camel_case_types)]
                    struct ListHandlingUnitsSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListHandlingUnitsRequest>
                    for ListHandlingUnitsSvc<T> {
                        type Response = super::ListHandlingUnitsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListHandlingUnitsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_handling_units(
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
                        let method = ListHandlingUnitsSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateInboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct CreateInboundDeliverySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateInboundDeliveryRequest>
                    for CreateInboundDeliverySvc<T> {
                        type Response = super::CreateInboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateInboundDeliveryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_inbound_delivery(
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
                        let method = CreateInboundDeliverySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ConfirmInboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct ConfirmInboundDeliverySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ConfirmInboundDeliveryRequest>
                    for ConfirmInboundDeliverySvc<T> {
                        type Response = super::ConfirmInboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ConfirmInboundDeliveryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::confirm_inbound_delivery(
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
                        let method = ConfirmInboundDeliverySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/PutawayStock" => {
                    #[allow(non_camel_case_types)]
                    struct PutawayStockSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::PutawayStockRequest>
                    for PutawayStockSvc<T> {
                        type Response = super::PutawayStockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PutawayStockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::putaway_stock(&inner, request)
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
                        let method = PutawayStockSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetInboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct GetInboundDeliverySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetInboundDeliveryRequest>
                    for GetInboundDeliverySvc<T> {
                        type Response = super::GetInboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetInboundDeliveryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_inbound_delivery(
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
                        let method = GetInboundDeliverySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListInboundDeliveries" => {
                    #[allow(non_camel_case_types)]
                    struct ListInboundDeliveriesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListInboundDeliveriesRequest>
                    for ListInboundDeliveriesSvc<T> {
                        type Response = super::ListInboundDeliveriesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListInboundDeliveriesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_inbound_deliveries(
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
                        let method = ListInboundDeliveriesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateOutboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct CreateOutboundDeliverySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateOutboundDeliveryRequest>
                    for CreateOutboundDeliverySvc<T> {
                        type Response = super::CreateOutboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateOutboundDeliveryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_outbound_delivery(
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
                        let method = CreateOutboundDeliverySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/PickStock" => {
                    #[allow(non_camel_case_types)]
                    struct PickStockSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::PickStockRequest>
                    for PickStockSvc<T> {
                        type Response = super::PickStockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PickStockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::pick_stock(&inner, request).await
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
                        let method = PickStockSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/PackOutboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct PackOutboundDeliverySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::PackOutboundDeliveryRequest>
                    for PackOutboundDeliverySvc<T> {
                        type Response = super::PackOutboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PackOutboundDeliveryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::pack_outbound_delivery(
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
                        let method = PackOutboundDeliverySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/PostGoodsIssueOutbound" => {
                    #[allow(non_camel_case_types)]
                    struct PostGoodsIssueOutboundSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::PostGoodsIssueOutboundRequest>
                    for PostGoodsIssueOutboundSvc<T> {
                        type Response = super::PostGoodsIssueOutboundResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostGoodsIssueOutboundRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::post_goods_issue_outbound(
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
                        let method = PostGoodsIssueOutboundSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetOutboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct GetOutboundDeliverySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetOutboundDeliveryRequest>
                    for GetOutboundDeliverySvc<T> {
                        type Response = super::GetOutboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetOutboundDeliveryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_outbound_delivery(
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
                        let method = GetOutboundDeliverySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListOutboundDeliveries" => {
                    #[allow(non_camel_case_types)]
                    struct ListOutboundDeliveriesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListOutboundDeliveriesRequest>
                    for ListOutboundDeliveriesSvc<T> {
                        type Response = super::ListOutboundDeliveriesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListOutboundDeliveriesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_outbound_deliveries(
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
                        let method = ListOutboundDeliveriesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateWarehouseOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreateWarehouseOrderSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateWarehouseOrderRequest>
                    for CreateWarehouseOrderSvc<T> {
                        type Response = super::CreateWarehouseOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateWarehouseOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_warehouse_order(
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
                        let method = CreateWarehouseOrderSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ConfirmWarehouseTask" => {
                    #[allow(non_camel_case_types)]
                    struct ConfirmWarehouseTaskSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ConfirmWarehouseTaskRequest>
                    for ConfirmWarehouseTaskSvc<T> {
                        type Response = super::ConfirmWarehouseTaskResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ConfirmWarehouseTaskRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::confirm_warehouse_task(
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
                        let method = ConfirmWarehouseTaskSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetWarehouseOrder" => {
                    #[allow(non_camel_case_types)]
                    struct GetWarehouseOrderSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetWarehouseOrderRequest>
                    for GetWarehouseOrderSvc<T> {
                        type Response = super::GetWarehouseOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetWarehouseOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_warehouse_order(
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
                        let method = GetWarehouseOrderSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListWarehouseOrders" => {
                    #[allow(non_camel_case_types)]
                    struct ListWarehouseOrdersSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListWarehouseOrdersRequest>
                    for ListWarehouseOrdersSvc<T> {
                        type Response = super::ListWarehouseOrdersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListWarehouseOrdersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_warehouse_orders(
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
                        let method = ListWarehouseOrdersSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetStockOverview" => {
                    #[allow(non_camel_case_types)]
                    struct GetStockOverviewSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetStockOverviewRequest>
                    for GetStockOverviewSvc<T> {
                        type Response = super::GetStockOverviewResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetStockOverviewRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_stock_overview(&inner, request)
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
                        let method = GetStockOverviewSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/AdjustStock" => {
                    #[allow(non_camel_case_types)]
                    struct AdjustStockSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::AdjustStockRequest>
                    for AdjustStockSvc<T> {
                        type Response = super::AdjustStockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::AdjustStockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::adjust_stock(&inner, request).await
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
                        let method = AdjustStockSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/TransferStock" => {
                    #[allow(non_camel_case_types)]
                    struct TransferStockSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::TransferStockRequest>
                    for TransferStockSvc<T> {
                        type Response = super::TransferStockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::TransferStockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::transfer_stock(&inner, request)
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
                        let method = TransferStockSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreatePhysicalInventory" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePhysicalInventorySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreatePhysicalInventoryRequest>
                    for CreatePhysicalInventorySvc<T> {
                        type Response = super::CreatePhysicalInventoryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePhysicalInventoryRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_physical_inventory(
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
                        let method = CreatePhysicalInventorySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CountPhysicalInventory" => {
                    #[allow(non_camel_case_types)]
                    struct CountPhysicalInventorySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CountPhysicalInventoryRequest>
                    for CountPhysicalInventorySvc<T> {
                        type Response = super::CountPhysicalInventoryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CountPhysicalInventoryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::count_physical_inventory(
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
                        let method = CountPhysicalInventorySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/PostPhysicalInventoryDifferences" => {
                    #[allow(non_camel_case_types)]
                    struct PostPhysicalInventoryDifferencesSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::PostPhysicalInventoryDifferencesRequest,
                    > for PostPhysicalInventoryDifferencesSvc<T> {
                        type Response = super::PostPhysicalInventoryDifferencesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::PostPhysicalInventoryDifferencesRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::post_physical_inventory_differences(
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
                        let method = PostPhysicalInventoryDifferencesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetPhysicalInventory" => {
                    #[allow(non_camel_case_types)]
                    struct GetPhysicalInventorySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetPhysicalInventoryRequest>
                    for GetPhysicalInventorySvc<T> {
                        type Response = super::GetPhysicalInventoryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPhysicalInventoryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_physical_inventory(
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
                        let method = GetPhysicalInventorySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateResource" => {
                    #[allow(non_camel_case_types)]
                    struct CreateResourceSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateResourceRequest>
                    for CreateResourceSvc<T> {
                        type Response = super::CreateResourceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateResourceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_resource(&inner, request)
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
                        let method = CreateResourceSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetResource" => {
                    #[allow(non_camel_case_types)]
                    struct GetResourceSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetResourceRequest>
                    for GetResourceSvc<T> {
                        type Response = super::GetResourceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetResourceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_resource(&inner, request).await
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
                        let method = GetResourceSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListResources" => {
                    #[allow(non_camel_case_types)]
                    struct ListResourcesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListResourcesRequest>
                    for ListResourcesSvc<T> {
                        type Response = super::ListResourcesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListResourcesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_resources(&inner, request)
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
                        let method = ListResourcesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateWave" => {
                    #[allow(non_camel_case_types)]
                    struct CreateWaveSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateWaveRequest>
                    for CreateWaveSvc<T> {
                        type Response = super::CreateWaveResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateWaveRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_wave(&inner, request).await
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
                        let method = CreateWaveSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ReleaseWave" => {
                    #[allow(non_camel_case_types)]
                    struct ReleaseWaveSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ReleaseWaveRequest>
                    for ReleaseWaveSvc<T> {
                        type Response = super::ReleaseWaveResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReleaseWaveRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::release_wave(&inner, request).await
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
                        let method = ReleaseWaveSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetWave" => {
                    #[allow(non_camel_case_types)]
                    struct GetWaveSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetWaveRequest>
                    for GetWaveSvc<T> {
                        type Response = super::GetWaveResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetWaveRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_wave(&inner, request).await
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
                        let method = GetWaveSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListWaves" => {
                    #[allow(non_camel_case_types)]
                    struct ListWavesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListWavesRequest>
                    for ListWavesSvc<T> {
                        type Response = super::ListWavesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListWavesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_waves(&inner, request).await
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
                        let method = ListWavesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateVASOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreateVASOrderSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateVasOrderRequest>
                    for CreateVASOrderSvc<T> {
                        type Response = super::CreateVasOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateVasOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_vas_order(&inner, request)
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
                        let method = CreateVASOrderSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ConfirmVAS" => {
                    #[allow(non_camel_case_types)]
                    struct ConfirmVASSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ConfirmVasRequest>
                    for ConfirmVASSvc<T> {
                        type Response = super::ConfirmVasResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ConfirmVasRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::confirm_vas(&inner, request).await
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
                        let method = ConfirmVASSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CheckInVehicle" => {
                    #[allow(non_camel_case_types)]
                    struct CheckInVehicleSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CheckInVehicleRequest>
                    for CheckInVehicleSvc<T> {
                        type Response = super::CheckInVehicleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CheckInVehicleRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::check_in_vehicle(&inner, request)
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
                        let method = CheckInVehicleSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CheckOutVehicle" => {
                    #[allow(non_camel_case_types)]
                    struct CheckOutVehicleSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CheckOutVehicleRequest>
                    for CheckOutVehicleSvc<T> {
                        type Response = super::CheckOutVehicleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CheckOutVehicleRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::check_out_vehicle(&inner, request)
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
                        let method = CheckOutVehicleSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/IntegrateWithQuality" => {
                    #[allow(non_camel_case_types)]
                    struct IntegrateWithQualitySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::IntegrateWithQualityRequest>
                    for IntegrateWithQualitySvc<T> {
                        type Response = super::IntegrateWithQualityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::IntegrateWithQualityRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::integrate_with_quality(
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
                        let method = IntegrateWithQualitySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreatePutawayStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePutawayStrategySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreatePutawayStrategyRequest>
                    for CreatePutawayStrategySvc<T> {
                        type Response = super::CreatePutawayStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreatePutawayStrategyRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_putaway_strategy(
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
                        let method = CreatePutawayStrategySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetPutawayStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct GetPutawayStrategySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetPutawayStrategyRequest>
                    for GetPutawayStrategySvc<T> {
                        type Response = super::GetPutawayStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPutawayStrategyRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_putaway_strategy(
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
                        let method = GetPutawayStrategySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListPutawayStrategies" => {
                    #[allow(non_camel_case_types)]
                    struct ListPutawayStrategiesSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ListPutawayStrategiesRequest>
                    for ListPutawayStrategiesSvc<T> {
                        type Response = super::ListPutawayStrategiesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPutawayStrategiesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_putaway_strategies(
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
                        let method = ListPutawayStrategiesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateStockRemovalStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStockRemovalStrategySvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::CreateStockRemovalStrategyRequest,
                    > for CreateStockRemovalStrategySvc<T> {
                        type Response = super::CreateStockRemovalStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateStockRemovalStrategyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_stock_removal_strategy(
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
                        let method = CreateStockRemovalStrategySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetStockRemovalStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct GetStockRemovalStrategySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetStockRemovalStrategyRequest>
                    for GetStockRemovalStrategySvc<T> {
                        type Response = super::GetStockRemovalStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetStockRemovalStrategyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_stock_removal_strategy(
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
                        let method = GetStockRemovalStrategySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListStockRemovalStrategies" => {
                    #[allow(non_camel_case_types)]
                    struct ListStockRemovalStrategiesSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::ListStockRemovalStrategiesRequest,
                    > for ListStockRemovalStrategiesSvc<T> {
                        type Response = super::ListStockRemovalStrategiesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListStockRemovalStrategiesRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_stock_removal_strategies(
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
                        let method = ListStockRemovalStrategiesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateReplenishmentStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct CreateReplenishmentStrategySvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::CreateReplenishmentStrategyRequest,
                    > for CreateReplenishmentStrategySvc<T> {
                        type Response = super::CreateReplenishmentStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateReplenishmentStrategyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_replenishment_strategy(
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
                        let method = CreateReplenishmentStrategySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetReplenishmentStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct GetReplenishmentStrategySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetReplenishmentStrategyRequest>
                    for GetReplenishmentStrategySvc<T> {
                        type Response = super::GetReplenishmentStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetReplenishmentStrategyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_replenishment_strategy(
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
                        let method = GetReplenishmentStrategySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListReplenishmentStrategies" => {
                    #[allow(non_camel_case_types)]
                    struct ListReplenishmentStrategiesSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::ListReplenishmentStrategiesRequest,
                    > for ListReplenishmentStrategiesSvc<T> {
                        type Response = super::ListReplenishmentStrategiesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListReplenishmentStrategiesRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_replenishment_strategies(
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
                        let method = ListReplenishmentStrategiesSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageTypeSearchSequence" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStorageTypeSearchSequenceSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::CreateStorageTypeSearchSequenceRequest,
                    > for CreateStorageTypeSearchSequenceSvc<T> {
                        type Response = super::CreateStorageTypeSearchSequenceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateStorageTypeSearchSequenceRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_storage_type_search_sequence(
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
                        let method = CreateStorageTypeSearchSequenceSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateStorageBinSearchRule" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStorageBinSearchRuleSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::CreateStorageBinSearchRuleRequest,
                    > for CreateStorageBinSearchRuleSvc<T> {
                        type Response = super::CreateStorageBinSearchRuleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateStorageBinSearchRuleRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_storage_bin_search_rule(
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
                        let method = CreateStorageBinSearchRuleSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/RunSlotting" => {
                    #[allow(non_camel_case_types)]
                    struct RunSlottingSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::RunSlottingRequest>
                    for RunSlottingSvc<T> {
                        type Response = super::RunSlottingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunSlottingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::run_slotting(&inner, request).await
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
                        let method = RunSlottingSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetSlottingRecommendation" => {
                    #[allow(non_camel_case_types)]
                    struct GetSlottingRecommendationSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::GetSlottingRecommendationRequest,
                    > for GetSlottingRecommendationSvc<T> {
                        type Response = super::GetSlottingRecommendationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetSlottingRecommendationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_slotting_recommendation(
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
                        let method = GetSlottingRecommendationSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreatePackagingSpecification" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePackagingSpecificationSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::CreatePackagingSpecificationRequest,
                    > for CreatePackagingSpecificationSvc<T> {
                        type Response = super::CreatePackagingSpecificationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePackagingSpecificationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_packaging_specification(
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
                        let method = CreatePackagingSpecificationSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetPackagingSpecification" => {
                    #[allow(non_camel_case_types)]
                    struct GetPackagingSpecificationSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::GetPackagingSpecificationRequest,
                    > for GetPackagingSpecificationSvc<T> {
                        type Response = super::GetPackagingSpecificationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetPackagingSpecificationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_packaging_specification(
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
                        let method = GetPackagingSpecificationSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ListPackagingSpecifications" => {
                    #[allow(non_camel_case_types)]
                    struct ListPackagingSpecificationsSvc<T: WarehouseService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<
                        super::ListPackagingSpecificationsRequest,
                    > for ListPackagingSpecificationsSvc<T> {
                        type Response = super::ListPackagingSpecificationsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListPackagingSpecificationsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::list_packaging_specifications(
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
                        let method = ListPackagingSpecificationsSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateCrossDockingPlan" => {
                    #[allow(non_camel_case_types)]
                    struct CreateCrossDockingPlanSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateCrossDockingPlanRequest>
                    for CreateCrossDockingPlanSvc<T> {
                        type Response = super::CreateCrossDockingPlanResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateCrossDockingPlanRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_cross_docking_plan(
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
                        let method = CreateCrossDockingPlanSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ExecuteCrossDocking" => {
                    #[allow(non_camel_case_types)]
                    struct ExecuteCrossDockingSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ExecuteCrossDockingRequest>
                    for ExecuteCrossDockingSvc<T> {
                        type Response = super::ExecuteCrossDockingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ExecuteCrossDockingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::execute_cross_docking(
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
                        let method = ExecuteCrossDockingSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/RecordLaborTime" => {
                    #[allow(non_camel_case_types)]
                    struct RecordLaborTimeSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::RecordLaborTimeRequest>
                    for RecordLaborTimeSvc<T> {
                        type Response = super::RecordLaborTimeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RecordLaborTimeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::record_labor_time(&inner, request)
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
                        let method = RecordLaborTimeSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/GetLaborPerformance" => {
                    #[allow(non_camel_case_types)]
                    struct GetLaborPerformanceSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::GetLaborPerformanceRequest>
                    for GetLaborPerformanceSvc<T> {
                        type Response = super::GetLaborPerformanceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetLaborPerformanceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::get_labor_performance(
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
                        let method = GetLaborPerformanceSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateLOSCProcess" => {
                    #[allow(non_camel_case_types)]
                    struct CreateLOSCProcessSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateLoscProcessRequest>
                    for CreateLOSCProcessSvc<T> {
                        type Response = super::CreateLoscProcessResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateLoscProcessRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_losc_process(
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
                        let method = CreateLOSCProcessSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateTransportationUnit" => {
                    #[allow(non_camel_case_types)]
                    struct CreateTransportationUnitSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateTransportationUnitRequest>
                    for CreateTransportationUnitSvc<T> {
                        type Response = super::CreateTransportationUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateTransportationUnitRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_transportation_unit(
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
                        let method = CreateTransportationUnitSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/LoadTransportationUnit" => {
                    #[allow(non_camel_case_types)]
                    struct LoadTransportationUnitSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::LoadTransportationUnitRequest>
                    for LoadTransportationUnitSvc<T> {
                        type Response = super::LoadTransportationUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::LoadTransportationUnitRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::load_transportation_unit(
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
                        let method = LoadTransportationUnitSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateFreightOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreateFreightOrderSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateFreightOrderRequest>
                    for CreateFreightOrderSvc<T> {
                        type Response = super::CreateFreightOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateFreightOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_freight_order(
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
                        let method = CreateFreightOrderSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateNestedHU" => {
                    #[allow(non_camel_case_types)]
                    struct CreateNestedHUSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateNestedHuRequest>
                    for CreateNestedHUSvc<T> {
                        type Response = super::CreateNestedHuResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateNestedHuRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_nested_hu(&inner, request)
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
                        let method = CreateNestedHUSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CheckBinCapacity" => {
                    #[allow(non_camel_case_types)]
                    struct CheckBinCapacitySvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CheckBinCapacityRequest>
                    for CheckBinCapacitySvc<T> {
                        type Response = super::CheckBinCapacityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CheckBinCapacityRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::check_bin_capacity(&inner, request)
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
                        let method = CheckBinCapacitySvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/CreateKitComponent" => {
                    #[allow(non_camel_case_types)]
                    struct CreateKitComponentSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::CreateKitComponentRequest>
                    for CreateKitComponentSvc<T> {
                        type Response = super::CreateKitComponentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateKitComponentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::create_kit_component(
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
                        let method = CreateKitComponentSvc(inner);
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
                "/killer.warehouse.v1.WarehouseService/ExecuteKitting" => {
                    #[allow(non_camel_case_types)]
                    struct ExecuteKittingSvc<T: WarehouseService>(pub Arc<T>);
                    impl<
                        T: WarehouseService,
                    > tonic::server::UnaryService<super::ExecuteKittingRequest>
                    for ExecuteKittingSvc<T> {
                        type Response = super::ExecuteKittingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ExecuteKittingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WarehouseService>::execute_kitting(&inner, request)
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
                        let method = ExecuteKittingSvc(inner);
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
    impl<T> Clone for WarehouseServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "killer.warehouse.v1.WarehouseService";
    impl<T> tonic::server::NamedService for WarehouseServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
