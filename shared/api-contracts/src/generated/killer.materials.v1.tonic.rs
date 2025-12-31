// @generated
/// Generated client implementations.
pub mod materials_service_client {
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
    pub struct MaterialsServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl MaterialsServiceClient<tonic::transport::Channel> {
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
    impl<T> MaterialsServiceClient<T>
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
        ) -> MaterialsServiceClient<InterceptedService<T, F>>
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
            MaterialsServiceClient::new(InterceptedService::new(inner, interceptor))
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
                "/killer.materials.v1.MaterialsService/CreateMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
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
                "/killer.materials.v1.MaterialsService/UpdateMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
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
                "/killer.materials.v1.MaterialsService/GetMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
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
                "/killer.materials.v1.MaterialsService/ListMaterials",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListMaterials",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn delete_material(
            &mut self,
            request: impl tonic::IntoRequest<super::DeleteMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::DeleteMaterialResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/DeleteMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "DeleteMaterial",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn extend_material_to_plant(
            &mut self,
            request: impl tonic::IntoRequest<super::ExtendMaterialToPlantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToPlantResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ExtendMaterialToPlant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ExtendMaterialToPlant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_plant_view(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialPlantViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialPlantViewResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialPlantView",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialPlantView",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn extend_material_to_purch_org(
            &mut self,
            request: impl tonic::IntoRequest<super::ExtendMaterialToPurchOrgRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToPurchOrgResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ExtendMaterialToPurchOrg",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ExtendMaterialToPurchOrg",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_purch_org_view(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialPurchOrgViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialPurchOrgViewResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialPurchOrgView",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialPurchOrgView",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn extend_material_to_sales_org(
            &mut self,
            request: impl tonic::IntoRequest<super::ExtendMaterialToSalesOrgRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToSalesOrgResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ExtendMaterialToSalesOrg",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ExtendMaterialToSalesOrg",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_sales_org_view(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialSalesOrgViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialSalesOrgViewResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialSalesOrgView",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialSalesOrgView",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn extend_material_to_mrp(
            &mut self,
            request: impl tonic::IntoRequest<super::ExtendMaterialToMrpRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToMrpResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ExtendMaterialToMRP",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ExtendMaterialToMRP",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_mrp_view(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialMrpViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialMrpViewResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialMRPView",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialMRPView",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_material_type(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateMaterialTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMaterialTypeResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateMaterialType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateMaterialType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_type(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialTypeResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_material_types(
            &mut self,
            request: impl tonic::IntoRequest<super::ListMaterialTypesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListMaterialTypesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListMaterialTypes",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListMaterialTypes",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_material_group(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateMaterialGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMaterialGroupResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateMaterialGroup",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateMaterialGroup",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_group(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialGroupResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialGroup",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialGroup",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_material_groups(
            &mut self,
            request: impl tonic::IntoRequest<super::ListMaterialGroupsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListMaterialGroupsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListMaterialGroups",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListMaterialGroups",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_valuation_class(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateValuationClassRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateValuationClassResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateValuationClass",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateValuationClass",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_valuation_class(
            &mut self,
            request: impl tonic::IntoRequest<super::GetValuationClassRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetValuationClassResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetValuationClass",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetValuationClass",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_valuation_classes(
            &mut self,
            request: impl tonic::IntoRequest<super::ListValuationClassesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListValuationClassesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListValuationClasses",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListValuationClasses",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_purchasing_organization(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePurchasingOrganizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchasingOrganizationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePurchasingOrganization",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePurchasingOrganization",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_purchasing_organization(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPurchasingOrganizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchasingOrganizationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPurchasingOrganization",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetPurchasingOrganization",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_purchasing_organizations(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPurchasingOrganizationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchasingOrganizationsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListPurchasingOrganizations",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListPurchasingOrganizations",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_purchasing_group(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePurchasingGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchasingGroupResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePurchasingGroup",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePurchasingGroup",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_purchasing_group(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPurchasingGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchasingGroupResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPurchasingGroup",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetPurchasingGroup",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_purchasing_groups(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPurchasingGroupsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchasingGroupsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListPurchasingGroups",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListPurchasingGroups",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_plant(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePlantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePlantResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePlant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePlant",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_plant(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPlantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPlantResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPlant",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "GetPlant"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_plants(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPlantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPlantsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListPlants",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "ListPlants"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_storage_location(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStorageLocationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageLocationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateStorageLocation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateStorageLocation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_storage_location(
            &mut self,
            request: impl tonic::IntoRequest<super::GetStorageLocationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageLocationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetStorageLocation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetStorageLocation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_storage_locations(
            &mut self,
            request: impl tonic::IntoRequest<super::ListStorageLocationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageLocationsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListStorageLocations",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListStorageLocations",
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
                "/killer.materials.v1.MaterialsService/CreateVendor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateVendor",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_vendor(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateVendorResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/UpdateVendor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "UpdateVendor",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_vendor(
            &mut self,
            request: impl tonic::IntoRequest<super::GetVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetVendorResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetVendor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "GetVendor"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_vendors(
            &mut self,
            request: impl tonic::IntoRequest<super::ListVendorsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListVendorsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListVendors",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListVendors",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_purchase_requisition(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePurchaseRequisitionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchaseRequisitionResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePurchaseRequisition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePurchaseRequisition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn approve_purchase_requisition(
            &mut self,
            request: impl tonic::IntoRequest<super::ApprovePurchaseRequisitionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ApprovePurchaseRequisitionResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ApprovePurchaseRequisition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ApprovePurchaseRequisition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_purchase_requisition(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPurchaseRequisitionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchaseRequisitionResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPurchaseRequisition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetPurchaseRequisition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_purchase_requisitions(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPurchaseRequisitionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchaseRequisitionsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListPurchaseRequisitions",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListPurchaseRequisitions",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_purchase_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePurchaseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchaseOrderResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePurchaseOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePurchaseOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn confirm_purchase_order(
            &mut self,
            request: impl tonic::IntoRequest<super::ConfirmPurchaseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmPurchaseOrderResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ConfirmPurchaseOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ConfirmPurchaseOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_purchase_order(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPurchaseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchaseOrderResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPurchaseOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetPurchaseOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_purchase_orders(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPurchaseOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchaseOrdersResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListPurchaseOrders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListPurchaseOrders",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_goods_receipt(
            &mut self,
            request: impl tonic::IntoRequest<super::PostGoodsReceiptRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostGoodsReceiptResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostGoodsReceipt",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostGoodsReceipt",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reverse_goods_receipt(
            &mut self,
            request: impl tonic::IntoRequest<super::ReverseGoodsReceiptRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseGoodsReceiptResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ReverseGoodsReceipt",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ReverseGoodsReceipt",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_invoice_verification(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateInvoiceVerificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInvoiceVerificationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateInvoiceVerification",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateInvoiceVerification",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_invoice_verification(
            &mut self,
            request: impl tonic::IntoRequest<super::PostInvoiceVerificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostInvoiceVerificationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostInvoiceVerification",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostInvoiceVerification",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_outline_agreement(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateOutlineAgreementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateOutlineAgreementResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateOutlineAgreement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateOutlineAgreement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_outline_agreement(
            &mut self,
            request: impl tonic::IntoRequest<super::GetOutlineAgreementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetOutlineAgreementResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetOutlineAgreement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetOutlineAgreement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_outline_agreements(
            &mut self,
            request: impl tonic::IntoRequest<super::ListOutlineAgreementsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListOutlineAgreementsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListOutlineAgreements",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListOutlineAgreements",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_goods_movement(
            &mut self,
            request: impl tonic::IntoRequest<super::PostGoodsMovementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostGoodsMovementResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostGoodsMovement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostGoodsMovement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn reverse_goods_movement(
            &mut self,
            request: impl tonic::IntoRequest<super::ReverseGoodsMovementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseGoodsMovementResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ReverseGoodsMovement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ReverseGoodsMovement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_goods_movements(
            &mut self,
            request: impl tonic::IntoRequest<super::ListGoodsMovementsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListGoodsMovementsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListGoodsMovements",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListGoodsMovements",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_batch(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateBatchRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBatchResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateBatch",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateBatch",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_batch(
            &mut self,
            request: impl tonic::IntoRequest<super::GetBatchRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBatchResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetBatch",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "GetBatch"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_batches(
            &mut self,
            request: impl tonic::IntoRequest<super::ListBatchesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBatchesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListBatches",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListBatches",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_physical_inventory_document(
            &mut self,
            request: impl tonic::IntoRequest<
                super::CreatePhysicalInventoryDocumentRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::CreatePhysicalInventoryDocumentResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePhysicalInventoryDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePhysicalInventoryDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_physical_inventory_count(
            &mut self,
            request: impl tonic::IntoRequest<super::PostPhysicalInventoryCountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostPhysicalInventoryCountResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostPhysicalInventoryCount",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostPhysicalInventoryCount",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_physical_inventory_document(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPhysicalInventoryDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPhysicalInventoryDocumentResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPhysicalInventoryDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetPhysicalInventoryDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_stock(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialStockResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialStock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialStock",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_material_valuation(
            &mut self,
            request: impl tonic::IntoRequest<super::GetMaterialValuationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialValuationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetMaterialValuation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetMaterialValuation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn run_material_valuation(
            &mut self,
            request: impl tonic::IntoRequest<super::RunMaterialValuationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunMaterialValuationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/RunMaterialValuation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "RunMaterialValuation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_purchase_info_record(
            &mut self,
            request: impl tonic::IntoRequest<super::CreatePurchaseInfoRecordRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchaseInfoRecordResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreatePurchaseInfoRecord",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreatePurchaseInfoRecord",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_purchase_info_record(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdatePurchaseInfoRecordRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdatePurchaseInfoRecordResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/UpdatePurchaseInfoRecord",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "UpdatePurchaseInfoRecord",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_purchase_info_record(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPurchaseInfoRecordRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchaseInfoRecordResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetPurchaseInfoRecord",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetPurchaseInfoRecord",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_purchase_info_records(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPurchaseInfoRecordsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchaseInfoRecordsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListPurchaseInfoRecords",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListPurchaseInfoRecords",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_source_list(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSourceListRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSourceListResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateSourceList",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateSourceList",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_source_list(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSourceListRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSourceListResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetSourceList",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetSourceList",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_source_lists(
            &mut self,
            request: impl tonic::IntoRequest<super::ListSourceListsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSourceListsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListSourceLists",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ListSourceLists",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn evaluate_vendor(
            &mut self,
            request: impl tonic::IntoRequest<super::EvaluateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::EvaluateVendorResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/EvaluateVendor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "EvaluateVendor",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_vendor_evaluation(
            &mut self,
            request: impl tonic::IntoRequest<super::GetVendorEvaluationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetVendorEvaluationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetVendorEvaluation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetVendorEvaluation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_rfq(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateRfqRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateRfqResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateRFQ",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "CreateRFQ"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn submit_rfq_to_vendors(
            &mut self,
            request: impl tonic::IntoRequest<super::SubmitRfqToVendorsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SubmitRfqToVendorsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/SubmitRFQToVendors",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "SubmitRFQToVendors",
                    ),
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
                "/killer.materials.v1.MaterialsService/CreateQuotation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateQuotation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn compare_quotations(
            &mut self,
            request: impl tonic::IntoRequest<super::CompareQuotationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CompareQuotationsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CompareQuotations",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CompareQuotations",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_rfq(
            &mut self,
            request: impl tonic::IntoRequest<super::GetRfqRequest>,
        ) -> std::result::Result<tonic::Response<super::GetRfqResponse>, tonic::Status> {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetRFQ",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "GetRFQ"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_rf_qs(
            &mut self,
            request: impl tonic::IntoRequest<super::ListRfQsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListRfQsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ListRFQs",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("killer.materials.v1.MaterialsService", "ListRFQs"),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_stock_transport_order(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateStockTransportOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStockTransportOrderResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateStockTransportOrder",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateStockTransportOrder",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_sto_outbound_delivery(
            &mut self,
            request: impl tonic::IntoRequest<super::PostStoOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostStoOutboundDeliveryResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostSTOOutboundDelivery",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostSTOOutboundDelivery",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_sto_goods_issue(
            &mut self,
            request: impl tonic::IntoRequest<super::PostStoGoodsIssueRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostStoGoodsIssueResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostSTOGoodsIssue",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostSTOGoodsIssue",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_sto_goods_receipt(
            &mut self,
            request: impl tonic::IntoRequest<super::PostStoGoodsReceiptRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostStoGoodsReceiptResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostSTOGoodsReceipt",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostSTOGoodsReceipt",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_subcontracting_po(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSubcontractingPoRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSubcontractingPoResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateSubcontractingPO",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateSubcontractingPO",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn provide_components_to_subcontractor(
            &mut self,
            request: impl tonic::IntoRequest<
                super::ProvideComponentsToSubcontractorRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::ProvideComponentsToSubcontractorResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ProvideComponentsToSubcontractor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ProvideComponentsToSubcontractor",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn receive_subcontracted_material(
            &mut self,
            request: impl tonic::IntoRequest<super::ReceiveSubcontractedMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReceiveSubcontractedMaterialResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ReceiveSubcontractedMaterial",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ReceiveSubcontractedMaterial",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn post_consignment_settlement(
            &mut self,
            request: impl tonic::IntoRequest<super::PostConsignmentSettlementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostConsignmentSettlementResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/PostConsignmentSettlement",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "PostConsignmentSettlement",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_consignment_stock(
            &mut self,
            request: impl tonic::IntoRequest<super::GetConsignmentStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetConsignmentStockResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetConsignmentStock",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetConsignmentStock",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_service_po(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateServicePoRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateServicePoResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateServicePO",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateServicePO",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_service_entry_sheet(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateServiceEntrySheetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateServiceEntrySheetResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateServiceEntrySheet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateServiceEntrySheet",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn accept_service_entry_sheet(
            &mut self,
            request: impl tonic::IntoRequest<super::AcceptServiceEntrySheetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AcceptServiceEntrySheetResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/AcceptServiceEntrySheet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "AcceptServiceEntrySheet",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_unit_of_measure_conversion(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateUnitOfMeasureConversionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateUnitOfMeasureConversionResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateUnitOfMeasureConversion",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateUnitOfMeasureConversion",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_unit_of_measure_conversions(
            &mut self,
            request: impl tonic::IntoRequest<super::GetUnitOfMeasureConversionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetUnitOfMeasureConversionsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetUnitOfMeasureConversions",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetUnitOfMeasureConversions",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn assign_serial_numbers(
            &mut self,
            request: impl tonic::IntoRequest<super::AssignSerialNumbersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AssignSerialNumbersResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/AssignSerialNumbers",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "AssignSerialNumbers",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_serial_number_history(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSerialNumberHistoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSerialNumberHistoryResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetSerialNumberHistory",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetSerialNumberHistory",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_reservation(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateReservationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateReservationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateReservation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateReservation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_reservation(
            &mut self,
            request: impl tonic::IntoRequest<super::GetReservationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetReservationResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/GetReservation",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "GetReservation",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_release_strategy(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateReleaseStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateReleaseStrategyResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/CreateReleaseStrategy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "CreateReleaseStrategy",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn release_document(
            &mut self,
            request: impl tonic::IntoRequest<super::ReleaseDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReleaseDocumentResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ReleaseDocument",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ReleaseDocument",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn configure_number_range(
            &mut self,
            request: impl tonic::IntoRequest<super::ConfigureNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfigureNumberRangeResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic::codec::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/killer.materials.v1.MaterialsService/ConfigureNumberRange",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "killer.materials.v1.MaterialsService",
                        "ConfigureNumberRange",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod materials_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with MaterialsServiceServer.
    #[async_trait]
    pub trait MaterialsService: std::marker::Send + std::marker::Sync + 'static {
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
        async fn delete_material(
            &self,
            request: tonic::Request<super::DeleteMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::DeleteMaterialResponse>,
            tonic::Status,
        >;
        async fn extend_material_to_plant(
            &self,
            request: tonic::Request<super::ExtendMaterialToPlantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToPlantResponse>,
            tonic::Status,
        >;
        async fn get_material_plant_view(
            &self,
            request: tonic::Request<super::GetMaterialPlantViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialPlantViewResponse>,
            tonic::Status,
        >;
        async fn extend_material_to_purch_org(
            &self,
            request: tonic::Request<super::ExtendMaterialToPurchOrgRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToPurchOrgResponse>,
            tonic::Status,
        >;
        async fn get_material_purch_org_view(
            &self,
            request: tonic::Request<super::GetMaterialPurchOrgViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialPurchOrgViewResponse>,
            tonic::Status,
        >;
        async fn extend_material_to_sales_org(
            &self,
            request: tonic::Request<super::ExtendMaterialToSalesOrgRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToSalesOrgResponse>,
            tonic::Status,
        >;
        async fn get_material_sales_org_view(
            &self,
            request: tonic::Request<super::GetMaterialSalesOrgViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialSalesOrgViewResponse>,
            tonic::Status,
        >;
        async fn extend_material_to_mrp(
            &self,
            request: tonic::Request<super::ExtendMaterialToMrpRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ExtendMaterialToMrpResponse>,
            tonic::Status,
        >;
        async fn get_material_mrp_view(
            &self,
            request: tonic::Request<super::GetMaterialMrpViewRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialMrpViewResponse>,
            tonic::Status,
        >;
        async fn create_material_type(
            &self,
            request: tonic::Request<super::CreateMaterialTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMaterialTypeResponse>,
            tonic::Status,
        >;
        async fn get_material_type(
            &self,
            request: tonic::Request<super::GetMaterialTypeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialTypeResponse>,
            tonic::Status,
        >;
        async fn list_material_types(
            &self,
            request: tonic::Request<super::ListMaterialTypesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListMaterialTypesResponse>,
            tonic::Status,
        >;
        async fn create_material_group(
            &self,
            request: tonic::Request<super::CreateMaterialGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateMaterialGroupResponse>,
            tonic::Status,
        >;
        async fn get_material_group(
            &self,
            request: tonic::Request<super::GetMaterialGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialGroupResponse>,
            tonic::Status,
        >;
        async fn list_material_groups(
            &self,
            request: tonic::Request<super::ListMaterialGroupsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListMaterialGroupsResponse>,
            tonic::Status,
        >;
        async fn create_valuation_class(
            &self,
            request: tonic::Request<super::CreateValuationClassRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateValuationClassResponse>,
            tonic::Status,
        >;
        async fn get_valuation_class(
            &self,
            request: tonic::Request<super::GetValuationClassRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetValuationClassResponse>,
            tonic::Status,
        >;
        async fn list_valuation_classes(
            &self,
            request: tonic::Request<super::ListValuationClassesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListValuationClassesResponse>,
            tonic::Status,
        >;
        async fn create_purchasing_organization(
            &self,
            request: tonic::Request<super::CreatePurchasingOrganizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchasingOrganizationResponse>,
            tonic::Status,
        >;
        async fn get_purchasing_organization(
            &self,
            request: tonic::Request<super::GetPurchasingOrganizationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchasingOrganizationResponse>,
            tonic::Status,
        >;
        async fn list_purchasing_organizations(
            &self,
            request: tonic::Request<super::ListPurchasingOrganizationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchasingOrganizationsResponse>,
            tonic::Status,
        >;
        async fn create_purchasing_group(
            &self,
            request: tonic::Request<super::CreatePurchasingGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchasingGroupResponse>,
            tonic::Status,
        >;
        async fn get_purchasing_group(
            &self,
            request: tonic::Request<super::GetPurchasingGroupRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchasingGroupResponse>,
            tonic::Status,
        >;
        async fn list_purchasing_groups(
            &self,
            request: tonic::Request<super::ListPurchasingGroupsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchasingGroupsResponse>,
            tonic::Status,
        >;
        async fn create_plant(
            &self,
            request: tonic::Request<super::CreatePlantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePlantResponse>,
            tonic::Status,
        >;
        async fn get_plant(
            &self,
            request: tonic::Request<super::GetPlantRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPlantResponse>,
            tonic::Status,
        >;
        async fn list_plants(
            &self,
            request: tonic::Request<super::ListPlantsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPlantsResponse>,
            tonic::Status,
        >;
        async fn create_storage_location(
            &self,
            request: tonic::Request<super::CreateStorageLocationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStorageLocationResponse>,
            tonic::Status,
        >;
        async fn get_storage_location(
            &self,
            request: tonic::Request<super::GetStorageLocationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetStorageLocationResponse>,
            tonic::Status,
        >;
        async fn list_storage_locations(
            &self,
            request: tonic::Request<super::ListStorageLocationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListStorageLocationsResponse>,
            tonic::Status,
        >;
        async fn create_vendor(
            &self,
            request: tonic::Request<super::CreateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateVendorResponse>,
            tonic::Status,
        >;
        async fn update_vendor(
            &self,
            request: tonic::Request<super::UpdateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdateVendorResponse>,
            tonic::Status,
        >;
        async fn get_vendor(
            &self,
            request: tonic::Request<super::GetVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetVendorResponse>,
            tonic::Status,
        >;
        async fn list_vendors(
            &self,
            request: tonic::Request<super::ListVendorsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListVendorsResponse>,
            tonic::Status,
        >;
        async fn create_purchase_requisition(
            &self,
            request: tonic::Request<super::CreatePurchaseRequisitionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchaseRequisitionResponse>,
            tonic::Status,
        >;
        async fn approve_purchase_requisition(
            &self,
            request: tonic::Request<super::ApprovePurchaseRequisitionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ApprovePurchaseRequisitionResponse>,
            tonic::Status,
        >;
        async fn get_purchase_requisition(
            &self,
            request: tonic::Request<super::GetPurchaseRequisitionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchaseRequisitionResponse>,
            tonic::Status,
        >;
        async fn list_purchase_requisitions(
            &self,
            request: tonic::Request<super::ListPurchaseRequisitionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchaseRequisitionsResponse>,
            tonic::Status,
        >;
        async fn create_purchase_order(
            &self,
            request: tonic::Request<super::CreatePurchaseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchaseOrderResponse>,
            tonic::Status,
        >;
        async fn confirm_purchase_order(
            &self,
            request: tonic::Request<super::ConfirmPurchaseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfirmPurchaseOrderResponse>,
            tonic::Status,
        >;
        async fn get_purchase_order(
            &self,
            request: tonic::Request<super::GetPurchaseOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchaseOrderResponse>,
            tonic::Status,
        >;
        async fn list_purchase_orders(
            &self,
            request: tonic::Request<super::ListPurchaseOrdersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchaseOrdersResponse>,
            tonic::Status,
        >;
        async fn post_goods_receipt(
            &self,
            request: tonic::Request<super::PostGoodsReceiptRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostGoodsReceiptResponse>,
            tonic::Status,
        >;
        async fn reverse_goods_receipt(
            &self,
            request: tonic::Request<super::ReverseGoodsReceiptRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseGoodsReceiptResponse>,
            tonic::Status,
        >;
        async fn create_invoice_verification(
            &self,
            request: tonic::Request<super::CreateInvoiceVerificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateInvoiceVerificationResponse>,
            tonic::Status,
        >;
        async fn post_invoice_verification(
            &self,
            request: tonic::Request<super::PostInvoiceVerificationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostInvoiceVerificationResponse>,
            tonic::Status,
        >;
        async fn create_outline_agreement(
            &self,
            request: tonic::Request<super::CreateOutlineAgreementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateOutlineAgreementResponse>,
            tonic::Status,
        >;
        async fn get_outline_agreement(
            &self,
            request: tonic::Request<super::GetOutlineAgreementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetOutlineAgreementResponse>,
            tonic::Status,
        >;
        async fn list_outline_agreements(
            &self,
            request: tonic::Request<super::ListOutlineAgreementsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListOutlineAgreementsResponse>,
            tonic::Status,
        >;
        async fn post_goods_movement(
            &self,
            request: tonic::Request<super::PostGoodsMovementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostGoodsMovementResponse>,
            tonic::Status,
        >;
        async fn reverse_goods_movement(
            &self,
            request: tonic::Request<super::ReverseGoodsMovementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReverseGoodsMovementResponse>,
            tonic::Status,
        >;
        async fn list_goods_movements(
            &self,
            request: tonic::Request<super::ListGoodsMovementsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListGoodsMovementsResponse>,
            tonic::Status,
        >;
        async fn create_batch(
            &self,
            request: tonic::Request<super::CreateBatchRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateBatchResponse>,
            tonic::Status,
        >;
        async fn get_batch(
            &self,
            request: tonic::Request<super::GetBatchRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBatchResponse>,
            tonic::Status,
        >;
        async fn list_batches(
            &self,
            request: tonic::Request<super::ListBatchesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListBatchesResponse>,
            tonic::Status,
        >;
        async fn create_physical_inventory_document(
            &self,
            request: tonic::Request<super::CreatePhysicalInventoryDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePhysicalInventoryDocumentResponse>,
            tonic::Status,
        >;
        async fn post_physical_inventory_count(
            &self,
            request: tonic::Request<super::PostPhysicalInventoryCountRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostPhysicalInventoryCountResponse>,
            tonic::Status,
        >;
        async fn get_physical_inventory_document(
            &self,
            request: tonic::Request<super::GetPhysicalInventoryDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPhysicalInventoryDocumentResponse>,
            tonic::Status,
        >;
        async fn get_material_stock(
            &self,
            request: tonic::Request<super::GetMaterialStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialStockResponse>,
            tonic::Status,
        >;
        async fn get_material_valuation(
            &self,
            request: tonic::Request<super::GetMaterialValuationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetMaterialValuationResponse>,
            tonic::Status,
        >;
        async fn run_material_valuation(
            &self,
            request: tonic::Request<super::RunMaterialValuationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RunMaterialValuationResponse>,
            tonic::Status,
        >;
        async fn create_purchase_info_record(
            &self,
            request: tonic::Request<super::CreatePurchaseInfoRecordRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreatePurchaseInfoRecordResponse>,
            tonic::Status,
        >;
        async fn update_purchase_info_record(
            &self,
            request: tonic::Request<super::UpdatePurchaseInfoRecordRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UpdatePurchaseInfoRecordResponse>,
            tonic::Status,
        >;
        async fn get_purchase_info_record(
            &self,
            request: tonic::Request<super::GetPurchaseInfoRecordRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetPurchaseInfoRecordResponse>,
            tonic::Status,
        >;
        async fn list_purchase_info_records(
            &self,
            request: tonic::Request<super::ListPurchaseInfoRecordsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPurchaseInfoRecordsResponse>,
            tonic::Status,
        >;
        async fn create_source_list(
            &self,
            request: tonic::Request<super::CreateSourceListRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSourceListResponse>,
            tonic::Status,
        >;
        async fn get_source_list(
            &self,
            request: tonic::Request<super::GetSourceListRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSourceListResponse>,
            tonic::Status,
        >;
        async fn list_source_lists(
            &self,
            request: tonic::Request<super::ListSourceListsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSourceListsResponse>,
            tonic::Status,
        >;
        async fn evaluate_vendor(
            &self,
            request: tonic::Request<super::EvaluateVendorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::EvaluateVendorResponse>,
            tonic::Status,
        >;
        async fn get_vendor_evaluation(
            &self,
            request: tonic::Request<super::GetVendorEvaluationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetVendorEvaluationResponse>,
            tonic::Status,
        >;
        async fn create_rfq(
            &self,
            request: tonic::Request<super::CreateRfqRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateRfqResponse>,
            tonic::Status,
        >;
        async fn submit_rfq_to_vendors(
            &self,
            request: tonic::Request<super::SubmitRfqToVendorsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SubmitRfqToVendorsResponse>,
            tonic::Status,
        >;
        async fn create_quotation(
            &self,
            request: tonic::Request<super::CreateQuotationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateQuotationResponse>,
            tonic::Status,
        >;
        async fn compare_quotations(
            &self,
            request: tonic::Request<super::CompareQuotationsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CompareQuotationsResponse>,
            tonic::Status,
        >;
        async fn get_rfq(
            &self,
            request: tonic::Request<super::GetRfqRequest>,
        ) -> std::result::Result<tonic::Response<super::GetRfqResponse>, tonic::Status>;
        async fn list_rf_qs(
            &self,
            request: tonic::Request<super::ListRfQsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListRfQsResponse>,
            tonic::Status,
        >;
        async fn create_stock_transport_order(
            &self,
            request: tonic::Request<super::CreateStockTransportOrderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateStockTransportOrderResponse>,
            tonic::Status,
        >;
        async fn post_sto_outbound_delivery(
            &self,
            request: tonic::Request<super::PostStoOutboundDeliveryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostStoOutboundDeliveryResponse>,
            tonic::Status,
        >;
        async fn post_sto_goods_issue(
            &self,
            request: tonic::Request<super::PostStoGoodsIssueRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostStoGoodsIssueResponse>,
            tonic::Status,
        >;
        async fn post_sto_goods_receipt(
            &self,
            request: tonic::Request<super::PostStoGoodsReceiptRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostStoGoodsReceiptResponse>,
            tonic::Status,
        >;
        async fn create_subcontracting_po(
            &self,
            request: tonic::Request<super::CreateSubcontractingPoRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateSubcontractingPoResponse>,
            tonic::Status,
        >;
        async fn provide_components_to_subcontractor(
            &self,
            request: tonic::Request<super::ProvideComponentsToSubcontractorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ProvideComponentsToSubcontractorResponse>,
            tonic::Status,
        >;
        async fn receive_subcontracted_material(
            &self,
            request: tonic::Request<super::ReceiveSubcontractedMaterialRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReceiveSubcontractedMaterialResponse>,
            tonic::Status,
        >;
        async fn post_consignment_settlement(
            &self,
            request: tonic::Request<super::PostConsignmentSettlementRequest>,
        ) -> std::result::Result<
            tonic::Response<super::PostConsignmentSettlementResponse>,
            tonic::Status,
        >;
        async fn get_consignment_stock(
            &self,
            request: tonic::Request<super::GetConsignmentStockRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetConsignmentStockResponse>,
            tonic::Status,
        >;
        async fn create_service_po(
            &self,
            request: tonic::Request<super::CreateServicePoRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateServicePoResponse>,
            tonic::Status,
        >;
        async fn create_service_entry_sheet(
            &self,
            request: tonic::Request<super::CreateServiceEntrySheetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateServiceEntrySheetResponse>,
            tonic::Status,
        >;
        async fn accept_service_entry_sheet(
            &self,
            request: tonic::Request<super::AcceptServiceEntrySheetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AcceptServiceEntrySheetResponse>,
            tonic::Status,
        >;
        async fn create_unit_of_measure_conversion(
            &self,
            request: tonic::Request<super::CreateUnitOfMeasureConversionRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateUnitOfMeasureConversionResponse>,
            tonic::Status,
        >;
        async fn get_unit_of_measure_conversions(
            &self,
            request: tonic::Request<super::GetUnitOfMeasureConversionsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetUnitOfMeasureConversionsResponse>,
            tonic::Status,
        >;
        async fn assign_serial_numbers(
            &self,
            request: tonic::Request<super::AssignSerialNumbersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AssignSerialNumbersResponse>,
            tonic::Status,
        >;
        async fn get_serial_number_history(
            &self,
            request: tonic::Request<super::GetSerialNumberHistoryRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSerialNumberHistoryResponse>,
            tonic::Status,
        >;
        async fn create_reservation(
            &self,
            request: tonic::Request<super::CreateReservationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateReservationResponse>,
            tonic::Status,
        >;
        async fn get_reservation(
            &self,
            request: tonic::Request<super::GetReservationRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetReservationResponse>,
            tonic::Status,
        >;
        async fn create_release_strategy(
            &self,
            request: tonic::Request<super::CreateReleaseStrategyRequest>,
        ) -> std::result::Result<
            tonic::Response<super::CreateReleaseStrategyResponse>,
            tonic::Status,
        >;
        async fn release_document(
            &self,
            request: tonic::Request<super::ReleaseDocumentRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ReleaseDocumentResponse>,
            tonic::Status,
        >;
        async fn configure_number_range(
            &self,
            request: tonic::Request<super::ConfigureNumberRangeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ConfigureNumberRangeResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct MaterialsServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> MaterialsServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for MaterialsServiceServer<T>
    where
        T: MaterialsService,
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
                "/killer.materials.v1.MaterialsService/CreateMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct CreateMaterialSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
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
                                <T as MaterialsService>::create_material(&inner, request)
                                    .await
                            };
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
                "/killer.materials.v1.MaterialsService/UpdateMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateMaterialSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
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
                                <T as MaterialsService>::update_material(&inner, request)
                                    .await
                            };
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
                "/killer.materials.v1.MaterialsService/GetMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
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
                                <T as MaterialsService>::get_material(&inner, request).await
                            };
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
                "/killer.materials.v1.MaterialsService/ListMaterials" => {
                    #[allow(non_camel_case_types)]
                    struct ListMaterialsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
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
                                <T as MaterialsService>::list_materials(&inner, request)
                                    .await
                            };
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
                "/killer.materials.v1.MaterialsService/DeleteMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct DeleteMaterialSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::DeleteMaterialRequest>
                    for DeleteMaterialSvc<T> {
                        type Response = super::DeleteMaterialResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::DeleteMaterialRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::delete_material(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = DeleteMaterialSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ExtendMaterialToPlant" => {
                    #[allow(non_camel_case_types)]
                    struct ExtendMaterialToPlantSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ExtendMaterialToPlantRequest>
                    for ExtendMaterialToPlantSvc<T> {
                        type Response = super::ExtendMaterialToPlantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ExtendMaterialToPlantRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::extend_material_to_plant(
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
                        let method = ExtendMaterialToPlantSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialPlantView" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialPlantViewSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialPlantViewRequest>
                    for GetMaterialPlantViewSvc<T> {
                        type Response = super::GetMaterialPlantViewResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialPlantViewRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_plant_view(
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
                        let method = GetMaterialPlantViewSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ExtendMaterialToPurchOrg" => {
                    #[allow(non_camel_case_types)]
                    struct ExtendMaterialToPurchOrgSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ExtendMaterialToPurchOrgRequest>
                    for ExtendMaterialToPurchOrgSvc<T> {
                        type Response = super::ExtendMaterialToPurchOrgResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ExtendMaterialToPurchOrgRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::extend_material_to_purch_org(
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
                        let method = ExtendMaterialToPurchOrgSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialPurchOrgView" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialPurchOrgViewSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialPurchOrgViewRequest>
                    for GetMaterialPurchOrgViewSvc<T> {
                        type Response = super::GetMaterialPurchOrgViewResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetMaterialPurchOrgViewRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_purch_org_view(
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
                        let method = GetMaterialPurchOrgViewSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ExtendMaterialToSalesOrg" => {
                    #[allow(non_camel_case_types)]
                    struct ExtendMaterialToSalesOrgSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ExtendMaterialToSalesOrgRequest>
                    for ExtendMaterialToSalesOrgSvc<T> {
                        type Response = super::ExtendMaterialToSalesOrgResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ExtendMaterialToSalesOrgRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::extend_material_to_sales_org(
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
                        let method = ExtendMaterialToSalesOrgSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialSalesOrgView" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialSalesOrgViewSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialSalesOrgViewRequest>
                    for GetMaterialSalesOrgViewSvc<T> {
                        type Response = super::GetMaterialSalesOrgViewResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetMaterialSalesOrgViewRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_sales_org_view(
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
                        let method = GetMaterialSalesOrgViewSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ExtendMaterialToMRP" => {
                    #[allow(non_camel_case_types)]
                    struct ExtendMaterialToMRPSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ExtendMaterialToMrpRequest>
                    for ExtendMaterialToMRPSvc<T> {
                        type Response = super::ExtendMaterialToMrpResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ExtendMaterialToMrpRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::extend_material_to_mrp(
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
                        let method = ExtendMaterialToMRPSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialMRPView" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialMRPViewSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialMrpViewRequest>
                    for GetMaterialMRPViewSvc<T> {
                        type Response = super::GetMaterialMrpViewResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialMrpViewRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_mrp_view(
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
                        let method = GetMaterialMRPViewSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateMaterialType" => {
                    #[allow(non_camel_case_types)]
                    struct CreateMaterialTypeSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateMaterialTypeRequest>
                    for CreateMaterialTypeSvc<T> {
                        type Response = super::CreateMaterialTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateMaterialTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_material_type(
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
                        let method = CreateMaterialTypeSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialType" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialTypeSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialTypeRequest>
                    for GetMaterialTypeSvc<T> {
                        type Response = super::GetMaterialTypeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialTypeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_type(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetMaterialTypeSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListMaterialTypes" => {
                    #[allow(non_camel_case_types)]
                    struct ListMaterialTypesSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListMaterialTypesRequest>
                    for ListMaterialTypesSvc<T> {
                        type Response = super::ListMaterialTypesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListMaterialTypesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_material_types(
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
                        let method = ListMaterialTypesSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateMaterialGroup" => {
                    #[allow(non_camel_case_types)]
                    struct CreateMaterialGroupSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateMaterialGroupRequest>
                    for CreateMaterialGroupSvc<T> {
                        type Response = super::CreateMaterialGroupResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateMaterialGroupRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_material_group(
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
                        let method = CreateMaterialGroupSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialGroup" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialGroupSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialGroupRequest>
                    for GetMaterialGroupSvc<T> {
                        type Response = super::GetMaterialGroupResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialGroupRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_group(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetMaterialGroupSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListMaterialGroups" => {
                    #[allow(non_camel_case_types)]
                    struct ListMaterialGroupsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListMaterialGroupsRequest>
                    for ListMaterialGroupsSvc<T> {
                        type Response = super::ListMaterialGroupsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListMaterialGroupsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_material_groups(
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
                        let method = ListMaterialGroupsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateValuationClass" => {
                    #[allow(non_camel_case_types)]
                    struct CreateValuationClassSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateValuationClassRequest>
                    for CreateValuationClassSvc<T> {
                        type Response = super::CreateValuationClassResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateValuationClassRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_valuation_class(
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
                        let method = CreateValuationClassSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetValuationClass" => {
                    #[allow(non_camel_case_types)]
                    struct GetValuationClassSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetValuationClassRequest>
                    for GetValuationClassSvc<T> {
                        type Response = super::GetValuationClassResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetValuationClassRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_valuation_class(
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
                        let method = GetValuationClassSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListValuationClasses" => {
                    #[allow(non_camel_case_types)]
                    struct ListValuationClassesSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListValuationClassesRequest>
                    for ListValuationClassesSvc<T> {
                        type Response = super::ListValuationClassesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListValuationClassesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_valuation_classes(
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
                        let method = ListValuationClassesSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePurchasingOrganization" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePurchasingOrganizationSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::CreatePurchasingOrganizationRequest,
                    > for CreatePurchasingOrganizationSvc<T> {
                        type Response = super::CreatePurchasingOrganizationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePurchasingOrganizationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_purchasing_organization(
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
                        let method = CreatePurchasingOrganizationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPurchasingOrganization" => {
                    #[allow(non_camel_case_types)]
                    struct GetPurchasingOrganizationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::GetPurchasingOrganizationRequest,
                    > for GetPurchasingOrganizationSvc<T> {
                        type Response = super::GetPurchasingOrganizationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetPurchasingOrganizationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_purchasing_organization(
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
                        let method = GetPurchasingOrganizationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListPurchasingOrganizations" => {
                    #[allow(non_camel_case_types)]
                    struct ListPurchasingOrganizationsSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::ListPurchasingOrganizationsRequest,
                    > for ListPurchasingOrganizationsSvc<T> {
                        type Response = super::ListPurchasingOrganizationsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListPurchasingOrganizationsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_purchasing_organizations(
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
                        let method = ListPurchasingOrganizationsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePurchasingGroup" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePurchasingGroupSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreatePurchasingGroupRequest>
                    for CreatePurchasingGroupSvc<T> {
                        type Response = super::CreatePurchasingGroupResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreatePurchasingGroupRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_purchasing_group(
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
                        let method = CreatePurchasingGroupSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPurchasingGroup" => {
                    #[allow(non_camel_case_types)]
                    struct GetPurchasingGroupSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetPurchasingGroupRequest>
                    for GetPurchasingGroupSvc<T> {
                        type Response = super::GetPurchasingGroupResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPurchasingGroupRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_purchasing_group(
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
                        let method = GetPurchasingGroupSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListPurchasingGroups" => {
                    #[allow(non_camel_case_types)]
                    struct ListPurchasingGroupsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListPurchasingGroupsRequest>
                    for ListPurchasingGroupsSvc<T> {
                        type Response = super::ListPurchasingGroupsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPurchasingGroupsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_purchasing_groups(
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
                        let method = ListPurchasingGroupsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePlant" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePlantSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreatePlantRequest>
                    for CreatePlantSvc<T> {
                        type Response = super::CreatePlantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreatePlantRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_plant(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreatePlantSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPlant" => {
                    #[allow(non_camel_case_types)]
                    struct GetPlantSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetPlantRequest>
                    for GetPlantSvc<T> {
                        type Response = super::GetPlantResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPlantRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_plant(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetPlantSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListPlants" => {
                    #[allow(non_camel_case_types)]
                    struct ListPlantsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListPlantsRequest>
                    for ListPlantsSvc<T> {
                        type Response = super::ListPlantsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPlantsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_plants(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListPlantsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateStorageLocation" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStorageLocationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateStorageLocationRequest>
                    for CreateStorageLocationSvc<T> {
                        type Response = super::CreateStorageLocationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateStorageLocationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_storage_location(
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
                        let method = CreateStorageLocationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetStorageLocation" => {
                    #[allow(non_camel_case_types)]
                    struct GetStorageLocationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetStorageLocationRequest>
                    for GetStorageLocationSvc<T> {
                        type Response = super::GetStorageLocationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetStorageLocationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_storage_location(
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
                        let method = GetStorageLocationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListStorageLocations" => {
                    #[allow(non_camel_case_types)]
                    struct ListStorageLocationsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListStorageLocationsRequest>
                    for ListStorageLocationsSvc<T> {
                        type Response = super::ListStorageLocationsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListStorageLocationsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_storage_locations(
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
                        let method = ListStorageLocationsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateVendor" => {
                    #[allow(non_camel_case_types)]
                    struct CreateVendorSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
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
                                <T as MaterialsService>::create_vendor(&inner, request)
                                    .await
                            };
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
                "/killer.materials.v1.MaterialsService/UpdateVendor" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateVendorSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::UpdateVendorRequest>
                    for UpdateVendorSvc<T> {
                        type Response = super::UpdateVendorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UpdateVendorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::update_vendor(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UpdateVendorSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetVendor" => {
                    #[allow(non_camel_case_types)]
                    struct GetVendorSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetVendorRequest>
                    for GetVendorSvc<T> {
                        type Response = super::GetVendorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetVendorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_vendor(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetVendorSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListVendors" => {
                    #[allow(non_camel_case_types)]
                    struct ListVendorsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListVendorsRequest>
                    for ListVendorsSvc<T> {
                        type Response = super::ListVendorsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListVendorsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_vendors(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListVendorsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePurchaseRequisition" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePurchaseRequisitionSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::CreatePurchaseRequisitionRequest,
                    > for CreatePurchaseRequisitionSvc<T> {
                        type Response = super::CreatePurchaseRequisitionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePurchaseRequisitionRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_purchase_requisition(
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
                        let method = CreatePurchaseRequisitionSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ApprovePurchaseRequisition" => {
                    #[allow(non_camel_case_types)]
                    struct ApprovePurchaseRequisitionSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::ApprovePurchaseRequisitionRequest,
                    > for ApprovePurchaseRequisitionSvc<T> {
                        type Response = super::ApprovePurchaseRequisitionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ApprovePurchaseRequisitionRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::approve_purchase_requisition(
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
                        let method = ApprovePurchaseRequisitionSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPurchaseRequisition" => {
                    #[allow(non_camel_case_types)]
                    struct GetPurchaseRequisitionSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetPurchaseRequisitionRequest>
                    for GetPurchaseRequisitionSvc<T> {
                        type Response = super::GetPurchaseRequisitionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPurchaseRequisitionRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_purchase_requisition(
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
                        let method = GetPurchaseRequisitionSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListPurchaseRequisitions" => {
                    #[allow(non_camel_case_types)]
                    struct ListPurchaseRequisitionsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListPurchaseRequisitionsRequest>
                    for ListPurchaseRequisitionsSvc<T> {
                        type Response = super::ListPurchaseRequisitionsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListPurchaseRequisitionsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_purchase_requisitions(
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
                        let method = ListPurchaseRequisitionsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePurchaseOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePurchaseOrderSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreatePurchaseOrderRequest>
                    for CreatePurchaseOrderSvc<T> {
                        type Response = super::CreatePurchaseOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreatePurchaseOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_purchase_order(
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
                        let method = CreatePurchaseOrderSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ConfirmPurchaseOrder" => {
                    #[allow(non_camel_case_types)]
                    struct ConfirmPurchaseOrderSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ConfirmPurchaseOrderRequest>
                    for ConfirmPurchaseOrderSvc<T> {
                        type Response = super::ConfirmPurchaseOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ConfirmPurchaseOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::confirm_purchase_order(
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
                        let method = ConfirmPurchaseOrderSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPurchaseOrder" => {
                    #[allow(non_camel_case_types)]
                    struct GetPurchaseOrderSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetPurchaseOrderRequest>
                    for GetPurchaseOrderSvc<T> {
                        type Response = super::GetPurchaseOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPurchaseOrderRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_purchase_order(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetPurchaseOrderSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListPurchaseOrders" => {
                    #[allow(non_camel_case_types)]
                    struct ListPurchaseOrdersSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListPurchaseOrdersRequest>
                    for ListPurchaseOrdersSvc<T> {
                        type Response = super::ListPurchaseOrdersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPurchaseOrdersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_purchase_orders(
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
                        let method = ListPurchaseOrdersSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostGoodsReceipt" => {
                    #[allow(non_camel_case_types)]
                    struct PostGoodsReceiptSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::PostGoodsReceiptRequest>
                    for PostGoodsReceiptSvc<T> {
                        type Response = super::PostGoodsReceiptResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostGoodsReceiptRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_goods_receipt(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = PostGoodsReceiptSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ReverseGoodsReceipt" => {
                    #[allow(non_camel_case_types)]
                    struct ReverseGoodsReceiptSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ReverseGoodsReceiptRequest>
                    for ReverseGoodsReceiptSvc<T> {
                        type Response = super::ReverseGoodsReceiptResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReverseGoodsReceiptRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::reverse_goods_receipt(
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
                        let method = ReverseGoodsReceiptSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateInvoiceVerification" => {
                    #[allow(non_camel_case_types)]
                    struct CreateInvoiceVerificationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::CreateInvoiceVerificationRequest,
                    > for CreateInvoiceVerificationSvc<T> {
                        type Response = super::CreateInvoiceVerificationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateInvoiceVerificationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_invoice_verification(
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
                        let method = CreateInvoiceVerificationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostInvoiceVerification" => {
                    #[allow(non_camel_case_types)]
                    struct PostInvoiceVerificationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::PostInvoiceVerificationRequest>
                    for PostInvoiceVerificationSvc<T> {
                        type Response = super::PostInvoiceVerificationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::PostInvoiceVerificationRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_invoice_verification(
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
                        let method = PostInvoiceVerificationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateOutlineAgreement" => {
                    #[allow(non_camel_case_types)]
                    struct CreateOutlineAgreementSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateOutlineAgreementRequest>
                    for CreateOutlineAgreementSvc<T> {
                        type Response = super::CreateOutlineAgreementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateOutlineAgreementRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_outline_agreement(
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
                        let method = CreateOutlineAgreementSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetOutlineAgreement" => {
                    #[allow(non_camel_case_types)]
                    struct GetOutlineAgreementSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetOutlineAgreementRequest>
                    for GetOutlineAgreementSvc<T> {
                        type Response = super::GetOutlineAgreementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetOutlineAgreementRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_outline_agreement(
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
                        let method = GetOutlineAgreementSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListOutlineAgreements" => {
                    #[allow(non_camel_case_types)]
                    struct ListOutlineAgreementsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListOutlineAgreementsRequest>
                    for ListOutlineAgreementsSvc<T> {
                        type Response = super::ListOutlineAgreementsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListOutlineAgreementsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_outline_agreements(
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
                        let method = ListOutlineAgreementsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostGoodsMovement" => {
                    #[allow(non_camel_case_types)]
                    struct PostGoodsMovementSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::PostGoodsMovementRequest>
                    for PostGoodsMovementSvc<T> {
                        type Response = super::PostGoodsMovementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostGoodsMovementRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_goods_movement(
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
                        let method = PostGoodsMovementSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ReverseGoodsMovement" => {
                    #[allow(non_camel_case_types)]
                    struct ReverseGoodsMovementSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ReverseGoodsMovementRequest>
                    for ReverseGoodsMovementSvc<T> {
                        type Response = super::ReverseGoodsMovementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReverseGoodsMovementRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::reverse_goods_movement(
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
                        let method = ReverseGoodsMovementSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListGoodsMovements" => {
                    #[allow(non_camel_case_types)]
                    struct ListGoodsMovementsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListGoodsMovementsRequest>
                    for ListGoodsMovementsSvc<T> {
                        type Response = super::ListGoodsMovementsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListGoodsMovementsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_goods_movements(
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
                        let method = ListGoodsMovementsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateBatch" => {
                    #[allow(non_camel_case_types)]
                    struct CreateBatchSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateBatchRequest>
                    for CreateBatchSvc<T> {
                        type Response = super::CreateBatchResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateBatchRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_batch(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateBatchSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetBatch" => {
                    #[allow(non_camel_case_types)]
                    struct GetBatchSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetBatchRequest>
                    for GetBatchSvc<T> {
                        type Response = super::GetBatchResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetBatchRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_batch(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetBatchSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListBatches" => {
                    #[allow(non_camel_case_types)]
                    struct ListBatchesSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListBatchesRequest>
                    for ListBatchesSvc<T> {
                        type Response = super::ListBatchesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListBatchesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_batches(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListBatchesSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePhysicalInventoryDocument" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePhysicalInventoryDocumentSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::CreatePhysicalInventoryDocumentRequest,
                    > for CreatePhysicalInventoryDocumentSvc<T> {
                        type Response = super::CreatePhysicalInventoryDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePhysicalInventoryDocumentRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_physical_inventory_document(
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
                        let method = CreatePhysicalInventoryDocumentSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostPhysicalInventoryCount" => {
                    #[allow(non_camel_case_types)]
                    struct PostPhysicalInventoryCountSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::PostPhysicalInventoryCountRequest,
                    > for PostPhysicalInventoryCountSvc<T> {
                        type Response = super::PostPhysicalInventoryCountResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::PostPhysicalInventoryCountRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_physical_inventory_count(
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
                        let method = PostPhysicalInventoryCountSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPhysicalInventoryDocument" => {
                    #[allow(non_camel_case_types)]
                    struct GetPhysicalInventoryDocumentSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::GetPhysicalInventoryDocumentRequest,
                    > for GetPhysicalInventoryDocumentSvc<T> {
                        type Response = super::GetPhysicalInventoryDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetPhysicalInventoryDocumentRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_physical_inventory_document(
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
                        let method = GetPhysicalInventoryDocumentSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialStock" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialStockSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialStockRequest>
                    for GetMaterialStockSvc<T> {
                        type Response = super::GetMaterialStockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialStockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_stock(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetMaterialStockSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetMaterialValuation" => {
                    #[allow(non_camel_case_types)]
                    struct GetMaterialValuationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetMaterialValuationRequest>
                    for GetMaterialValuationSvc<T> {
                        type Response = super::GetMaterialValuationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetMaterialValuationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_material_valuation(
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
                        let method = GetMaterialValuationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/RunMaterialValuation" => {
                    #[allow(non_camel_case_types)]
                    struct RunMaterialValuationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::RunMaterialValuationRequest>
                    for RunMaterialValuationSvc<T> {
                        type Response = super::RunMaterialValuationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RunMaterialValuationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::run_material_valuation(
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
                        let method = RunMaterialValuationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreatePurchaseInfoRecord" => {
                    #[allow(non_camel_case_types)]
                    struct CreatePurchaseInfoRecordSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreatePurchaseInfoRecordRequest>
                    for CreatePurchaseInfoRecordSvc<T> {
                        type Response = super::CreatePurchaseInfoRecordResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreatePurchaseInfoRecordRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_purchase_info_record(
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
                        let method = CreatePurchaseInfoRecordSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/UpdatePurchaseInfoRecord" => {
                    #[allow(non_camel_case_types)]
                    struct UpdatePurchaseInfoRecordSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::UpdatePurchaseInfoRecordRequest>
                    for UpdatePurchaseInfoRecordSvc<T> {
                        type Response = super::UpdatePurchaseInfoRecordResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdatePurchaseInfoRecordRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::update_purchase_info_record(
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
                        let method = UpdatePurchaseInfoRecordSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetPurchaseInfoRecord" => {
                    #[allow(non_camel_case_types)]
                    struct GetPurchaseInfoRecordSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetPurchaseInfoRecordRequest>
                    for GetPurchaseInfoRecordSvc<T> {
                        type Response = super::GetPurchaseInfoRecordResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPurchaseInfoRecordRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_purchase_info_record(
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
                        let method = GetPurchaseInfoRecordSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListPurchaseInfoRecords" => {
                    #[allow(non_camel_case_types)]
                    struct ListPurchaseInfoRecordsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListPurchaseInfoRecordsRequest>
                    for ListPurchaseInfoRecordsSvc<T> {
                        type Response = super::ListPurchaseInfoRecordsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListPurchaseInfoRecordsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_purchase_info_records(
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
                        let method = ListPurchaseInfoRecordsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateSourceList" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSourceListSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateSourceListRequest>
                    for CreateSourceListSvc<T> {
                        type Response = super::CreateSourceListResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateSourceListRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_source_list(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateSourceListSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetSourceList" => {
                    #[allow(non_camel_case_types)]
                    struct GetSourceListSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetSourceListRequest>
                    for GetSourceListSvc<T> {
                        type Response = super::GetSourceListResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSourceListRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_source_list(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetSourceListSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListSourceLists" => {
                    #[allow(non_camel_case_types)]
                    struct ListSourceListsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListSourceListsRequest>
                    for ListSourceListsSvc<T> {
                        type Response = super::ListSourceListsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListSourceListsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_source_lists(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListSourceListsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/EvaluateVendor" => {
                    #[allow(non_camel_case_types)]
                    struct EvaluateVendorSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::EvaluateVendorRequest>
                    for EvaluateVendorSvc<T> {
                        type Response = super::EvaluateVendorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::EvaluateVendorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::evaluate_vendor(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = EvaluateVendorSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetVendorEvaluation" => {
                    #[allow(non_camel_case_types)]
                    struct GetVendorEvaluationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetVendorEvaluationRequest>
                    for GetVendorEvaluationSvc<T> {
                        type Response = super::GetVendorEvaluationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetVendorEvaluationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_vendor_evaluation(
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
                        let method = GetVendorEvaluationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateRFQ" => {
                    #[allow(non_camel_case_types)]
                    struct CreateRFQSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateRfqRequest>
                    for CreateRFQSvc<T> {
                        type Response = super::CreateRfqResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateRfqRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_rfq(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateRFQSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/SubmitRFQToVendors" => {
                    #[allow(non_camel_case_types)]
                    struct SubmitRFQToVendorsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::SubmitRfqToVendorsRequest>
                    for SubmitRFQToVendorsSvc<T> {
                        type Response = super::SubmitRfqToVendorsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SubmitRfqToVendorsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::submit_rfq_to_vendors(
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
                        let method = SubmitRFQToVendorsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateQuotation" => {
                    #[allow(non_camel_case_types)]
                    struct CreateQuotationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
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
                                <T as MaterialsService>::create_quotation(&inner, request)
                                    .await
                            };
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
                "/killer.materials.v1.MaterialsService/CompareQuotations" => {
                    #[allow(non_camel_case_types)]
                    struct CompareQuotationsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CompareQuotationsRequest>
                    for CompareQuotationsSvc<T> {
                        type Response = super::CompareQuotationsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CompareQuotationsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::compare_quotations(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CompareQuotationsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetRFQ" => {
                    #[allow(non_camel_case_types)]
                    struct GetRFQSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetRfqRequest>
                    for GetRFQSvc<T> {
                        type Response = super::GetRfqResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetRfqRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_rfq(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetRFQSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ListRFQs" => {
                    #[allow(non_camel_case_types)]
                    struct ListRFQsSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ListRfQsRequest>
                    for ListRFQsSvc<T> {
                        type Response = super::ListRfQsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListRfQsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::list_rf_qs(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListRFQsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateStockTransportOrder" => {
                    #[allow(non_camel_case_types)]
                    struct CreateStockTransportOrderSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::CreateStockTransportOrderRequest,
                    > for CreateStockTransportOrderSvc<T> {
                        type Response = super::CreateStockTransportOrderResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateStockTransportOrderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_stock_transport_order(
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
                        let method = CreateStockTransportOrderSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostSTOOutboundDelivery" => {
                    #[allow(non_camel_case_types)]
                    struct PostSTOOutboundDeliverySvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::PostStoOutboundDeliveryRequest>
                    for PostSTOOutboundDeliverySvc<T> {
                        type Response = super::PostStoOutboundDeliveryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::PostStoOutboundDeliveryRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_sto_outbound_delivery(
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
                        let method = PostSTOOutboundDeliverySvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostSTOGoodsIssue" => {
                    #[allow(non_camel_case_types)]
                    struct PostSTOGoodsIssueSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::PostStoGoodsIssueRequest>
                    for PostSTOGoodsIssueSvc<T> {
                        type Response = super::PostStoGoodsIssueResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostStoGoodsIssueRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_sto_goods_issue(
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
                        let method = PostSTOGoodsIssueSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostSTOGoodsReceipt" => {
                    #[allow(non_camel_case_types)]
                    struct PostSTOGoodsReceiptSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::PostStoGoodsReceiptRequest>
                    for PostSTOGoodsReceiptSvc<T> {
                        type Response = super::PostStoGoodsReceiptResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::PostStoGoodsReceiptRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_sto_goods_receipt(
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
                        let method = PostSTOGoodsReceiptSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateSubcontractingPO" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSubcontractingPOSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateSubcontractingPoRequest>
                    for CreateSubcontractingPOSvc<T> {
                        type Response = super::CreateSubcontractingPoResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateSubcontractingPoRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_subcontracting_po(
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
                        let method = CreateSubcontractingPOSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ProvideComponentsToSubcontractor" => {
                    #[allow(non_camel_case_types)]
                    struct ProvideComponentsToSubcontractorSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::ProvideComponentsToSubcontractorRequest,
                    > for ProvideComponentsToSubcontractorSvc<T> {
                        type Response = super::ProvideComponentsToSubcontractorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ProvideComponentsToSubcontractorRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::provide_components_to_subcontractor(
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
                        let method = ProvideComponentsToSubcontractorSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ReceiveSubcontractedMaterial" => {
                    #[allow(non_camel_case_types)]
                    struct ReceiveSubcontractedMaterialSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::ReceiveSubcontractedMaterialRequest,
                    > for ReceiveSubcontractedMaterialSvc<T> {
                        type Response = super::ReceiveSubcontractedMaterialResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ReceiveSubcontractedMaterialRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::receive_subcontracted_material(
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
                        let method = ReceiveSubcontractedMaterialSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/PostConsignmentSettlement" => {
                    #[allow(non_camel_case_types)]
                    struct PostConsignmentSettlementSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::PostConsignmentSettlementRequest,
                    > for PostConsignmentSettlementSvc<T> {
                        type Response = super::PostConsignmentSettlementResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::PostConsignmentSettlementRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::post_consignment_settlement(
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
                        let method = PostConsignmentSettlementSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetConsignmentStock" => {
                    #[allow(non_camel_case_types)]
                    struct GetConsignmentStockSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetConsignmentStockRequest>
                    for GetConsignmentStockSvc<T> {
                        type Response = super::GetConsignmentStockResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetConsignmentStockRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_consignment_stock(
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
                        let method = GetConsignmentStockSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateServicePO" => {
                    #[allow(non_camel_case_types)]
                    struct CreateServicePOSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateServicePoRequest>
                    for CreateServicePOSvc<T> {
                        type Response = super::CreateServicePoResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateServicePoRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_service_po(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateServicePOSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateServiceEntrySheet" => {
                    #[allow(non_camel_case_types)]
                    struct CreateServiceEntrySheetSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateServiceEntrySheetRequest>
                    for CreateServiceEntrySheetSvc<T> {
                        type Response = super::CreateServiceEntrySheetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateServiceEntrySheetRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_service_entry_sheet(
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
                        let method = CreateServiceEntrySheetSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/AcceptServiceEntrySheet" => {
                    #[allow(non_camel_case_types)]
                    struct AcceptServiceEntrySheetSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::AcceptServiceEntrySheetRequest>
                    for AcceptServiceEntrySheetSvc<T> {
                        type Response = super::AcceptServiceEntrySheetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::AcceptServiceEntrySheetRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::accept_service_entry_sheet(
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
                        let method = AcceptServiceEntrySheetSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateUnitOfMeasureConversion" => {
                    #[allow(non_camel_case_types)]
                    struct CreateUnitOfMeasureConversionSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::CreateUnitOfMeasureConversionRequest,
                    > for CreateUnitOfMeasureConversionSvc<T> {
                        type Response = super::CreateUnitOfMeasureConversionResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateUnitOfMeasureConversionRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_unit_of_measure_conversion(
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
                        let method = CreateUnitOfMeasureConversionSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetUnitOfMeasureConversions" => {
                    #[allow(non_camel_case_types)]
                    struct GetUnitOfMeasureConversionsSvc<T: MaterialsService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<
                        super::GetUnitOfMeasureConversionsRequest,
                    > for GetUnitOfMeasureConversionsSvc<T> {
                        type Response = super::GetUnitOfMeasureConversionsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetUnitOfMeasureConversionsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_unit_of_measure_conversions(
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
                        let method = GetUnitOfMeasureConversionsSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/AssignSerialNumbers" => {
                    #[allow(non_camel_case_types)]
                    struct AssignSerialNumbersSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::AssignSerialNumbersRequest>
                    for AssignSerialNumbersSvc<T> {
                        type Response = super::AssignSerialNumbersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::AssignSerialNumbersRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::assign_serial_numbers(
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
                        let method = AssignSerialNumbersSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetSerialNumberHistory" => {
                    #[allow(non_camel_case_types)]
                    struct GetSerialNumberHistorySvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetSerialNumberHistoryRequest>
                    for GetSerialNumberHistorySvc<T> {
                        type Response = super::GetSerialNumberHistoryResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSerialNumberHistoryRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_serial_number_history(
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
                        let method = GetSerialNumberHistorySvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateReservation" => {
                    #[allow(non_camel_case_types)]
                    struct CreateReservationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateReservationRequest>
                    for CreateReservationSvc<T> {
                        type Response = super::CreateReservationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateReservationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_reservation(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateReservationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/GetReservation" => {
                    #[allow(non_camel_case_types)]
                    struct GetReservationSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::GetReservationRequest>
                    for GetReservationSvc<T> {
                        type Response = super::GetReservationResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetReservationRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::get_reservation(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetReservationSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/CreateReleaseStrategy" => {
                    #[allow(non_camel_case_types)]
                    struct CreateReleaseStrategySvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::CreateReleaseStrategyRequest>
                    for CreateReleaseStrategySvc<T> {
                        type Response = super::CreateReleaseStrategyResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateReleaseStrategyRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::create_release_strategy(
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
                        let method = CreateReleaseStrategySvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ReleaseDocument" => {
                    #[allow(non_camel_case_types)]
                    struct ReleaseDocumentSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ReleaseDocumentRequest>
                    for ReleaseDocumentSvc<T> {
                        type Response = super::ReleaseDocumentResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReleaseDocumentRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::release_document(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ReleaseDocumentSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/killer.materials.v1.MaterialsService/ConfigureNumberRange" => {
                    #[allow(non_camel_case_types)]
                    struct ConfigureNumberRangeSvc<T: MaterialsService>(pub Arc<T>);
                    impl<
                        T: MaterialsService,
                    > tonic::server::UnaryService<super::ConfigureNumberRangeRequest>
                    for ConfigureNumberRangeSvc<T> {
                        type Response = super::ConfigureNumberRangeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ConfigureNumberRangeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as MaterialsService>::configure_number_range(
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
                        let method = ConfigureNumberRangeSvc(inner);
                        let codec = tonic::codec::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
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
    impl<T> Clone for MaterialsServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "killer.materials.v1.MaterialsService";
    impl<T> tonic::server::NamedService for MaterialsServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
