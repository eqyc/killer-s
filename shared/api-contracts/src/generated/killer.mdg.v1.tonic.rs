// @generated
/// Generated client implementations.
pub mod master_data_service_client {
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
    pub struct MasterDataServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl MasterDataServiceClient<tonic::transport::Channel> {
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
    impl<T> MasterDataServiceClient<T>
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
        ) -> MasterDataServiceClient<InterceptedService<T, F>>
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
            MasterDataServiceClient::new(InterceptedService::new(inner, interceptor))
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
        pub async fn create_business_partner(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::CreateBusinessPartnerRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::CreateBusinessPartnerResponse>,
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
                "/killer.mdg.v1.MasterDataService/CreateBusinessPartner",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "CreateBusinessPartner",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_business_partner(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::GetBusinessPartnerRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::GetBusinessPartnerResponse>,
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
                "/killer.mdg.v1.MasterDataService/GetBusinessPartner",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "GetBusinessPartner",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_business_partner(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::UpdateBusinessPartnerRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::UpdateBusinessPartnerResponse>,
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
                "/killer.mdg.v1.MasterDataService/UpdateBusinessPartner",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "UpdateBusinessPartner",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_business_partners(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::ListBusinessPartnersRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::ListBusinessPartnersResponse>,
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
                "/killer.mdg.v1.MasterDataService/ListBusinessPartners",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "ListBusinessPartners",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn search_business_partners(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::SearchBusinessPartnersRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::SearchBusinessPartnersResponse>,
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
                "/killer.mdg.v1.MasterDataService/SearchBusinessPartners",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "SearchBusinessPartners",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn change_business_partner_status(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusResponse>,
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
                "/killer.mdg.v1.MasterDataService/ChangeBusinessPartnerStatus",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "ChangeBusinessPartnerStatus",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn add_business_partner_role(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::AddBusinessPartnerRoleRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::AddBusinessPartnerRoleResponse>,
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
                "/killer.mdg.v1.MasterDataService/AddBusinessPartnerRole",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "AddBusinessPartnerRole",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn remove_business_partner_role(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleResponse>,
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
                "/killer.mdg.v1.MasterDataService/RemoveBusinessPartnerRole",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "RemoveBusinessPartnerRole",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn add_business_partner_address(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::AddBusinessPartnerAddressRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::AddBusinessPartnerAddressResponse>,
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
                "/killer.mdg.v1.MasterDataService/AddBusinessPartnerAddress",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "AddBusinessPartnerAddress",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_business_partner_address(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressResponse>,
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
                "/killer.mdg.v1.MasterDataService/UpdateBusinessPartnerAddress",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "UpdateBusinessPartnerAddress",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn remove_business_partner_address(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressResponse>,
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
                "/killer.mdg.v1.MasterDataService/RemoveBusinessPartnerAddress",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "RemoveBusinessPartnerAddress",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn add_business_partner_bank_account(
            &mut self,
            request: impl tonic::IntoRequest<crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountResponse>,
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
                "/killer.mdg.v1.MasterDataService/AddBusinessPartnerBankAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "AddBusinessPartnerBankAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn remove_business_partner_bank_account(
            &mut self,
            request: impl tonic::IntoRequest<
                crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountResponse>,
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
                "/killer.mdg.v1.MasterDataService/RemoveBusinessPartnerBankAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.mdg.v1.MasterDataService",
                        "RemoveBusinessPartnerBankAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod master_data_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with MasterDataServiceServer.
    #[async_trait]
    pub trait MasterDataService: std::marker::Send + std::marker::Sync + 'static {
        async fn create_business_partner(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::CreateBusinessPartnerRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::CreateBusinessPartnerResponse>,
            tonic::Status,
        >;
        async fn get_business_partner(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::GetBusinessPartnerRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::GetBusinessPartnerResponse>,
            tonic::Status,
        >;
        async fn update_business_partner(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::UpdateBusinessPartnerRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::UpdateBusinessPartnerResponse>,
            tonic::Status,
        >;
        async fn list_business_partners(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::ListBusinessPartnersRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::ListBusinessPartnersResponse>,
            tonic::Status,
        >;
        async fn search_business_partners(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::SearchBusinessPartnersRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::SearchBusinessPartnersResponse>,
            tonic::Status,
        >;
        async fn change_business_partner_status(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusResponse>,
            tonic::Status,
        >;
        async fn add_business_partner_role(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::AddBusinessPartnerRoleRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::AddBusinessPartnerRoleResponse>,
            tonic::Status,
        >;
        async fn remove_business_partner_role(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleResponse>,
            tonic::Status,
        >;
        async fn add_business_partner_address(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::AddBusinessPartnerAddressRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::AddBusinessPartnerAddressResponse>,
            tonic::Status,
        >;
        async fn update_business_partner_address(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressResponse>,
            tonic::Status,
        >;
        async fn remove_business_partner_address(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressResponse>,
            tonic::Status,
        >;
        async fn add_business_partner_bank_account(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountResponse>,
            tonic::Status,
        >;
        async fn remove_business_partner_bank_account(
            &self,
            request: tonic::Request<crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct MasterDataServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> MasterDataServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for MasterDataServiceServer<T>
    where
        T: MasterDataService,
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
                "/killer.mdg.v1.MasterDataService/CreateBusinessPartner" => {
                    #[allow(non_camel_case_types)]
                    struct CreateBusinessPartnerSvc<T: MasterDataService>(pub Arc<T>);
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<crate::generated::killer_mdg_v1::CreateBusinessPartnerRequest>
                    for CreateBusinessPartnerSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::CreateBusinessPartnerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<crate::generated::killer_mdg_v1::CreateBusinessPartnerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::create_business_partner(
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
                        let method = CreateBusinessPartnerSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/GetBusinessPartner" => {
                    #[allow(non_camel_case_types)]
                    struct GetBusinessPartnerSvc<T: MasterDataService>(pub Arc<T>);
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<crate::generated::killer_mdg_v1::GetBusinessPartnerRequest>
                    for GetBusinessPartnerSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::GetBusinessPartnerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<crate::generated::killer_mdg_v1::GetBusinessPartnerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::get_business_partner(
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
                        let method = GetBusinessPartnerSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/UpdateBusinessPartner" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateBusinessPartnerSvc<T: MasterDataService>(pub Arc<T>);
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<crate::generated::killer_mdg_v1::UpdateBusinessPartnerRequest>
                    for UpdateBusinessPartnerSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::UpdateBusinessPartnerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<crate::generated::killer_mdg_v1::UpdateBusinessPartnerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::update_business_partner(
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
                        let method = UpdateBusinessPartnerSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/ListBusinessPartners" => {
                    #[allow(non_camel_case_types)]
                    struct ListBusinessPartnersSvc<T: MasterDataService>(pub Arc<T>);
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<crate::generated::killer_mdg_v1::ListBusinessPartnersRequest>
                    for ListBusinessPartnersSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::ListBusinessPartnersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<crate::generated::killer_mdg_v1::ListBusinessPartnersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::list_business_partners(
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
                        let method = ListBusinessPartnersSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/SearchBusinessPartners" => {
                    #[allow(non_camel_case_types)]
                    struct SearchBusinessPartnersSvc<T: MasterDataService>(pub Arc<T>);
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<crate::generated::killer_mdg_v1::SearchBusinessPartnersRequest>
                    for SearchBusinessPartnersSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::SearchBusinessPartnersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<crate::generated::killer_mdg_v1::SearchBusinessPartnersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::search_business_partners(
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
                        let method = SearchBusinessPartnersSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/ChangeBusinessPartnerStatus" => {
                    #[allow(non_camel_case_types)]
                    struct ChangeBusinessPartnerStatusSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusRequest,
                    > for ChangeBusinessPartnerStatusSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::ChangeBusinessPartnerStatusRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::change_business_partner_status(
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
                        let method = ChangeBusinessPartnerStatusSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/AddBusinessPartnerRole" => {
                    #[allow(non_camel_case_types)]
                    struct AddBusinessPartnerRoleSvc<T: MasterDataService>(pub Arc<T>);
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<crate::generated::killer_mdg_v1::AddBusinessPartnerRoleRequest>
                    for AddBusinessPartnerRoleSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::AddBusinessPartnerRoleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<crate::generated::killer_mdg_v1::AddBusinessPartnerRoleRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::add_business_partner_role(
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
                        let method = AddBusinessPartnerRoleSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/RemoveBusinessPartnerRole" => {
                    #[allow(non_camel_case_types)]
                    struct RemoveBusinessPartnerRoleSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleRequest,
                    > for RemoveBusinessPartnerRoleSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::RemoveBusinessPartnerRoleRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::remove_business_partner_role(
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
                        let method = RemoveBusinessPartnerRoleSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/AddBusinessPartnerAddress" => {
                    #[allow(non_camel_case_types)]
                    struct AddBusinessPartnerAddressSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::AddBusinessPartnerAddressRequest,
                    > for AddBusinessPartnerAddressSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::AddBusinessPartnerAddressResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::AddBusinessPartnerAddressRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::add_business_partner_address(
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
                        let method = AddBusinessPartnerAddressSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/UpdateBusinessPartnerAddress" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateBusinessPartnerAddressSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressRequest,
                    > for UpdateBusinessPartnerAddressSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::UpdateBusinessPartnerAddressRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::update_business_partner_address(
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
                        let method = UpdateBusinessPartnerAddressSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/RemoveBusinessPartnerAddress" => {
                    #[allow(non_camel_case_types)]
                    struct RemoveBusinessPartnerAddressSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressRequest,
                    > for RemoveBusinessPartnerAddressSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::RemoveBusinessPartnerAddressRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::remove_business_partner_address(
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
                        let method = RemoveBusinessPartnerAddressSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/AddBusinessPartnerBankAccount" => {
                    #[allow(non_camel_case_types)]
                    struct AddBusinessPartnerBankAccountSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountRequest,
                    > for AddBusinessPartnerBankAccountSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::AddBusinessPartnerBankAccountRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::add_business_partner_bank_account(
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
                        let method = AddBusinessPartnerBankAccountSvc(inner);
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
                "/killer.mdg.v1.MasterDataService/RemoveBusinessPartnerBankAccount" => {
                    #[allow(non_camel_case_types)]
                    struct RemoveBusinessPartnerBankAccountSvc<T: MasterDataService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MasterDataService,
                    > tonic::server::UnaryService<
                        crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountRequest,
                    > for RemoveBusinessPartnerBankAccountSvc<T> {
                        type Response = crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                crate::generated::killer_mdg_v1::RemoveBusinessPartnerBankAccountRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MasterDataService>::remove_business_partner_bank_account(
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
                        let method = RemoveBusinessPartnerBankAccountSvc(inner);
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
    impl<T> Clone for MasterDataServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "killer.mdg.v1.MasterDataService";
    impl<T> tonic::server::NamedService for MasterDataServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
