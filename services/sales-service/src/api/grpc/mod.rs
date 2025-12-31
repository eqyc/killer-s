//! gRPC API 模块
//!
//! 本模块提供销售服务的 gRPC 接口实现。
//! 基于 Tonic 框架，使用 Protobuf 进行消息序列化。

mod converters;
mod sales_service;

pub use sales_service::SalesServiceImpl;

use std::sync::Arc;

use tonic::transport::Server;
use tracing::info;

use api_contracts::generated::killer_sales_v1_tonic::sales_service_server::SalesServiceServer;

use crate::domain::repositories::{
    OrderNumberGenerator, SalesOrderRepository,
    QuotationRepository, QuotationNumberGenerator,
};

/// gRPC 服务器配置
pub struct GrpcServerConfig {
    /// 监听地址
    pub addr: std::net::SocketAddr,
}

impl Default for GrpcServerConfig {
    fn default() -> Self {
        Self {
            addr: "0.0.0.0:50052".parse().unwrap(),
        }
    }
}

/// 启动 gRPC 服务器
///
/// # 参数
/// * `config` - 服务器配置
/// * `repository` - 销售订单仓储
/// * `order_number_generator` - 订单编号生成器
/// * `quotation_repository` - 报价单仓储
/// * `quotation_number_generator` - 报价单编号生成器
pub async fn serve(
    config: GrpcServerConfig,
    repository: Arc<dyn SalesOrderRepository>,
    order_number_generator: Arc<dyn OrderNumberGenerator>,
    quotation_repository: Arc<dyn QuotationRepository>,
    quotation_number_generator: Arc<dyn QuotationNumberGenerator>,
) -> Result<(), tonic::transport::Error> {
    let service = SalesServiceImpl::new(
        repository,
        order_number_generator,
        quotation_repository,
        quotation_number_generator,
    );

    info!("Sales gRPC 服务器启动于: {}", config.addr);

    Server::builder()
        .add_service(SalesServiceServer::new(service))
        .serve(config.addr)
        .await
}
