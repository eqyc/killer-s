// @generated
/// Generated client implementations.
pub mod financial_service_client {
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
    pub struct FinancialServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl FinancialServiceClient<tonic::transport::Channel> {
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
    impl<T> FinancialServiceClient<T>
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
        ) -> FinancialServiceClient<InterceptedService<T, F>>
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
            FinancialServiceClient::new(InterceptedService::new(inner, interceptor))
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
        pub async fn create_chart_of_accounts(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateChartOfAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateChartOfAccountsResponse>,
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
                "/killer.financial.v1.FinancialService/CreateChartOfAccounts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateChartOfAccounts",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_chart_of_accounts(
            &mut self,
            request: impl tonic::IntoRequest<super::GetChartOfAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetChartOfAccountsResponse>,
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
                "/killer.financial.v1.FinancialService/GetChartOfAccounts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetChartOfAccounts",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_chart_of_accounts(
            &mut self,
            request: impl tonic::IntoRequest<super::ListChartOfAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListChartOfAccountsResponse>,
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
                "/killer.financial.v1.FinancialService/ListChartOfAccounts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListChartOfAccounts",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_gl_account(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateGlAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateGlAccountResponse>,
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
                "/killer.financial.v1.FinancialService/CreateGLAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateGLAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_gl_account(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateGlAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateGlAccountResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateGLAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateGLAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_gl_account(
            &mut self,
            request: impl tonic::IntoRequest<super::GetGlAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountResponse>,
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
                "/killer.financial.v1.FinancialService/GetGLAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetGLAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_gl_accounts(
            &mut self,
            request: impl tonic::IntoRequest<super::ListGlAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListGlAccountsResponse>,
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
                "/killer.financial.v1.FinancialService/ListGLAccounts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListGLAccounts",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_gl_account_hierarchy(
            &mut self,
            request: impl tonic::IntoRequest<super::GetGlAccountHierarchyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountHierarchyResponse>,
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
                "/killer.financial.v1.FinancialService/GetGLAccountHierarchy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetGLAccountHierarchy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_company_code(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCompanyCodeResponse>,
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
                "/killer.financial.v1.FinancialService/CreateCompanyCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateCompanyCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_company_code(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateCompanyCodeResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateCompanyCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateCompanyCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_company_code(
            &mut self,
            request: impl tonic::IntoRequest<super::GetCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCompanyCodeResponse>,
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
                "/killer.financial.v1.FinancialService/GetCompanyCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetCompanyCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_company_codes(
            &mut self,
            request: impl tonic::IntoRequest<super::ListCompanyCodesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListCompanyCodesResponse>,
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
                "/killer.financial.v1.FinancialService/ListCompanyCodes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListCompanyCodes",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_fiscal_year_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateFiscalYearVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFiscalYearVariantResponse>,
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
                "/killer.financial.v1.FinancialService/CreateFiscalYearVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateFiscalYearVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_fiscal_year_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::GetFiscalYearVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFiscalYearVariantResponse>,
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
                "/killer.financial.v1.FinancialService/GetFiscalYearVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetFiscalYearVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_fiscal_year_variants(
            &mut self,
            request: impl tonic::IntoRequest<super::ListFiscalYearVariantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFiscalYearVariantsResponse>,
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
                "/killer.financial.v1.FinancialService/ListFiscalYearVariants",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListFiscalYearVariants",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_exchange_rate(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateExchangeRateRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateExchangeRateResponse>,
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
                "/killer.financial.v1.FinancialService/CreateExchangeRate",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateExchangeRate",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_exchange_rate(
            &mut self,
            request: impl tonic::IntoRequest<super::GetExchangeRateRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetExchangeRateResponse>,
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
                "/killer.financial.v1.FinancialService/GetExchangeRate",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetExchangeRate",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_exchange_rates(
            &mut self,
            request: impl tonic::IntoRequest<super::ListExchangeRatesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListExchangeRatesResponse>,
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
                "/killer.financial.v1.FinancialService/ListExchangeRates",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListExchangeRates",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_exchange_rates_auto(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateExchangeRatesAutoRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateExchangeRatesAutoResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateExchangeRatesAuto",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateExchangeRatesAuto",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_document(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDocumentResponse>,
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
                "/killer.financial.v1.FinancialService/CreateDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_document(
            &mut self,
            request: impl tonic::IntoRequest<super::PostDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostDocumentResponse>,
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
                "/killer.financial.v1.FinancialService/PostDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "PostDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reverse_document(
            &mut self,
            request: impl tonic::IntoRequest<super::ReverseDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseDocumentResponse>,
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
                "/killer.financial.v1.FinancialService/ReverseDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ReverseDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_document(
            &mut self,
            request: impl tonic::IntoRequest<super::GetDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDocumentResponse>,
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
                "/killer.financial.v1.FinancialService/GetDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_documents(
            &mut self,
            request: impl tonic::IntoRequest<super::ListDocumentsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListDocumentsResponse>,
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
                "/killer.financial.v1.FinancialService/ListDocuments",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListDocuments",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn clear_documents(
            &mut self,
            request: impl tonic::IntoRequest<super::ClearDocumentsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ClearDocumentsResponse>,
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
                "/killer.financial.v1.FinancialService/ClearDocuments",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ClearDocuments",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_gl_account_balance(
            &mut self,
            request: impl tonic::IntoRequest<super::GetGlAccountBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountBalanceResponse>,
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
                "/killer.financial.v1.FinancialService/GetGLAccountBalance",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetGLAccountBalance",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_gl_account_line_items(
            &mut self,
            request: impl tonic::IntoRequest<super::GetGlAccountLineItemsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountLineItemsResponse>,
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
                "/killer.financial.v1.FinancialService/GetGLAccountLineItems",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetGLAccountLineItems",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_customer_balance(
            &mut self,
            request: impl tonic::IntoRequest<super::GetCustomerBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCustomerBalanceResponse>,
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
                "/killer.financial.v1.FinancialService/GetCustomerBalance",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetCustomerBalance",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_vendor_balance(
            &mut self,
            request: impl tonic::IntoRequest<super::GetVendorBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetVendorBalanceResponse>,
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
                "/killer.financial.v1.FinancialService/GetVendorBalance",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetVendorBalance",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_cost_center(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateCostCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCostCenterResponse>,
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
                "/killer.financial.v1.FinancialService/CreateCostCenter",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateCostCenter",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_cost_center(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateCostCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateCostCenterResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateCostCenter",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateCostCenter",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_cost_center(
            &mut self,
            request: impl tonic::IntoRequest<super::GetCostCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCostCenterResponse>,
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
                "/killer.financial.v1.FinancialService/GetCostCenter",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetCostCenter",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_cost_centers(
            &mut self,
            request: impl tonic::IntoRequest<super::ListCostCentersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListCostCentersResponse>,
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
                "/killer.financial.v1.FinancialService/ListCostCenters",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListCostCenters",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_cost_center_hierarchy(
            &mut self,
            request: impl tonic::IntoRequest<super::GetCostCenterHierarchyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCostCenterHierarchyResponse>,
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
                "/killer.financial.v1.FinancialService/GetCostCenterHierarchy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetCostCenterHierarchy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_profit_center(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateProfitCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateProfitCenterResponse>,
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
                "/killer.financial.v1.FinancialService/CreateProfitCenter",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateProfitCenter",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_profit_center(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateProfitCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateProfitCenterResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateProfitCenter",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateProfitCenter",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_profit_center(
            &mut self,
            request: impl tonic::IntoRequest<super::GetProfitCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetProfitCenterResponse>,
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
                "/killer.financial.v1.FinancialService/GetProfitCenter",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetProfitCenter",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_profit_centers(
            &mut self,
            request: impl tonic::IntoRequest<super::ListProfitCentersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListProfitCentersResponse>,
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
                "/killer.financial.v1.FinancialService/ListProfitCenters",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListProfitCenters",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_profit_center_hierarchy(
            &mut self,
            request: impl tonic::IntoRequest<super::GetProfitCenterHierarchyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetProfitCenterHierarchyResponse>,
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
                "/killer.financial.v1.FinancialService/GetProfitCenterHierarchy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetProfitCenterHierarchy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_document_type(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateDocumentTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDocumentTypeResponse>,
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
                "/killer.financial.v1.FinancialService/CreateDocumentType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateDocumentType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_document_type(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateDocumentTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateDocumentTypeResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateDocumentType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateDocumentType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_document_type(
            &mut self,
            request: impl tonic::IntoRequest<super::GetDocumentTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDocumentTypeResponse>,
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
                "/killer.financial.v1.FinancialService/GetDocumentType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetDocumentType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_document_types(
            &mut self,
            request: impl tonic::IntoRequest<super::ListDocumentTypesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListDocumentTypesResponse>,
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
                "/killer.financial.v1.FinancialService/ListDocumentTypes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListDocumentTypes",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_posting_period_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePostingPeriodVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePostingPeriodVariantResponse>,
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
                "/killer.financial.v1.FinancialService/CreatePostingPeriodVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreatePostingPeriodVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_posting_period_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdatePostingPeriodVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdatePostingPeriodVariantResponse>,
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
                "/killer.financial.v1.FinancialService/UpdatePostingPeriodVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdatePostingPeriodVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_posting_period_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPostingPeriodVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPostingPeriodVariantResponse>,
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
                "/killer.financial.v1.FinancialService/GetPostingPeriodVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetPostingPeriodVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_posting_period_variants(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPostingPeriodVariantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPostingPeriodVariantsResponse>,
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
                "/killer.financial.v1.FinancialService/ListPostingPeriodVariants",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListPostingPeriodVariants",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn open_posting_periods(
            &mut self,
            request: impl tonic::IntoRequest<super::OpenPostingPeriodsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::OpenPostingPeriodsResponse>,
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
                "/killer.financial.v1.FinancialService/OpenPostingPeriods",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "OpenPostingPeriods",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn close_posting_periods(
            &mut self,
            request: impl tonic::IntoRequest<super::ClosePostingPeriodsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ClosePostingPeriodsResponse>,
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
                "/killer.financial.v1.FinancialService/ClosePostingPeriods",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ClosePostingPeriods",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_tax_code(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateTaxCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateTaxCodeResponse>,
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
                "/killer.financial.v1.FinancialService/CreateTaxCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateTaxCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_tax_code(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateTaxCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateTaxCodeResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateTaxCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateTaxCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_tax_code(
            &mut self,
            request: impl tonic::IntoRequest<super::GetTaxCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetTaxCodeResponse>,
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
                "/killer.financial.v1.FinancialService/GetTaxCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.financial.v1.FinancialService", "GetTaxCode"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_tax_codes(
            &mut self,
            request: impl tonic::IntoRequest<super::ListTaxCodesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListTaxCodesResponse>,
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
                "/killer.financial.v1.FinancialService/ListTaxCodes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListTaxCodes",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_ledger(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateLedgerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateLedgerResponse>,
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
                "/killer.financial.v1.FinancialService/CreateLedger",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateLedger",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_ledger(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateLedgerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateLedgerResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateLedger",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateLedger",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_ledger(
            &mut self,
            request: impl tonic::IntoRequest<super::GetLedgerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetLedgerResponse>,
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
                "/killer.financial.v1.FinancialService/GetLedger",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.financial.v1.FinancialService", "GetLedger"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_ledgers(
            &mut self,
            request: impl tonic::IntoRequest<super::ListLedgersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListLedgersResponse>,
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
                "/killer.financial.v1.FinancialService/ListLedgers",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListLedgers",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn assign_ledger_to_company_code(
            &mut self,
            request: impl tonic::IntoRequest<super::AssignLedgerToCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AssignLedgerToCompanyCodeResponse>,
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
                "/killer.financial.v1.FinancialService/AssignLedgerToCompanyCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "AssignLedgerToCompanyCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_asset(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateAssetResponse>,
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
                "/killer.financial.v1.FinancialService/CreateAsset",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateAsset",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_asset(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateAssetResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateAsset",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateAsset",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_asset(
            &mut self,
            request: impl tonic::IntoRequest<super::GetAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAssetResponse>,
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
                "/killer.financial.v1.FinancialService/GetAsset",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.financial.v1.FinancialService", "GetAsset"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_assets(
            &mut self,
            request: impl tonic::IntoRequest<super::ListAssetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListAssetsResponse>,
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
                "/killer.financial.v1.FinancialService/ListAssets",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.financial.v1.FinancialService", "ListAssets"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn depreciate_assets(
            &mut self,
            request: impl tonic::IntoRequest<super::DepreciateAssetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::DepreciateAssetsResponse>,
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
                "/killer.financial.v1.FinancialService/DepreciateAssets",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "DepreciateAssets",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn retire_asset(
            &mut self,
            request: impl tonic::IntoRequest<super::RetireAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RetireAssetResponse>,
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
                "/killer.financial.v1.FinancialService/RetireAsset",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "RetireAsset",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_asset_balance(
            &mut self,
            request: impl tonic::IntoRequest<super::GetAssetBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAssetBalanceResponse>,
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
                "/killer.financial.v1.FinancialService/GetAssetBalance",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetAssetBalance",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_vendor(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVendorResponse>,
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
                "/killer.financial.v1.FinancialService/CreateVendor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateVendor",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_customer(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateCustomerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCustomerResponse>,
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
                "/killer.financial.v1.FinancialService/CreateCustomer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateCustomer",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_invoice(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateInvoiceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInvoiceResponse>,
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
                "/killer.financial.v1.FinancialService/CreateInvoice",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateInvoice",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn process_payment(
            &mut self,
            request: impl tonic::IntoRequest<super::ProcessPaymentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ProcessPaymentResponse>,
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
                "/killer.financial.v1.FinancialService/ProcessPayment",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ProcessPayment",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn dunning_process(
            &mut self,
            request: impl tonic::IntoRequest<super::DunningProcessRequest>,
        ) -> std::result::Result<
            tonic::Response<super::DunningProcessResponse>,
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
                "/killer.financial.v1.FinancialService/DunningProcess",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "DunningProcess",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_overdue_invoices(
            &mut self,
            request: impl tonic::IntoRequest<super::GetOverdueInvoicesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetOverdueInvoicesResponse>,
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
                "/killer.financial.v1.FinancialService/GetOverdueInvoices",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetOverdueInvoices",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_account_determination_rule(
            &mut self,
            request: impl tonic::IntoRequest<
                super::CreateAccountDeterminationRuleRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::CreateAccountDeterminationRuleResponse>,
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
                "/killer.financial.v1.FinancialService/CreateAccountDeterminationRule",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateAccountDeterminationRule",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_account_determination_rule(
            &mut self,
            request: impl tonic::IntoRequest<
                super::UpdateAccountDeterminationRuleRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::UpdateAccountDeterminationRuleResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateAccountDeterminationRule",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateAccountDeterminationRule",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_account_determination_rule(
            &mut self,
            request: impl tonic::IntoRequest<super::GetAccountDeterminationRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAccountDeterminationRuleResponse>,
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
                "/killer.financial.v1.FinancialService/GetAccountDeterminationRule",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetAccountDeterminationRule",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_account_determination_rules(
            &mut self,
            request: impl tonic::IntoRequest<super::ListAccountDeterminationRulesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListAccountDeterminationRulesResponse>,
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
                "/killer.financial.v1.FinancialService/ListAccountDeterminationRules",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListAccountDeterminationRules",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_internal_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInternalOrderResponse>,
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
                "/killer.financial.v1.FinancialService/CreateInternalOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateInternalOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_internal_order(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateInternalOrderResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateInternalOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateInternalOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_internal_order(
            &mut self,
            request: impl tonic::IntoRequest<super::GetInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetInternalOrderResponse>,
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
                "/killer.financial.v1.FinancialService/GetInternalOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetInternalOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_internal_orders(
            &mut self,
            request: impl tonic::IntoRequest<super::ListInternalOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListInternalOrdersResponse>,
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
                "/killer.financial.v1.FinancialService/ListInternalOrders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListInternalOrders",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn settle_internal_order(
            &mut self,
            request: impl tonic::IntoRequest<super::SettleInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SettleInternalOrderResponse>,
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
                "/killer.financial.v1.FinancialService/SettleInternalOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "SettleInternalOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_bank_account(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBankAccountResponse>,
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
                "/killer.financial.v1.FinancialService/CreateBankAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateBankAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_bank_account(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateBankAccountResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateBankAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateBankAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_bank_account(
            &mut self,
            request: impl tonic::IntoRequest<super::GetBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBankAccountResponse>,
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
                "/killer.financial.v1.FinancialService/GetBankAccount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetBankAccount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_bank_accounts(
            &mut self,
            request: impl tonic::IntoRequest<super::ListBankAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBankAccountsResponse>,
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
                "/killer.financial.v1.FinancialService/ListBankAccounts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListBankAccounts",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reconcile_bank_statement(
            &mut self,
            request: impl tonic::IntoRequest<super::ReconcileBankStatementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReconcileBankStatementResponse>,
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
                "/killer.financial.v1.FinancialService/ReconcileBankStatement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ReconcileBankStatement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_cash_position(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateCashPositionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCashPositionResponse>,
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
                "/killer.financial.v1.FinancialService/CreateCashPosition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateCashPosition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_cash_position(
            &mut self,
            request: impl tonic::IntoRequest<super::GetCashPositionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCashPositionResponse>,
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
                "/killer.financial.v1.FinancialService/GetCashPosition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetCashPosition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn forecast_liquidity(
            &mut self,
            request: impl tonic::IntoRequest<super::ForecastLiquidityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ForecastLiquidityResponse>,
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
                "/killer.financial.v1.FinancialService/ForecastLiquidity",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ForecastLiquidity",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_hedging_instrument(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateHedgingInstrumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateHedgingInstrumentResponse>,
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
                "/killer.financial.v1.FinancialService/CreateHedgingInstrument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateHedgingInstrument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn value_hedging_instrument(
            &mut self,
            request: impl tonic::IntoRequest<super::ValueHedgingInstrumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ValueHedgingInstrumentResponse>,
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
                "/killer.financial.v1.FinancialService/ValueHedgingInstrument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ValueHedgingInstrument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_period_end_closing(
            &mut self,
            request: impl tonic::IntoRequest<super::RunPeriodEndClosingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunPeriodEndClosingResponse>,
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
                "/killer.financial.v1.FinancialService/RunPeriodEndClosing",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "RunPeriodEndClosing",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn generate_financial_statements(
            &mut self,
            request: impl tonic::IntoRequest<super::GenerateFinancialStatementsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GenerateFinancialStatementsResponse>,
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
                "/killer.financial.v1.FinancialService/GenerateFinancialStatements",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GenerateFinancialStatements",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_consolidation_entry(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateConsolidationEntryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateConsolidationEntryResponse>,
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
                "/killer.financial.v1.FinancialService/CreateConsolidationEntry",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateConsolidationEntry",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_consolidation_unit(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateConsolidationUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateConsolidationUnitResponse>,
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
                "/killer.financial.v1.FinancialService/CreateConsolidationUnit",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateConsolidationUnit",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_consolidation(
            &mut self,
            request: impl tonic::IntoRequest<super::RunConsolidationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunConsolidationResponse>,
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
                "/killer.financial.v1.FinancialService/RunConsolidation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "RunConsolidation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_consolidated_report(
            &mut self,
            request: impl tonic::IntoRequest<super::GetConsolidatedReportRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetConsolidatedReportResponse>,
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
                "/killer.financial.v1.FinancialService/GetConsolidatedReport",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetConsolidatedReport",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_budget(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateBudgetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBudgetResponse>,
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
                "/killer.financial.v1.FinancialService/CreateBudget",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateBudget",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_budget(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateBudgetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateBudgetResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateBudget",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateBudget",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_budget(
            &mut self,
            request: impl tonic::IntoRequest<super::GetBudgetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBudgetResponse>,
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
                "/killer.financial.v1.FinancialService/GetBudget",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.financial.v1.FinancialService", "GetBudget"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_budgets(
            &mut self,
            request: impl tonic::IntoRequest<super::ListBudgetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBudgetsResponse>,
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
                "/killer.financial.v1.FinancialService/ListBudgets",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListBudgets",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn check_budget_availability(
            &mut self,
            request: impl tonic::IntoRequest<super::CheckBudgetAvailabilityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckBudgetAvailabilityResponse>,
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
                "/killer.financial.v1.FinancialService/CheckBudgetAvailability",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CheckBudgetAvailability",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_material(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMaterialResponse>,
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
                "/killer.financial.v1.FinancialService/CreateMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateMaterial",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_material(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateMaterialResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateMaterial",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialResponse>,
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
                "/killer.financial.v1.FinancialService/GetMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetMaterial",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_materials(
            &mut self,
            request: impl tonic::IntoRequest<super::ListMaterialsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListMaterialsResponse>,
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
                "/killer.financial.v1.FinancialService/ListMaterials",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListMaterials",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_inventory_movement(
            &mut self,
            request: impl tonic::IntoRequest<super::PostInventoryMovementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostInventoryMovementResponse>,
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
                "/killer.financial.v1.FinancialService/PostInventoryMovement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "PostInventoryMovement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_inventory_balance(
            &mut self,
            request: impl tonic::IntoRequest<super::GetInventoryBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetInventoryBalanceResponse>,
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
                "/killer.financial.v1.FinancialService/GetInventoryBalance",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetInventoryBalance",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn value_inventory(
            &mut self,
            request: impl tonic::IntoRequest<super::ValueInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ValueInventoryResponse>,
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
                "/killer.financial.v1.FinancialService/ValueInventory",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ValueInventory",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_special_gl_indicator(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSpecialGlIndicatorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSpecialGlIndicatorResponse>,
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
                "/killer.financial.v1.FinancialService/CreateSpecialGLIndicator",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateSpecialGLIndicator",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_special_gl_indicator(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSpecialGlIndicatorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSpecialGlIndicatorResponse>,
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
                "/killer.financial.v1.FinancialService/GetSpecialGLIndicator",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetSpecialGLIndicator",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_special_gl_indicators(
            &mut self,
            request: impl tonic::IntoRequest<super::ListSpecialGlIndicatorsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSpecialGlIndicatorsResponse>,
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
                "/killer.financial.v1.FinancialService/ListSpecialGLIndicators",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListSpecialGLIndicators",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_special_gl_document(
            &mut self,
            request: impl tonic::IntoRequest<super::PostSpecialGlDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostSpecialGlDocumentResponse>,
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
                "/killer.financial.v1.FinancialService/PostSpecialGLDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "PostSpecialGLDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_number_range(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNumberRangeResponse>,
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
                "/killer.financial.v1.FinancialService/CreateNumberRange",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateNumberRange",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_number_range(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateNumberRangeResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateNumberRange",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateNumberRange",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_number_range(
            &mut self,
            request: impl tonic::IntoRequest<super::GetNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetNumberRangeResponse>,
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
                "/killer.financial.v1.FinancialService/GetNumberRange",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetNumberRange",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_number_ranges(
            &mut self,
            request: impl tonic::IntoRequest<super::ListNumberRangesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListNumberRangesResponse>,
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
                "/killer.financial.v1.FinancialService/ListNumberRanges",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListNumberRanges",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_foreign_currency_valuation(
            &mut self,
            request: impl tonic::IntoRequest<super::RunForeignCurrencyValuationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunForeignCurrencyValuationResponse>,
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
                "/killer.financial.v1.FinancialService/RunForeignCurrencyValuation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "RunForeignCurrencyValuation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_balance_carry_forward(
            &mut self,
            request: impl tonic::IntoRequest<super::RunBalanceCarryForwardRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunBalanceCarryForwardResponse>,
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
                "/killer.financial.v1.FinancialService/RunBalanceCarryForward",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "RunBalanceCarryForward",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_financial_statement_version(
            &mut self,
            request: impl tonic::IntoRequest<
                super::CreateFinancialStatementVersionRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::CreateFinancialStatementVersionResponse>,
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
                "/killer.financial.v1.FinancialService/CreateFinancialStatementVersion",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateFinancialStatementVersion",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_financial_statement_version(
            &mut self,
            request: impl tonic::IntoRequest<super::GetFinancialStatementVersionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFinancialStatementVersionResponse>,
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
                "/killer.financial.v1.FinancialService/GetFinancialStatementVersion",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetFinancialStatementVersion",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_financial_statement_versions(
            &mut self,
            request: impl tonic::IntoRequest<
                super::ListFinancialStatementVersionsRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::ListFinancialStatementVersionsResponse>,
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
                "/killer.financial.v1.FinancialService/ListFinancialStatementVersions",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListFinancialStatementVersions",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn assign_charts_of_accounts_to_company_code(
            &mut self,
            request: impl tonic::IntoRequest<
                super::AssignChartsOfAccountsToCompanyCodeRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::AssignChartsOfAccountsToCompanyCodeResponse>,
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
                "/killer.financial.v1.FinancialService/AssignChartsOfAccountsToCompanyCode",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "AssignChartsOfAccountsToCompanyCode",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_field_status_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateFieldStatusVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFieldStatusVariantResponse>,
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
                "/killer.financial.v1.FinancialService/CreateFieldStatusVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateFieldStatusVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_field_status_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateFieldStatusVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateFieldStatusVariantResponse>,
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
                "/killer.financial.v1.FinancialService/UpdateFieldStatusVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "UpdateFieldStatusVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_field_status_variant(
            &mut self,
            request: impl tonic::IntoRequest<super::GetFieldStatusVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFieldStatusVariantResponse>,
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
                "/killer.financial.v1.FinancialService/GetFieldStatusVariant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetFieldStatusVariant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_field_status_variants(
            &mut self,
            request: impl tonic::IntoRequest<super::ListFieldStatusVariantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFieldStatusVariantsResponse>,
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
                "/killer.financial.v1.FinancialService/ListFieldStatusVariants",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListFieldStatusVariants",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_functional_area(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateFunctionalAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFunctionalAreaResponse>,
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
                "/killer.financial.v1.FinancialService/CreateFunctionalArea",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateFunctionalArea",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_functional_area(
            &mut self,
            request: impl tonic::IntoRequest<super::GetFunctionalAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFunctionalAreaResponse>,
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
                "/killer.financial.v1.FinancialService/GetFunctionalArea",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetFunctionalArea",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_functional_areas(
            &mut self,
            request: impl tonic::IntoRequest<super::ListFunctionalAreasRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFunctionalAreasResponse>,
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
                "/killer.financial.v1.FinancialService/ListFunctionalAreas",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListFunctionalAreas",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_business_area(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateBusinessAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBusinessAreaResponse>,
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
                "/killer.financial.v1.FinancialService/CreateBusinessArea",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "CreateBusinessArea",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_business_area(
            &mut self,
            request: impl tonic::IntoRequest<super::GetBusinessAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBusinessAreaResponse>,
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
                "/killer.financial.v1.FinancialService/GetBusinessArea",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GetBusinessArea",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_business_areas(
            &mut self,
            request: impl tonic::IntoRequest<super::ListBusinessAreasRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBusinessAreasResponse>,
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
                "/killer.financial.v1.FinancialService/ListBusinessAreas",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ListBusinessAreas",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_bad_debt_provision(
            &mut self,
            request: impl tonic::IntoRequest<super::RunBadDebtProvisionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunBadDebtProvisionResponse>,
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
                "/killer.financial.v1.FinancialService/RunBadDebtProvision",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "RunBadDebtProvision",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn generate_reconciliation_statement(
            &mut self,
            request: impl tonic::IntoRequest<
                super::GenerateReconciliationStatementRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::GenerateReconciliationStatementResponse>,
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
                "/killer.financial.v1.FinancialService/GenerateReconciliationStatement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "GenerateReconciliationStatement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn clear_documents_advanced(
            &mut self,
            request: impl tonic::IntoRequest<super::ClearDocumentsAdvancedRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ClearDocumentsAdvancedResponse>,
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
                "/killer.financial.v1.FinancialService/ClearDocumentsAdvanced",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ClearDocumentsAdvanced",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reset_clearing(
            &mut self,
            request: impl tonic::IntoRequest<super::ResetClearingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ResetClearingResponse>,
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
                "/killer.financial.v1.FinancialService/ResetClearing",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ResetClearing",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reverse_document_advanced(
            &mut self,
            request: impl tonic::IntoRequest<super::ReverseDocumentAdvancedRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseDocumentAdvancedResponse>,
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
                "/killer.financial.v1.FinancialService/ReverseDocumentAdvanced",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.financial.v1.FinancialService",
                        "ReverseDocumentAdvanced",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod financial_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with FinancialServiceServer.
    #[async_trait]
    pub trait FinancialService: std::marker::Send + std::marker::Sync + 'static {
        async fn create_chart_of_accounts(
            &self,
            request: tonic::Request<super::CreateChartOfAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateChartOfAccountsResponse>,
            tonic::Status,
        >;
        async fn get_chart_of_accounts(
            &self,
            request: tonic::Request<super::GetChartOfAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetChartOfAccountsResponse>,
            tonic::Status,
        >;
        async fn list_chart_of_accounts(
            &self,
            request: tonic::Request<super::ListChartOfAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListChartOfAccountsResponse>,
            tonic::Status,
        >;
        async fn create_gl_account(
            &self,
            request: tonic::Request<super::CreateGlAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateGlAccountResponse>,
            tonic::Status,
        >;
        async fn update_gl_account(
            &self,
            request: tonic::Request<super::UpdateGlAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateGlAccountResponse>,
            tonic::Status,
        >;
        async fn get_gl_account(
            &self,
            request: tonic::Request<super::GetGlAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountResponse>,
            tonic::Status,
        >;
        async fn list_gl_accounts(
            &self,
            request: tonic::Request<super::ListGlAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListGlAccountsResponse>,
            tonic::Status,
        >;
        async fn get_gl_account_hierarchy(
            &self,
            request: tonic::Request<super::GetGlAccountHierarchyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountHierarchyResponse>,
            tonic::Status,
        >;
        async fn create_company_code(
            &self,
            request: tonic::Request<super::CreateCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCompanyCodeResponse>,
            tonic::Status,
        >;
        async fn update_company_code(
            &self,
            request: tonic::Request<super::UpdateCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateCompanyCodeResponse>,
            tonic::Status,
        >;
        async fn get_company_code(
            &self,
            request: tonic::Request<super::GetCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCompanyCodeResponse>,
            tonic::Status,
        >;
        async fn list_company_codes(
            &self,
            request: tonic::Request<super::ListCompanyCodesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListCompanyCodesResponse>,
            tonic::Status,
        >;
        async fn create_fiscal_year_variant(
            &self,
            request: tonic::Request<super::CreateFiscalYearVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFiscalYearVariantResponse>,
            tonic::Status,
        >;
        async fn get_fiscal_year_variant(
            &self,
            request: tonic::Request<super::GetFiscalYearVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFiscalYearVariantResponse>,
            tonic::Status,
        >;
        async fn list_fiscal_year_variants(
            &self,
            request: tonic::Request<super::ListFiscalYearVariantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFiscalYearVariantsResponse>,
            tonic::Status,
        >;
        async fn create_exchange_rate(
            &self,
            request: tonic::Request<super::CreateExchangeRateRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateExchangeRateResponse>,
            tonic::Status,
        >;
        async fn get_exchange_rate(
            &self,
            request: tonic::Request<super::GetExchangeRateRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetExchangeRateResponse>,
            tonic::Status,
        >;
        async fn list_exchange_rates(
            &self,
            request: tonic::Request<super::ListExchangeRatesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListExchangeRatesResponse>,
            tonic::Status,
        >;
        async fn update_exchange_rates_auto(
            &self,
            request: tonic::Request<super::UpdateExchangeRatesAutoRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateExchangeRatesAutoResponse>,
            tonic::Status,
        >;
        async fn create_document(
            &self,
            request: tonic::Request<super::CreateDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDocumentResponse>,
            tonic::Status,
        >;
        async fn post_document(
            &self,
            request: tonic::Request<super::PostDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostDocumentResponse>,
            tonic::Status,
        >;
        async fn reverse_document(
            &self,
            request: tonic::Request<super::ReverseDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseDocumentResponse>,
            tonic::Status,
        >;
        async fn get_document(
            &self,
            request: tonic::Request<super::GetDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDocumentResponse>,
            tonic::Status,
        >;
        async fn list_documents(
            &self,
            request: tonic::Request<super::ListDocumentsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListDocumentsResponse>,
            tonic::Status,
        >;
        async fn clear_documents(
            &self,
            request: tonic::Request<super::ClearDocumentsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ClearDocumentsResponse>,
            tonic::Status,
        >;
        async fn get_gl_account_balance(
            &self,
            request: tonic::Request<super::GetGlAccountBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountBalanceResponse>,
            tonic::Status,
        >;
        async fn get_gl_account_line_items(
            &self,
            request: tonic::Request<super::GetGlAccountLineItemsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetGlAccountLineItemsResponse>,
            tonic::Status,
        >;
        async fn get_customer_balance(
            &self,
            request: tonic::Request<super::GetCustomerBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCustomerBalanceResponse>,
            tonic::Status,
        >;
        async fn get_vendor_balance(
            &self,
            request: tonic::Request<super::GetVendorBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetVendorBalanceResponse>,
            tonic::Status,
        >;
        async fn create_cost_center(
            &self,
            request: tonic::Request<super::CreateCostCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCostCenterResponse>,
            tonic::Status,
        >;
        async fn update_cost_center(
            &self,
            request: tonic::Request<super::UpdateCostCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateCostCenterResponse>,
            tonic::Status,
        >;
        async fn get_cost_center(
            &self,
            request: tonic::Request<super::GetCostCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCostCenterResponse>,
            tonic::Status,
        >;
        async fn list_cost_centers(
            &self,
            request: tonic::Request<super::ListCostCentersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListCostCentersResponse>,
            tonic::Status,
        >;
        async fn get_cost_center_hierarchy(
            &self,
            request: tonic::Request<super::GetCostCenterHierarchyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCostCenterHierarchyResponse>,
            tonic::Status,
        >;
        async fn create_profit_center(
            &self,
            request: tonic::Request<super::CreateProfitCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateProfitCenterResponse>,
            tonic::Status,
        >;
        async fn update_profit_center(
            &self,
            request: tonic::Request<super::UpdateProfitCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateProfitCenterResponse>,
            tonic::Status,
        >;
        async fn get_profit_center(
            &self,
            request: tonic::Request<super::GetProfitCenterRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetProfitCenterResponse>,
            tonic::Status,
        >;
        async fn list_profit_centers(
            &self,
            request: tonic::Request<super::ListProfitCentersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListProfitCentersResponse>,
            tonic::Status,
        >;
        async fn get_profit_center_hierarchy(
            &self,
            request: tonic::Request<super::GetProfitCenterHierarchyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetProfitCenterHierarchyResponse>,
            tonic::Status,
        >;
        async fn create_document_type(
            &self,
            request: tonic::Request<super::CreateDocumentTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateDocumentTypeResponse>,
            tonic::Status,
        >;
        async fn update_document_type(
            &self,
            request: tonic::Request<super::UpdateDocumentTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateDocumentTypeResponse>,
            tonic::Status,
        >;
        async fn get_document_type(
            &self,
            request: tonic::Request<super::GetDocumentTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetDocumentTypeResponse>,
            tonic::Status,
        >;
        async fn list_document_types(
            &self,
            request: tonic::Request<super::ListDocumentTypesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListDocumentTypesResponse>,
            tonic::Status,
        >;
        async fn create_posting_period_variant(
            &self,
            request: tonic::Request<super::CreatePostingPeriodVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePostingPeriodVariantResponse>,
            tonic::Status,
        >;
        async fn update_posting_period_variant(
            &self,
            request: tonic::Request<super::UpdatePostingPeriodVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdatePostingPeriodVariantResponse>,
            tonic::Status,
        >;
        async fn get_posting_period_variant(
            &self,
            request: tonic::Request<super::GetPostingPeriodVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPostingPeriodVariantResponse>,
            tonic::Status,
        >;
        async fn list_posting_period_variants(
            &self,
            request: tonic::Request<super::ListPostingPeriodVariantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPostingPeriodVariantsResponse>,
            tonic::Status,
        >;
        async fn open_posting_periods(
            &self,
            request: tonic::Request<super::OpenPostingPeriodsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::OpenPostingPeriodsResponse>,
            tonic::Status,
        >;
        async fn close_posting_periods(
            &self,
            request: tonic::Request<super::ClosePostingPeriodsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ClosePostingPeriodsResponse>,
            tonic::Status,
        >;
        async fn create_tax_code(
            &self,
            request: tonic::Request<super::CreateTaxCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateTaxCodeResponse>,
            tonic::Status,
        >;
        async fn update_tax_code(
            &self,
            request: tonic::Request<super::UpdateTaxCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateTaxCodeResponse>,
            tonic::Status,
        >;
        async fn get_tax_code(
            &self,
            request: tonic::Request<super::GetTaxCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetTaxCodeResponse>,
            tonic::Status,
        >;
        async fn list_tax_codes(
            &self,
            request: tonic::Request<super::ListTaxCodesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListTaxCodesResponse>,
            tonic::Status,
        >;
        async fn create_ledger(
            &self,
            request: tonic::Request<super::CreateLedgerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateLedgerResponse>,
            tonic::Status,
        >;
        async fn update_ledger(
            &self,
            request: tonic::Request<super::UpdateLedgerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateLedgerResponse>,
            tonic::Status,
        >;
        async fn get_ledger(
            &self,
            request: tonic::Request<super::GetLedgerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetLedgerResponse>,
            tonic::Status,
        >;
        async fn list_ledgers(
            &self,
            request: tonic::Request<super::ListLedgersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListLedgersResponse>,
            tonic::Status,
        >;
        async fn assign_ledger_to_company_code(
            &self,
            request: tonic::Request<super::AssignLedgerToCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AssignLedgerToCompanyCodeResponse>,
            tonic::Status,
        >;
        async fn create_asset(
            &self,
            request: tonic::Request<super::CreateAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateAssetResponse>,
            tonic::Status,
        >;
        async fn update_asset(
            &self,
            request: tonic::Request<super::UpdateAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateAssetResponse>,
            tonic::Status,
        >;
        async fn get_asset(
            &self,
            request: tonic::Request<super::GetAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAssetResponse>,
            tonic::Status,
        >;
        async fn list_assets(
            &self,
            request: tonic::Request<super::ListAssetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListAssetsResponse>,
            tonic::Status,
        >;
        async fn depreciate_assets(
            &self,
            request: tonic::Request<super::DepreciateAssetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::DepreciateAssetsResponse>,
            tonic::Status,
        >;
        async fn retire_asset(
            &self,
            request: tonic::Request<super::RetireAssetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RetireAssetResponse>,
            tonic::Status,
        >;
        async fn get_asset_balance(
            &self,
            request: tonic::Request<super::GetAssetBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAssetBalanceResponse>,
            tonic::Status,
        >;
        async fn create_vendor(
            &self,
            request: tonic::Request<super::CreateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVendorResponse>,
            tonic::Status,
        >;
        async fn create_customer(
            &self,
            request: tonic::Request<super::CreateCustomerRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCustomerResponse>,
            tonic::Status,
        >;
        async fn create_invoice(
            &self,
            request: tonic::Request<super::CreateInvoiceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInvoiceResponse>,
            tonic::Status,
        >;
        async fn process_payment(
            &self,
            request: tonic::Request<super::ProcessPaymentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ProcessPaymentResponse>,
            tonic::Status,
        >;
        async fn dunning_process(
            &self,
            request: tonic::Request<super::DunningProcessRequest>,
        ) -> std::result::Result<
            tonic::Response<super::DunningProcessResponse>,
            tonic::Status,
        >;
        async fn get_overdue_invoices(
            &self,
            request: tonic::Request<super::GetOverdueInvoicesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetOverdueInvoicesResponse>,
            tonic::Status,
        >;
        async fn create_account_determination_rule(
            &self,
            request: tonic::Request<super::CreateAccountDeterminationRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateAccountDeterminationRuleResponse>,
            tonic::Status,
        >;
        async fn update_account_determination_rule(
            &self,
            request: tonic::Request<super::UpdateAccountDeterminationRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateAccountDeterminationRuleResponse>,
            tonic::Status,
        >;
        async fn get_account_determination_rule(
            &self,
            request: tonic::Request<super::GetAccountDeterminationRuleRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetAccountDeterminationRuleResponse>,
            tonic::Status,
        >;
        async fn list_account_determination_rules(
            &self,
            request: tonic::Request<super::ListAccountDeterminationRulesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListAccountDeterminationRulesResponse>,
            tonic::Status,
        >;
        async fn create_internal_order(
            &self,
            request: tonic::Request<super::CreateInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInternalOrderResponse>,
            tonic::Status,
        >;
        async fn update_internal_order(
            &self,
            request: tonic::Request<super::UpdateInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateInternalOrderResponse>,
            tonic::Status,
        >;
        async fn get_internal_order(
            &self,
            request: tonic::Request<super::GetInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetInternalOrderResponse>,
            tonic::Status,
        >;
        async fn list_internal_orders(
            &self,
            request: tonic::Request<super::ListInternalOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListInternalOrdersResponse>,
            tonic::Status,
        >;
        async fn settle_internal_order(
            &self,
            request: tonic::Request<super::SettleInternalOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SettleInternalOrderResponse>,
            tonic::Status,
        >;
        async fn create_bank_account(
            &self,
            request: tonic::Request<super::CreateBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBankAccountResponse>,
            tonic::Status,
        >;
        async fn update_bank_account(
            &self,
            request: tonic::Request<super::UpdateBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateBankAccountResponse>,
            tonic::Status,
        >;
        async fn get_bank_account(
            &self,
            request: tonic::Request<super::GetBankAccountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBankAccountResponse>,
            tonic::Status,
        >;
        async fn list_bank_accounts(
            &self,
            request: tonic::Request<super::ListBankAccountsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBankAccountsResponse>,
            tonic::Status,
        >;
        async fn reconcile_bank_statement(
            &self,
            request: tonic::Request<super::ReconcileBankStatementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReconcileBankStatementResponse>,
            tonic::Status,
        >;
        async fn create_cash_position(
            &self,
            request: tonic::Request<super::CreateCashPositionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateCashPositionResponse>,
            tonic::Status,
        >;
        async fn get_cash_position(
            &self,
            request: tonic::Request<super::GetCashPositionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetCashPositionResponse>,
            tonic::Status,
        >;
        async fn forecast_liquidity(
            &self,
            request: tonic::Request<super::ForecastLiquidityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ForecastLiquidityResponse>,
            tonic::Status,
        >;
        async fn create_hedging_instrument(
            &self,
            request: tonic::Request<super::CreateHedgingInstrumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateHedgingInstrumentResponse>,
            tonic::Status,
        >;
        async fn value_hedging_instrument(
            &self,
            request: tonic::Request<super::ValueHedgingInstrumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ValueHedgingInstrumentResponse>,
            tonic::Status,
        >;
        async fn run_period_end_closing(
            &self,
            request: tonic::Request<super::RunPeriodEndClosingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunPeriodEndClosingResponse>,
            tonic::Status,
        >;
        async fn generate_financial_statements(
            &self,
            request: tonic::Request<super::GenerateFinancialStatementsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GenerateFinancialStatementsResponse>,
            tonic::Status,
        >;
        async fn create_consolidation_entry(
            &self,
            request: tonic::Request<super::CreateConsolidationEntryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateConsolidationEntryResponse>,
            tonic::Status,
        >;
        async fn create_consolidation_unit(
            &self,
            request: tonic::Request<super::CreateConsolidationUnitRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateConsolidationUnitResponse>,
            tonic::Status,
        >;
        async fn run_consolidation(
            &self,
            request: tonic::Request<super::RunConsolidationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunConsolidationResponse>,
            tonic::Status,
        >;
        async fn get_consolidated_report(
            &self,
            request: tonic::Request<super::GetConsolidatedReportRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetConsolidatedReportResponse>,
            tonic::Status,
        >;
        async fn create_budget(
            &self,
            request: tonic::Request<super::CreateBudgetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBudgetResponse>,
            tonic::Status,
        >;
        async fn update_budget(
            &self,
            request: tonic::Request<super::UpdateBudgetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateBudgetResponse>,
            tonic::Status,
        >;
        async fn get_budget(
            &self,
            request: tonic::Request<super::GetBudgetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBudgetResponse>,
            tonic::Status,
        >;
        async fn list_budgets(
            &self,
            request: tonic::Request<super::ListBudgetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBudgetsResponse>,
            tonic::Status,
        >;
        async fn check_budget_availability(
            &self,
            request: tonic::Request<super::CheckBudgetAvailabilityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CheckBudgetAvailabilityResponse>,
            tonic::Status,
        >;
        async fn create_material(
            &self,
            request: tonic::Request<super::CreateMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMaterialResponse>,
            tonic::Status,
        >;
        async fn update_material(
            &self,
            request: tonic::Request<super::UpdateMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateMaterialResponse>,
            tonic::Status,
        >;
        async fn get_material(
            &self,
            request: tonic::Request<super::GetMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialResponse>,
            tonic::Status,
        >;
        async fn list_materials(
            &self,
            request: tonic::Request<super::ListMaterialsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListMaterialsResponse>,
            tonic::Status,
        >;
        async fn post_inventory_movement(
            &self,
            request: tonic::Request<super::PostInventoryMovementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostInventoryMovementResponse>,
            tonic::Status,
        >;
        async fn get_inventory_balance(
            &self,
            request: tonic::Request<super::GetInventoryBalanceRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetInventoryBalanceResponse>,
            tonic::Status,
        >;
        async fn value_inventory(
            &self,
            request: tonic::Request<super::ValueInventoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ValueInventoryResponse>,
            tonic::Status,
        >;
        async fn create_special_gl_indicator(
            &self,
            request: tonic::Request<super::CreateSpecialGlIndicatorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSpecialGlIndicatorResponse>,
            tonic::Status,
        >;
        async fn get_special_gl_indicator(
            &self,
            request: tonic::Request<super::GetSpecialGlIndicatorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSpecialGlIndicatorResponse>,
            tonic::Status,
        >;
        async fn list_special_gl_indicators(
            &self,
            request: tonic::Request<super::ListSpecialGlIndicatorsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSpecialGlIndicatorsResponse>,
            tonic::Status,
        >;
        async fn post_special_gl_document(
            &self,
            request: tonic::Request<super::PostSpecialGlDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostSpecialGlDocumentResponse>,
            tonic::Status,
        >;
        async fn create_number_range(
            &self,
            request: tonic::Request<super::CreateNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateNumberRangeResponse>,
            tonic::Status,
        >;
        async fn update_number_range(
            &self,
            request: tonic::Request<super::UpdateNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateNumberRangeResponse>,
            tonic::Status,
        >;
        async fn get_number_range(
            &self,
            request: tonic::Request<super::GetNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetNumberRangeResponse>,
            tonic::Status,
        >;
        async fn list_number_ranges(
            &self,
            request: tonic::Request<super::ListNumberRangesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListNumberRangesResponse>,
            tonic::Status,
        >;
        async fn run_foreign_currency_valuation(
            &self,
            request: tonic::Request<super::RunForeignCurrencyValuationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunForeignCurrencyValuationResponse>,
            tonic::Status,
        >;
        async fn run_balance_carry_forward(
            &self,
            request: tonic::Request<super::RunBalanceCarryForwardRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunBalanceCarryForwardResponse>,
            tonic::Status,
        >;
        async fn create_financial_statement_version(
            &self,
            request: tonic::Request<super::CreateFinancialStatementVersionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFinancialStatementVersionResponse>,
            tonic::Status,
        >;
        async fn get_financial_statement_version(
            &self,
            request: tonic::Request<super::GetFinancialStatementVersionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFinancialStatementVersionResponse>,
            tonic::Status,
        >;
        async fn list_financial_statement_versions(
            &self,
            request: tonic::Request<super::ListFinancialStatementVersionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFinancialStatementVersionsResponse>,
            tonic::Status,
        >;
        async fn assign_charts_of_accounts_to_company_code(
            &self,
            request: tonic::Request<super::AssignChartsOfAccountsToCompanyCodeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AssignChartsOfAccountsToCompanyCodeResponse>,
            tonic::Status,
        >;
        async fn create_field_status_variant(
            &self,
            request: tonic::Request<super::CreateFieldStatusVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFieldStatusVariantResponse>,
            tonic::Status,
        >;
        async fn update_field_status_variant(
            &self,
            request: tonic::Request<super::UpdateFieldStatusVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateFieldStatusVariantResponse>,
            tonic::Status,
        >;
        async fn get_field_status_variant(
            &self,
            request: tonic::Request<super::GetFieldStatusVariantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFieldStatusVariantResponse>,
            tonic::Status,
        >;
        async fn list_field_status_variants(
            &self,
            request: tonic::Request<super::ListFieldStatusVariantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFieldStatusVariantsResponse>,
            tonic::Status,
        >;
        async fn create_functional_area(
            &self,
            request: tonic::Request<super::CreateFunctionalAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateFunctionalAreaResponse>,
            tonic::Status,
        >;
        async fn get_functional_area(
            &self,
            request: tonic::Request<super::GetFunctionalAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetFunctionalAreaResponse>,
            tonic::Status,
        >;
        async fn list_functional_areas(
            &self,
            request: tonic::Request<super::ListFunctionalAreasRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListFunctionalAreasResponse>,
            tonic::Status,
        >;
        async fn create_business_area(
            &self,
            request: tonic::Request<super::CreateBusinessAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBusinessAreaResponse>,
            tonic::Status,
        >;
        async fn get_business_area(
            &self,
            request: tonic::Request<super::GetBusinessAreaRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBusinessAreaResponse>,
            tonic::Status,
        >;
        async fn list_business_areas(
            &self,
            request: tonic::Request<super::ListBusinessAreasRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBusinessAreasResponse>,
            tonic::Status,
        >;
        async fn run_bad_debt_provision(
            &self,
            request: tonic::Request<super::RunBadDebtProvisionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunBadDebtProvisionResponse>,
            tonic::Status,
        >;
        async fn generate_reconciliation_statement(
            &self,
            request: tonic::Request<super::GenerateReconciliationStatementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GenerateReconciliationStatementResponse>,
            tonic::Status,
        >;
        async fn clear_documents_advanced(
            &self,
            request: tonic::Request<super::ClearDocumentsAdvancedRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ClearDocumentsAdvancedResponse>,
            tonic::Status,
        >;
        async fn reset_clearing(
            &self,
            request: tonic::Request<super::ResetClearingRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ResetClearingResponse>,
            tonic::Status,
        >;
        async fn reverse_document_advanced(
            &self,
            request: tonic::Request<super::ReverseDocumentAdvancedRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseDocumentAdvancedResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct FinancialServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> FinancialServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for FinancialServiceServer<T>
    where
        T: FinancialService,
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
                "/killer.financial.v1.FinancialService/CreateChartOfAccounts" => {
                    #[allow(non_camel_case_types)]
                    struct CreateChartOfAccountsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateChartOfAccountsRequest>
                    for CreateChartOfAccountsSvc<T> {
                        type Response = super::CreateChartOfAccountsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateChartOfAccountsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_chart_of_accounts(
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
                        let method = CreateChartOfAccountsSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetChartOfAccounts" => {
                    #[allow(non_camel_case_types)]
                    struct GetChartOfAccountsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetChartOfAccountsRequest>
                    for GetChartOfAccountsSvc<T> {
                        type Response = super::GetChartOfAccountsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetChartOfAccountsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_chart_of_accounts(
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
                        let method = GetChartOfAccountsSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListChartOfAccounts" => {
                    #[allow(non_camel_case_types)]
                    struct ListChartOfAccountsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListChartOfAccountsRequest>
                    for ListChartOfAccountsSvc<T> {
                        type Response = super::ListChartOfAccountsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListChartOfAccountsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_chart_of_accounts(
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
                        let method = ListChartOfAccountsSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateGLAccount" => {
                    #[allow(non_camel_case_types)]
                    struct CreateGLAccountSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateGlAccountRequest>
                    for CreateGLAccountSvc<T> {
                        type Response = super::CreateGlAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateGlAccountRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_gl_account(&inner, request)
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
                        let method = CreateGLAccountSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateGLAccount" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateGLAccountSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateGlAccountRequest>
                    for UpdateGLAccountSvc<T> {
                        type Response = super::UpdateGlAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateGlAccountRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_gl_account(&inner, request)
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
                        let method = UpdateGLAccountSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetGLAccount" => {
                    #[allow(non_camel_case_types)]
                    struct GetGLAccountSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetGlAccountRequest>
                    for GetGLAccountSvc<T> {
                        type Response = super::GetGlAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetGlAccountRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_gl_account(&inner, request)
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
                        let method = GetGLAccountSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListGLAccounts" => {
                    #[allow(non_camel_case_types)]
                    struct ListGLAccountsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListGlAccountsRequest>
                    for ListGLAccountsSvc<T> {
                        type Response = super::ListGlAccountsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListGlAccountsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_gl_accounts(&inner, request)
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
                        let method = ListGLAccountsSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetGLAccountHierarchy" => {
                    #[allow(non_camel_case_types)]
                    struct GetGLAccountHierarchySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetGlAccountHierarchyRequest>
                    for GetGLAccountHierarchySvc<T> {
                        type Response = super::GetGlAccountHierarchyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetGlAccountHierarchyRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_gl_account_hierarchy(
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
                        let method = GetGLAccountHierarchySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateCompanyCode" => {
                    #[allow(non_camel_case_types)]
                    struct CreateCompanyCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateCompanyCodeRequest>
                    for CreateCompanyCodeSvc<T> {
                        type Response = super::CreateCompanyCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateCompanyCodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_company_code(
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
                        let method = CreateCompanyCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateCompanyCode" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateCompanyCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateCompanyCodeRequest>
                    for UpdateCompanyCodeSvc<T> {
                        type Response = super::UpdateCompanyCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateCompanyCodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_company_code(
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
                        let method = UpdateCompanyCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetCompanyCode" => {
                    #[allow(non_camel_case_types)]
                    struct GetCompanyCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetCompanyCodeRequest>
                    for GetCompanyCodeSvc<T> {
                        type Response = super::GetCompanyCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetCompanyCodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_company_code(&inner, request)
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
                        let method = GetCompanyCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListCompanyCodes" => {
                    #[allow(non_camel_case_types)]
                    struct ListCompanyCodesSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListCompanyCodesRequest>
                    for ListCompanyCodesSvc<T> {
                        type Response = super::ListCompanyCodesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListCompanyCodesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_company_codes(&inner, request)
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
                        let method = ListCompanyCodesSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateFiscalYearVariant" => {
                    #[allow(non_camel_case_types)]
                    struct CreateFiscalYearVariantSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateFiscalYearVariantRequest>
                    for CreateFiscalYearVariantSvc<T> {
                        type Response = super::CreateFiscalYearVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateFiscalYearVariantRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_fiscal_year_variant(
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
                        let method = CreateFiscalYearVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetFiscalYearVariant" => {
                    #[allow(non_camel_case_types)]
                    struct GetFiscalYearVariantSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetFiscalYearVariantRequest>
                    for GetFiscalYearVariantSvc<T> {
                        type Response = super::GetFiscalYearVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetFiscalYearVariantRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_fiscal_year_variant(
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
                        let method = GetFiscalYearVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListFiscalYearVariants" => {
                    #[allow(non_camel_case_types)]
                    struct ListFiscalYearVariantsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListFiscalYearVariantsRequest>
                    for ListFiscalYearVariantsSvc<T> {
                        type Response = super::ListFiscalYearVariantsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListFiscalYearVariantsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_fiscal_year_variants(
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
                        let method = ListFiscalYearVariantsSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateExchangeRate" => {
                    #[allow(non_camel_case_types)]
                    struct CreateExchangeRateSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateExchangeRateRequest>
                    for CreateExchangeRateSvc<T> {
                        type Response = super::CreateExchangeRateResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateExchangeRateRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_exchange_rate(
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
                        let method = CreateExchangeRateSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetExchangeRate" => {
                    #[allow(non_camel_case_types)]
                    struct GetExchangeRateSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetExchangeRateRequest>
                    for GetExchangeRateSvc<T> {
                        type Response = super::GetExchangeRateResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetExchangeRateRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_exchange_rate(&inner, request)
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
                        let method = GetExchangeRateSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListExchangeRates" => {
                    #[allow(non_camel_case_types)]
                    struct ListExchangeRatesSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListExchangeRatesRequest>
                    for ListExchangeRatesSvc<T> {
                        type Response = super::ListExchangeRatesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListExchangeRatesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_exchange_rates(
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
                        let method = ListExchangeRatesSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateExchangeRatesAuto" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateExchangeRatesAutoSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateExchangeRatesAutoRequest>
                    for UpdateExchangeRatesAutoSvc<T> {
                        type Response = super::UpdateExchangeRatesAutoResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdateExchangeRatesAutoRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_exchange_rates_auto(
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
                        let method = UpdateExchangeRatesAutoSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateDocument" => {
                    #[allow(non_camel_case_types)]
                    struct CreateDocumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateDocumentRequest>
                    for CreateDocumentSvc<T> {
                        type Response = super::CreateDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateDocumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_document(&inner, request)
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
                        let method = CreateDocumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/PostDocument" => {
                    #[allow(non_camel_case_types)]
                    struct PostDocumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::PostDocumentRequest>
                    for PostDocumentSvc<T> {
                        type Response = super::PostDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostDocumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::post_document(&inner, request)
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
                        let method = PostDocumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/ReverseDocument" => {
                    #[allow(non_camel_case_types)]
                    struct ReverseDocumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ReverseDocumentRequest>
                    for ReverseDocumentSvc<T> {
                        type Response = super::ReverseDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReverseDocumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::reverse_document(&inner, request)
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
                        let method = ReverseDocumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetDocument" => {
                    #[allow(non_camel_case_types)]
                    struct GetDocumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetDocumentRequest>
                    for GetDocumentSvc<T> {
                        type Response = super::GetDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetDocumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_document(&inner, request).await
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
                        let method = GetDocumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListDocuments" => {
                    #[allow(non_camel_case_types)]
                    struct ListDocumentsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListDocumentsRequest>
                    for ListDocumentsSvc<T> {
                        type Response = super::ListDocumentsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListDocumentsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_documents(&inner, request)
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
                        let method = ListDocumentsSvc(inner);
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
                "/killer.financial.v1.FinancialService/ClearDocuments" => {
                    #[allow(non_camel_case_types)]
                    struct ClearDocumentsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ClearDocumentsRequest>
                    for ClearDocumentsSvc<T> {
                        type Response = super::ClearDocumentsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ClearDocumentsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::clear_documents(&inner, request)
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
                        let method = ClearDocumentsSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetGLAccountBalance" => {
                    #[allow(non_camel_case_types)]
                    struct GetGLAccountBalanceSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetGlAccountBalanceRequest>
                    for GetGLAccountBalanceSvc<T> {
                        type Response = super::GetGlAccountBalanceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetGlAccountBalanceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_gl_account_balance(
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
                        let method = GetGLAccountBalanceSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetGLAccountLineItems" => {
                    #[allow(non_camel_case_types)]
                    struct GetGLAccountLineItemsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetGlAccountLineItemsRequest>
                    for GetGLAccountLineItemsSvc<T> {
                        type Response = super::GetGlAccountLineItemsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetGlAccountLineItemsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_gl_account_line_items(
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
                        let method = GetGLAccountLineItemsSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetCustomerBalance" => {
                    #[allow(non_camel_case_types)]
                    struct GetCustomerBalanceSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetCustomerBalanceRequest>
                    for GetCustomerBalanceSvc<T> {
                        type Response = super::GetCustomerBalanceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetCustomerBalanceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_customer_balance(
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
                        let method = GetCustomerBalanceSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetVendorBalance" => {
                    #[allow(non_camel_case_types)]
                    struct GetVendorBalanceSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetVendorBalanceRequest>
                    for GetVendorBalanceSvc<T> {
                        type Response = super::GetVendorBalanceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetVendorBalanceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_vendor_balance(&inner, request)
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
                        let method = GetVendorBalanceSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateCostCenter" => {
                    #[allow(non_camel_case_types)]
                    struct CreateCostCenterSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateCostCenterRequest>
                    for CreateCostCenterSvc<T> {
                        type Response = super::CreateCostCenterResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateCostCenterRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_cost_center(&inner, request)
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
                        let method = CreateCostCenterSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateCostCenter" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateCostCenterSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateCostCenterRequest>
                    for UpdateCostCenterSvc<T> {
                        type Response = super::UpdateCostCenterResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateCostCenterRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_cost_center(&inner, request)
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
                        let method = UpdateCostCenterSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetCostCenter" => {
                    #[allow(non_camel_case_types)]
                    struct GetCostCenterSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetCostCenterRequest>
                    for GetCostCenterSvc<T> {
                        type Response = super::GetCostCenterResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetCostCenterRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_cost_center(&inner, request)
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
                        let method = GetCostCenterSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListCostCenters" => {
                    #[allow(non_camel_case_types)]
                    struct ListCostCentersSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListCostCentersRequest>
                    for ListCostCentersSvc<T> {
                        type Response = super::ListCostCentersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListCostCentersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_cost_centers(&inner, request)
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
                        let method = ListCostCentersSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetCostCenterHierarchy" => {
                    #[allow(non_camel_case_types)]
                    struct GetCostCenterHierarchySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetCostCenterHierarchyRequest>
                    for GetCostCenterHierarchySvc<T> {
                        type Response = super::GetCostCenterHierarchyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetCostCenterHierarchyRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_cost_center_hierarchy(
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
                        let method = GetCostCenterHierarchySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateProfitCenter" => {
                    #[allow(non_camel_case_types)]
                    struct CreateProfitCenterSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateProfitCenterRequest>
                    for CreateProfitCenterSvc<T> {
                        type Response = super::CreateProfitCenterResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateProfitCenterRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_profit_center(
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
                        let method = CreateProfitCenterSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateProfitCenter" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateProfitCenterSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateProfitCenterRequest>
                    for UpdateProfitCenterSvc<T> {
                        type Response = super::UpdateProfitCenterResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateProfitCenterRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_profit_center(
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
                        let method = UpdateProfitCenterSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetProfitCenter" => {
                    #[allow(non_camel_case_types)]
                    struct GetProfitCenterSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetProfitCenterRequest>
                    for GetProfitCenterSvc<T> {
                        type Response = super::GetProfitCenterResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetProfitCenterRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_profit_center(&inner, request)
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
                        let method = GetProfitCenterSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListProfitCenters" => {
                    #[allow(non_camel_case_types)]
                    struct ListProfitCentersSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListProfitCentersRequest>
                    for ListProfitCentersSvc<T> {
                        type Response = super::ListProfitCentersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListProfitCentersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_profit_centers(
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
                        let method = ListProfitCentersSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetProfitCenterHierarchy" => {
                    #[allow(non_camel_case_types)]
                    struct GetProfitCenterHierarchySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetProfitCenterHierarchyRequest>
                    for GetProfitCenterHierarchySvc<T> {
                        type Response = super::GetProfitCenterHierarchyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetProfitCenterHierarchyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_profit_center_hierarchy(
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
                        let method = GetProfitCenterHierarchySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateDocumentType" => {
                    #[allow(non_camel_case_types)]
                    struct CreateDocumentTypeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateDocumentTypeRequest>
                    for CreateDocumentTypeSvc<T> {
                        type Response = super::CreateDocumentTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateDocumentTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_document_type(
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
                        let method = CreateDocumentTypeSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateDocumentType" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateDocumentTypeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateDocumentTypeRequest>
                    for UpdateDocumentTypeSvc<T> {
                        type Response = super::UpdateDocumentTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateDocumentTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_document_type(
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
                        let method = UpdateDocumentTypeSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetDocumentType" => {
                    #[allow(non_camel_case_types)]
                    struct GetDocumentTypeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetDocumentTypeRequest>
                    for GetDocumentTypeSvc<T> {
                        type Response = super::GetDocumentTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetDocumentTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_document_type(&inner, request)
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
                        let method = GetDocumentTypeSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListDocumentTypes" => {
                    #[allow(non_camel_case_types)]
                    struct ListDocumentTypesSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListDocumentTypesRequest>
                    for ListDocumentTypesSvc<T> {
                        type Response = super::ListDocumentTypesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListDocumentTypesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_document_types(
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
                        let method = ListDocumentTypesSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreatePostingPeriodVariant" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePostingPeriodVariantSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::CreatePostingPeriodVariantRequest,
                    > for CreatePostingPeriodVariantSvc<T> {
                        type Response = super::CreatePostingPeriodVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePostingPeriodVariantRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_posting_period_variant(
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
                        let method = CreatePostingPeriodVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdatePostingPeriodVariant" => {
                    #[allow(non_camel_case_types)]
                    struct UpdatePostingPeriodVariantSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::UpdatePostingPeriodVariantRequest,
                    > for UpdatePostingPeriodVariantSvc<T> {
                        type Response = super::UpdatePostingPeriodVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdatePostingPeriodVariantRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_posting_period_variant(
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
                        let method = UpdatePostingPeriodVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetPostingPeriodVariant" => {
                    #[allow(non_camel_case_types)]
                    struct GetPostingPeriodVariantSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetPostingPeriodVariantRequest>
                    for GetPostingPeriodVariantSvc<T> {
                        type Response = super::GetPostingPeriodVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetPostingPeriodVariantRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_posting_period_variant(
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
                        let method = GetPostingPeriodVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListPostingPeriodVariants" => {
                    #[allow(non_camel_case_types)]
                    struct ListPostingPeriodVariantsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::ListPostingPeriodVariantsRequest,
                    > for ListPostingPeriodVariantsSvc<T> {
                        type Response = super::ListPostingPeriodVariantsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListPostingPeriodVariantsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_posting_period_variants(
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
                        let method = ListPostingPeriodVariantsSvc(inner);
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
                "/killer.financial.v1.FinancialService/OpenPostingPeriods" => {
                    #[allow(non_camel_case_types)]
                    struct OpenPostingPeriodsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::OpenPostingPeriodsRequest>
                    for OpenPostingPeriodsSvc<T> {
                        type Response = super::OpenPostingPeriodsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::OpenPostingPeriodsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::open_posting_periods(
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
                        let method = OpenPostingPeriodsSvc(inner);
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
                "/killer.financial.v1.FinancialService/ClosePostingPeriods" => {
                    #[allow(non_camel_case_types)]
                    struct ClosePostingPeriodsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ClosePostingPeriodsRequest>
                    for ClosePostingPeriodsSvc<T> {
                        type Response = super::ClosePostingPeriodsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ClosePostingPeriodsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::close_posting_periods(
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
                        let method = ClosePostingPeriodsSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateTaxCode" => {
                    #[allow(non_camel_case_types)]
                    struct CreateTaxCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateTaxCodeRequest>
                    for CreateTaxCodeSvc<T> {
                        type Response = super::CreateTaxCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateTaxCodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_tax_code(&inner, request)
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
                        let method = CreateTaxCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateTaxCode" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateTaxCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateTaxCodeRequest>
                    for UpdateTaxCodeSvc<T> {
                        type Response = super::UpdateTaxCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateTaxCodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_tax_code(&inner, request)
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
                        let method = UpdateTaxCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetTaxCode" => {
                    #[allow(non_camel_case_types)]
                    struct GetTaxCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetTaxCodeRequest>
                    for GetTaxCodeSvc<T> {
                        type Response = super::GetTaxCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetTaxCodeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_tax_code(&inner, request).await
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
                        let method = GetTaxCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListTaxCodes" => {
                    #[allow(non_camel_case_types)]
                    struct ListTaxCodesSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListTaxCodesRequest>
                    for ListTaxCodesSvc<T> {
                        type Response = super::ListTaxCodesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListTaxCodesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_tax_codes(&inner, request)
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
                        let method = ListTaxCodesSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateLedger" => {
                    #[allow(non_camel_case_types)]
                    struct CreateLedgerSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateLedgerRequest>
                    for CreateLedgerSvc<T> {
                        type Response = super::CreateLedgerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateLedgerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_ledger(&inner, request)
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
                        let method = CreateLedgerSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateLedger" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateLedgerSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateLedgerRequest>
                    for UpdateLedgerSvc<T> {
                        type Response = super::UpdateLedgerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateLedgerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_ledger(&inner, request)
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
                        let method = UpdateLedgerSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetLedger" => {
                    #[allow(non_camel_case_types)]
                    struct GetLedgerSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetLedgerRequest>
                    for GetLedgerSvc<T> {
                        type Response = super::GetLedgerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetLedgerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_ledger(&inner, request).await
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
                        let method = GetLedgerSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListLedgers" => {
                    #[allow(non_camel_case_types)]
                    struct ListLedgersSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListLedgersRequest>
                    for ListLedgersSvc<T> {
                        type Response = super::ListLedgersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListLedgersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_ledgers(&inner, request).await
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
                        let method = ListLedgersSvc(inner);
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
                "/killer.financial.v1.FinancialService/AssignLedgerToCompanyCode" => {
                    #[allow(non_camel_case_types)]
                    struct AssignLedgerToCompanyCodeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::AssignLedgerToCompanyCodeRequest,
                    > for AssignLedgerToCompanyCodeSvc<T> {
                        type Response = super::AssignLedgerToCompanyCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::AssignLedgerToCompanyCodeRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::assign_ledger_to_company_code(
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
                        let method = AssignLedgerToCompanyCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateAsset" => {
                    #[allow(non_camel_case_types)]
                    struct CreateAssetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateAssetRequest>
                    for CreateAssetSvc<T> {
                        type Response = super::CreateAssetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateAssetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_asset(&inner, request).await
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
                        let method = CreateAssetSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateAsset" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateAssetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateAssetRequest>
                    for UpdateAssetSvc<T> {
                        type Response = super::UpdateAssetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateAssetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_asset(&inner, request).await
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
                        let method = UpdateAssetSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetAsset" => {
                    #[allow(non_camel_case_types)]
                    struct GetAssetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetAssetRequest>
                    for GetAssetSvc<T> {
                        type Response = super::GetAssetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetAssetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_asset(&inner, request).await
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
                        let method = GetAssetSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListAssets" => {
                    #[allow(non_camel_case_types)]
                    struct ListAssetsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListAssetsRequest>
                    for ListAssetsSvc<T> {
                        type Response = super::ListAssetsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListAssetsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_assets(&inner, request).await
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
                        let method = ListAssetsSvc(inner);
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
                "/killer.financial.v1.FinancialService/DepreciateAssets" => {
                    #[allow(non_camel_case_types)]
                    struct DepreciateAssetsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::DepreciateAssetsRequest>
                    for DepreciateAssetsSvc<T> {
                        type Response = super::DepreciateAssetsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::DepreciateAssetsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::depreciate_assets(&inner, request)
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
                        let method = DepreciateAssetsSvc(inner);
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
                "/killer.financial.v1.FinancialService/RetireAsset" => {
                    #[allow(non_camel_case_types)]
                    struct RetireAssetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::RetireAssetRequest>
                    for RetireAssetSvc<T> {
                        type Response = super::RetireAssetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RetireAssetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::retire_asset(&inner, request).await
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
                        let method = RetireAssetSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetAssetBalance" => {
                    #[allow(non_camel_case_types)]
                    struct GetAssetBalanceSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetAssetBalanceRequest>
                    for GetAssetBalanceSvc<T> {
                        type Response = super::GetAssetBalanceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetAssetBalanceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_asset_balance(&inner, request)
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
                        let method = GetAssetBalanceSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateVendor" => {
                    #[allow(non_camel_case_types)]
                    struct CreateVendorSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateVendorRequest>
                    for CreateVendorSvc<T> {
                        type Response = super::CreateVendorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateVendorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_vendor(&inner, request)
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
                        let method = CreateVendorSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateCustomer" => {
                    #[allow(non_camel_case_types)]
                    struct CreateCustomerSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateCustomerRequest>
                    for CreateCustomerSvc<T> {
                        type Response = super::CreateCustomerResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateCustomerRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_customer(&inner, request)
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
                        let method = CreateCustomerSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateInvoice" => {
                    #[allow(non_camel_case_types)]
                    struct CreateInvoiceSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateInvoiceRequest>
                    for CreateInvoiceSvc<T> {
                        type Response = super::CreateInvoiceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateInvoiceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_invoice(&inner, request)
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
                        let method = CreateInvoiceSvc(inner);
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
                "/killer.financial.v1.FinancialService/ProcessPayment" => {
                    #[allow(non_camel_case_types)]
                    struct ProcessPaymentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ProcessPaymentRequest>
                    for ProcessPaymentSvc<T> {
                        type Response = super::ProcessPaymentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ProcessPaymentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::process_payment(&inner, request)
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
                        let method = ProcessPaymentSvc(inner);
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
                "/killer.financial.v1.FinancialService/DunningProcess" => {
                    #[allow(non_camel_case_types)]
                    struct DunningProcessSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::DunningProcessRequest>
                    for DunningProcessSvc<T> {
                        type Response = super::DunningProcessResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::DunningProcessRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::dunning_process(&inner, request)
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
                        let method = DunningProcessSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetOverdueInvoices" => {
                    #[allow(non_camel_case_types)]
                    struct GetOverdueInvoicesSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetOverdueInvoicesRequest>
                    for GetOverdueInvoicesSvc<T> {
                        type Response = super::GetOverdueInvoicesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetOverdueInvoicesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_overdue_invoices(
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
                        let method = GetOverdueInvoicesSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateAccountDeterminationRule" => {
                    #[allow(non_camel_case_types)]
                    struct CreateAccountDeterminationRuleSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::CreateAccountDeterminationRuleRequest,
                    > for CreateAccountDeterminationRuleSvc<T> {
                        type Response = super::CreateAccountDeterminationRuleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateAccountDeterminationRuleRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_account_determination_rule(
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
                        let method = CreateAccountDeterminationRuleSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateAccountDeterminationRule" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateAccountDeterminationRuleSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::UpdateAccountDeterminationRuleRequest,
                    > for UpdateAccountDeterminationRuleSvc<T> {
                        type Response = super::UpdateAccountDeterminationRuleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdateAccountDeterminationRuleRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_account_determination_rule(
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
                        let method = UpdateAccountDeterminationRuleSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetAccountDeterminationRule" => {
                    #[allow(non_camel_case_types)]
                    struct GetAccountDeterminationRuleSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::GetAccountDeterminationRuleRequest,
                    > for GetAccountDeterminationRuleSvc<T> {
                        type Response = super::GetAccountDeterminationRuleResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetAccountDeterminationRuleRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_account_determination_rule(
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
                        let method = GetAccountDeterminationRuleSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListAccountDeterminationRules" => {
                    #[allow(non_camel_case_types)]
                    struct ListAccountDeterminationRulesSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::ListAccountDeterminationRulesRequest,
                    > for ListAccountDeterminationRulesSvc<T> {
                        type Response = super::ListAccountDeterminationRulesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListAccountDeterminationRulesRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_account_determination_rules(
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
                        let method = ListAccountDeterminationRulesSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateInternalOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreateInternalOrderSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateInternalOrderRequest>
                    for CreateInternalOrderSvc<T> {
                        type Response = super::CreateInternalOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateInternalOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_internal_order(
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
                        let method = CreateInternalOrderSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateInternalOrder" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateInternalOrderSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateInternalOrderRequest>
                    for UpdateInternalOrderSvc<T> {
                        type Response = super::UpdateInternalOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateInternalOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_internal_order(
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
                        let method = UpdateInternalOrderSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetInternalOrder" => {
                    #[allow(non_camel_case_types)]
                    struct GetInternalOrderSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetInternalOrderRequest>
                    for GetInternalOrderSvc<T> {
                        type Response = super::GetInternalOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetInternalOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_internal_order(&inner, request)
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
                        let method = GetInternalOrderSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListInternalOrders" => {
                    #[allow(non_camel_case_types)]
                    struct ListInternalOrdersSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListInternalOrdersRequest>
                    for ListInternalOrdersSvc<T> {
                        type Response = super::ListInternalOrdersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListInternalOrdersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_internal_orders(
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
                        let method = ListInternalOrdersSvc(inner);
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
                "/killer.financial.v1.FinancialService/SettleInternalOrder" => {
                    #[allow(non_camel_case_types)]
                    struct SettleInternalOrderSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::SettleInternalOrderRequest>
                    for SettleInternalOrderSvc<T> {
                        type Response = super::SettleInternalOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SettleInternalOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::settle_internal_order(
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
                        let method = SettleInternalOrderSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateBankAccount" => {
                    #[allow(non_camel_case_types)]
                    struct CreateBankAccountSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateBankAccountRequest>
                    for CreateBankAccountSvc<T> {
                        type Response = super::CreateBankAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateBankAccountRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_bank_account(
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
                        let method = CreateBankAccountSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateBankAccount" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateBankAccountSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateBankAccountRequest>
                    for UpdateBankAccountSvc<T> {
                        type Response = super::UpdateBankAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateBankAccountRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_bank_account(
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
                        let method = UpdateBankAccountSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetBankAccount" => {
                    #[allow(non_camel_case_types)]
                    struct GetBankAccountSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetBankAccountRequest>
                    for GetBankAccountSvc<T> {
                        type Response = super::GetBankAccountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetBankAccountRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_bank_account(&inner, request)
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
                        let method = GetBankAccountSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListBankAccounts" => {
                    #[allow(non_camel_case_types)]
                    struct ListBankAccountsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListBankAccountsRequest>
                    for ListBankAccountsSvc<T> {
                        type Response = super::ListBankAccountsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListBankAccountsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_bank_accounts(&inner, request)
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
                        let method = ListBankAccountsSvc(inner);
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
                "/killer.financial.v1.FinancialService/ReconcileBankStatement" => {
                    #[allow(non_camel_case_types)]
                    struct ReconcileBankStatementSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ReconcileBankStatementRequest>
                    for ReconcileBankStatementSvc<T> {
                        type Response = super::ReconcileBankStatementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReconcileBankStatementRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::reconcile_bank_statement(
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
                        let method = ReconcileBankStatementSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateCashPosition" => {
                    #[allow(non_camel_case_types)]
                    struct CreateCashPositionSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateCashPositionRequest>
                    for CreateCashPositionSvc<T> {
                        type Response = super::CreateCashPositionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateCashPositionRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_cash_position(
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
                        let method = CreateCashPositionSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetCashPosition" => {
                    #[allow(non_camel_case_types)]
                    struct GetCashPositionSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetCashPositionRequest>
                    for GetCashPositionSvc<T> {
                        type Response = super::GetCashPositionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetCashPositionRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_cash_position(&inner, request)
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
                        let method = GetCashPositionSvc(inner);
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
                "/killer.financial.v1.FinancialService/ForecastLiquidity" => {
                    #[allow(non_camel_case_types)]
                    struct ForecastLiquiditySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ForecastLiquidityRequest>
                    for ForecastLiquiditySvc<T> {
                        type Response = super::ForecastLiquidityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ForecastLiquidityRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::forecast_liquidity(&inner, request)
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
                        let method = ForecastLiquiditySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateHedgingInstrument" => {
                    #[allow(non_camel_case_types)]
                    struct CreateHedgingInstrumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateHedgingInstrumentRequest>
                    for CreateHedgingInstrumentSvc<T> {
                        type Response = super::CreateHedgingInstrumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateHedgingInstrumentRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_hedging_instrument(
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
                        let method = CreateHedgingInstrumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/ValueHedgingInstrument" => {
                    #[allow(non_camel_case_types)]
                    struct ValueHedgingInstrumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ValueHedgingInstrumentRequest>
                    for ValueHedgingInstrumentSvc<T> {
                        type Response = super::ValueHedgingInstrumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ValueHedgingInstrumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::value_hedging_instrument(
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
                        let method = ValueHedgingInstrumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/RunPeriodEndClosing" => {
                    #[allow(non_camel_case_types)]
                    struct RunPeriodEndClosingSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::RunPeriodEndClosingRequest>
                    for RunPeriodEndClosingSvc<T> {
                        type Response = super::RunPeriodEndClosingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunPeriodEndClosingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::run_period_end_closing(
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
                        let method = RunPeriodEndClosingSvc(inner);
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
                "/killer.financial.v1.FinancialService/GenerateFinancialStatements" => {
                    #[allow(non_camel_case_types)]
                    struct GenerateFinancialStatementsSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::GenerateFinancialStatementsRequest,
                    > for GenerateFinancialStatementsSvc<T> {
                        type Response = super::GenerateFinancialStatementsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GenerateFinancialStatementsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::generate_financial_statements(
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
                        let method = GenerateFinancialStatementsSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateConsolidationEntry" => {
                    #[allow(non_camel_case_types)]
                    struct CreateConsolidationEntrySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateConsolidationEntryRequest>
                    for CreateConsolidationEntrySvc<T> {
                        type Response = super::CreateConsolidationEntryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateConsolidationEntryRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_consolidation_entry(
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
                        let method = CreateConsolidationEntrySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateConsolidationUnit" => {
                    #[allow(non_camel_case_types)]
                    struct CreateConsolidationUnitSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateConsolidationUnitRequest>
                    for CreateConsolidationUnitSvc<T> {
                        type Response = super::CreateConsolidationUnitResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateConsolidationUnitRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_consolidation_unit(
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
                        let method = CreateConsolidationUnitSvc(inner);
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
                "/killer.financial.v1.FinancialService/RunConsolidation" => {
                    #[allow(non_camel_case_types)]
                    struct RunConsolidationSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::RunConsolidationRequest>
                    for RunConsolidationSvc<T> {
                        type Response = super::RunConsolidationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunConsolidationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::run_consolidation(&inner, request)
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
                        let method = RunConsolidationSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetConsolidatedReport" => {
                    #[allow(non_camel_case_types)]
                    struct GetConsolidatedReportSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetConsolidatedReportRequest>
                    for GetConsolidatedReportSvc<T> {
                        type Response = super::GetConsolidatedReportResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetConsolidatedReportRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_consolidated_report(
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
                        let method = GetConsolidatedReportSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateBudget" => {
                    #[allow(non_camel_case_types)]
                    struct CreateBudgetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateBudgetRequest>
                    for CreateBudgetSvc<T> {
                        type Response = super::CreateBudgetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateBudgetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_budget(&inner, request)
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
                        let method = CreateBudgetSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateBudget" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateBudgetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateBudgetRequest>
                    for UpdateBudgetSvc<T> {
                        type Response = super::UpdateBudgetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateBudgetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_budget(&inner, request)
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
                        let method = UpdateBudgetSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetBudget" => {
                    #[allow(non_camel_case_types)]
                    struct GetBudgetSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetBudgetRequest>
                    for GetBudgetSvc<T> {
                        type Response = super::GetBudgetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetBudgetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_budget(&inner, request).await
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
                        let method = GetBudgetSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListBudgets" => {
                    #[allow(non_camel_case_types)]
                    struct ListBudgetsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListBudgetsRequest>
                    for ListBudgetsSvc<T> {
                        type Response = super::ListBudgetsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListBudgetsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_budgets(&inner, request).await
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
                        let method = ListBudgetsSvc(inner);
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
                "/killer.financial.v1.FinancialService/CheckBudgetAvailability" => {
                    #[allow(non_camel_case_types)]
                    struct CheckBudgetAvailabilitySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CheckBudgetAvailabilityRequest>
                    for CheckBudgetAvailabilitySvc<T> {
                        type Response = super::CheckBudgetAvailabilityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CheckBudgetAvailabilityRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::check_budget_availability(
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
                        let method = CheckBudgetAvailabilitySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct CreateMaterialSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateMaterialRequest>
                    for CreateMaterialSvc<T> {
                        type Response = super::CreateMaterialResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateMaterialRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_material(&inner, request)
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
                        let method = CreateMaterialSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateMaterialSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateMaterialRequest>
                    for UpdateMaterialSvc<T> {
                        type Response = super::UpdateMaterialResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateMaterialRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_material(&inner, request)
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
                        let method = UpdateMaterialSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetMaterialRequest>
                    for GetMaterialSvc<T> {
                        type Response = super::GetMaterialResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_material(&inner, request).await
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
                        let method = GetMaterialSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListMaterials" => {
                    #[allow(non_camel_case_types)]
                    struct ListMaterialsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListMaterialsRequest>
                    for ListMaterialsSvc<T> {
                        type Response = super::ListMaterialsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListMaterialsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_materials(&inner, request)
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
                        let method = ListMaterialsSvc(inner);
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
                "/killer.financial.v1.FinancialService/PostInventoryMovement" => {
                    #[allow(non_camel_case_types)]
                    struct PostInventoryMovementSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::PostInventoryMovementRequest>
                    for PostInventoryMovementSvc<T> {
                        type Response = super::PostInventoryMovementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostInventoryMovementRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::post_inventory_movement(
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
                        let method = PostInventoryMovementSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetInventoryBalance" => {
                    #[allow(non_camel_case_types)]
                    struct GetInventoryBalanceSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetInventoryBalanceRequest>
                    for GetInventoryBalanceSvc<T> {
                        type Response = super::GetInventoryBalanceResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetInventoryBalanceRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_inventory_balance(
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
                        let method = GetInventoryBalanceSvc(inner);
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
                "/killer.financial.v1.FinancialService/ValueInventory" => {
                    #[allow(non_camel_case_types)]
                    struct ValueInventorySvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ValueInventoryRequest>
                    for ValueInventorySvc<T> {
                        type Response = super::ValueInventoryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ValueInventoryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::value_inventory(&inner, request)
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
                        let method = ValueInventorySvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateSpecialGLIndicator" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSpecialGLIndicatorSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateSpecialGlIndicatorRequest>
                    for CreateSpecialGLIndicatorSvc<T> {
                        type Response = super::CreateSpecialGlIndicatorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateSpecialGlIndicatorRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_special_gl_indicator(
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
                        let method = CreateSpecialGLIndicatorSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetSpecialGLIndicator" => {
                    #[allow(non_camel_case_types)]
                    struct GetSpecialGLIndicatorSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetSpecialGlIndicatorRequest>
                    for GetSpecialGLIndicatorSvc<T> {
                        type Response = super::GetSpecialGlIndicatorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSpecialGlIndicatorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_special_gl_indicator(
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
                        let method = GetSpecialGLIndicatorSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListSpecialGLIndicators" => {
                    #[allow(non_camel_case_types)]
                    struct ListSpecialGLIndicatorsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListSpecialGlIndicatorsRequest>
                    for ListSpecialGLIndicatorsSvc<T> {
                        type Response = super::ListSpecialGlIndicatorsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListSpecialGlIndicatorsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_special_gl_indicators(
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
                        let method = ListSpecialGLIndicatorsSvc(inner);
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
                "/killer.financial.v1.FinancialService/PostSpecialGLDocument" => {
                    #[allow(non_camel_case_types)]
                    struct PostSpecialGLDocumentSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::PostSpecialGlDocumentRequest>
                    for PostSpecialGLDocumentSvc<T> {
                        type Response = super::PostSpecialGlDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostSpecialGlDocumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::post_special_gl_document(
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
                        let method = PostSpecialGLDocumentSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateNumberRange" => {
                    #[allow(non_camel_case_types)]
                    struct CreateNumberRangeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateNumberRangeRequest>
                    for CreateNumberRangeSvc<T> {
                        type Response = super::CreateNumberRangeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateNumberRangeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_number_range(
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
                        let method = CreateNumberRangeSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateNumberRange" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateNumberRangeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateNumberRangeRequest>
                    for UpdateNumberRangeSvc<T> {
                        type Response = super::UpdateNumberRangeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateNumberRangeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_number_range(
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
                        let method = UpdateNumberRangeSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetNumberRange" => {
                    #[allow(non_camel_case_types)]
                    struct GetNumberRangeSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetNumberRangeRequest>
                    for GetNumberRangeSvc<T> {
                        type Response = super::GetNumberRangeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetNumberRangeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_number_range(&inner, request)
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
                        let method = GetNumberRangeSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListNumberRanges" => {
                    #[allow(non_camel_case_types)]
                    struct ListNumberRangesSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListNumberRangesRequest>
                    for ListNumberRangesSvc<T> {
                        type Response = super::ListNumberRangesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListNumberRangesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_number_ranges(&inner, request)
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
                        let method = ListNumberRangesSvc(inner);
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
                "/killer.financial.v1.FinancialService/RunForeignCurrencyValuation" => {
                    #[allow(non_camel_case_types)]
                    struct RunForeignCurrencyValuationSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::RunForeignCurrencyValuationRequest,
                    > for RunForeignCurrencyValuationSvc<T> {
                        type Response = super::RunForeignCurrencyValuationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::RunForeignCurrencyValuationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::run_foreign_currency_valuation(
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
                        let method = RunForeignCurrencyValuationSvc(inner);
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
                "/killer.financial.v1.FinancialService/RunBalanceCarryForward" => {
                    #[allow(non_camel_case_types)]
                    struct RunBalanceCarryForwardSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::RunBalanceCarryForwardRequest>
                    for RunBalanceCarryForwardSvc<T> {
                        type Response = super::RunBalanceCarryForwardResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunBalanceCarryForwardRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::run_balance_carry_forward(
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
                        let method = RunBalanceCarryForwardSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateFinancialStatementVersion" => {
                    #[allow(non_camel_case_types)]
                    struct CreateFinancialStatementVersionSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::CreateFinancialStatementVersionRequest,
                    > for CreateFinancialStatementVersionSvc<T> {
                        type Response = super::CreateFinancialStatementVersionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateFinancialStatementVersionRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_financial_statement_version(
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
                        let method = CreateFinancialStatementVersionSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetFinancialStatementVersion" => {
                    #[allow(non_camel_case_types)]
                    struct GetFinancialStatementVersionSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::GetFinancialStatementVersionRequest,
                    > for GetFinancialStatementVersionSvc<T> {
                        type Response = super::GetFinancialStatementVersionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetFinancialStatementVersionRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_financial_statement_version(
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
                        let method = GetFinancialStatementVersionSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListFinancialStatementVersions" => {
                    #[allow(non_camel_case_types)]
                    struct ListFinancialStatementVersionsSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::ListFinancialStatementVersionsRequest,
                    > for ListFinancialStatementVersionsSvc<T> {
                        type Response = super::ListFinancialStatementVersionsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListFinancialStatementVersionsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_financial_statement_versions(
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
                        let method = ListFinancialStatementVersionsSvc(inner);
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
                "/killer.financial.v1.FinancialService/AssignChartsOfAccountsToCompanyCode" => {
                    #[allow(non_camel_case_types)]
                    struct AssignChartsOfAccountsToCompanyCodeSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::AssignChartsOfAccountsToCompanyCodeRequest,
                    > for AssignChartsOfAccountsToCompanyCodeSvc<T> {
                        type Response = super::AssignChartsOfAccountsToCompanyCodeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::AssignChartsOfAccountsToCompanyCodeRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::assign_charts_of_accounts_to_company_code(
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
                        let method = AssignChartsOfAccountsToCompanyCodeSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateFieldStatusVariant" => {
                    #[allow(non_camel_case_types)]
                    struct CreateFieldStatusVariantSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateFieldStatusVariantRequest>
                    for CreateFieldStatusVariantSvc<T> {
                        type Response = super::CreateFieldStatusVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateFieldStatusVariantRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_field_status_variant(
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
                        let method = CreateFieldStatusVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/UpdateFieldStatusVariant" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateFieldStatusVariantSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::UpdateFieldStatusVariantRequest>
                    for UpdateFieldStatusVariantSvc<T> {
                        type Response = super::UpdateFieldStatusVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdateFieldStatusVariantRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::update_field_status_variant(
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
                        let method = UpdateFieldStatusVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetFieldStatusVariant" => {
                    #[allow(non_camel_case_types)]
                    struct GetFieldStatusVariantSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetFieldStatusVariantRequest>
                    for GetFieldStatusVariantSvc<T> {
                        type Response = super::GetFieldStatusVariantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetFieldStatusVariantRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_field_status_variant(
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
                        let method = GetFieldStatusVariantSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListFieldStatusVariants" => {
                    #[allow(non_camel_case_types)]
                    struct ListFieldStatusVariantsSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListFieldStatusVariantsRequest>
                    for ListFieldStatusVariantsSvc<T> {
                        type Response = super::ListFieldStatusVariantsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListFieldStatusVariantsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_field_status_variants(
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
                        let method = ListFieldStatusVariantsSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateFunctionalArea" => {
                    #[allow(non_camel_case_types)]
                    struct CreateFunctionalAreaSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateFunctionalAreaRequest>
                    for CreateFunctionalAreaSvc<T> {
                        type Response = super::CreateFunctionalAreaResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateFunctionalAreaRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_functional_area(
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
                        let method = CreateFunctionalAreaSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetFunctionalArea" => {
                    #[allow(non_camel_case_types)]
                    struct GetFunctionalAreaSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetFunctionalAreaRequest>
                    for GetFunctionalAreaSvc<T> {
                        type Response = super::GetFunctionalAreaResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetFunctionalAreaRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_functional_area(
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
                        let method = GetFunctionalAreaSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListFunctionalAreas" => {
                    #[allow(non_camel_case_types)]
                    struct ListFunctionalAreasSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListFunctionalAreasRequest>
                    for ListFunctionalAreasSvc<T> {
                        type Response = super::ListFunctionalAreasResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListFunctionalAreasRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_functional_areas(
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
                        let method = ListFunctionalAreasSvc(inner);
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
                "/killer.financial.v1.FinancialService/CreateBusinessArea" => {
                    #[allow(non_camel_case_types)]
                    struct CreateBusinessAreaSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::CreateBusinessAreaRequest>
                    for CreateBusinessAreaSvc<T> {
                        type Response = super::CreateBusinessAreaResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateBusinessAreaRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::create_business_area(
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
                        let method = CreateBusinessAreaSvc(inner);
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
                "/killer.financial.v1.FinancialService/GetBusinessArea" => {
                    #[allow(non_camel_case_types)]
                    struct GetBusinessAreaSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::GetBusinessAreaRequest>
                    for GetBusinessAreaSvc<T> {
                        type Response = super::GetBusinessAreaResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetBusinessAreaRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::get_business_area(&inner, request)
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
                        let method = GetBusinessAreaSvc(inner);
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
                "/killer.financial.v1.FinancialService/ListBusinessAreas" => {
                    #[allow(non_camel_case_types)]
                    struct ListBusinessAreasSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ListBusinessAreasRequest>
                    for ListBusinessAreasSvc<T> {
                        type Response = super::ListBusinessAreasResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListBusinessAreasRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::list_business_areas(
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
                        let method = ListBusinessAreasSvc(inner);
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
                "/killer.financial.v1.FinancialService/RunBadDebtProvision" => {
                    #[allow(non_camel_case_types)]
                    struct RunBadDebtProvisionSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::RunBadDebtProvisionRequest>
                    for RunBadDebtProvisionSvc<T> {
                        type Response = super::RunBadDebtProvisionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunBadDebtProvisionRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::run_bad_debt_provision(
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
                        let method = RunBadDebtProvisionSvc(inner);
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
                "/killer.financial.v1.FinancialService/GenerateReconciliationStatement" => {
                    #[allow(non_camel_case_types)]
                    struct GenerateReconciliationStatementSvc<T: FinancialService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<
                        super::GenerateReconciliationStatementRequest,
                    > for GenerateReconciliationStatementSvc<T> {
                        type Response = super::GenerateReconciliationStatementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GenerateReconciliationStatementRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::generate_reconciliation_statement(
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
                        let method = GenerateReconciliationStatementSvc(inner);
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
                "/killer.financial.v1.FinancialService/ClearDocumentsAdvanced" => {
                    #[allow(non_camel_case_types)]
                    struct ClearDocumentsAdvancedSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ClearDocumentsAdvancedRequest>
                    for ClearDocumentsAdvancedSvc<T> {
                        type Response = super::ClearDocumentsAdvancedResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ClearDocumentsAdvancedRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::clear_documents_advanced(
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
                        let method = ClearDocumentsAdvancedSvc(inner);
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
                "/killer.financial.v1.FinancialService/ResetClearing" => {
                    #[allow(non_camel_case_types)]
                    struct ResetClearingSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ResetClearingRequest>
                    for ResetClearingSvc<T> {
                        type Response = super::ResetClearingResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ResetClearingRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::reset_clearing(&inner, request)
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
                        let method = ResetClearingSvc(inner);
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
                "/killer.financial.v1.FinancialService/ReverseDocumentAdvanced" => {
                    #[allow(non_camel_case_types)]
                    struct ReverseDocumentAdvancedSvc<T: FinancialService>(pub Arc<T>);
                    impl<
                        T: FinancialService,
                    > tonic::server::UnaryService<super::ReverseDocumentAdvancedRequest>
                    for ReverseDocumentAdvancedSvc<T> {
                        type Response = super::ReverseDocumentAdvancedResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ReverseDocumentAdvancedRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as FinancialService>::reverse_document_advanced(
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
                        let method = ReverseDocumentAdvancedSvc(inner);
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
    impl<T> Clone for FinancialServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "killer.financial.v1.FinancialService";
    impl<T> tonic::server::NamedService for FinancialServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
