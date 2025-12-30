//! gRPC API 模块
//!
//! 本模块提供 MDG 服务的 gRPC 接口实现。
//! 基于 Tonic 框架，使用 Protobuf 进行消息序列化。
//!
//! # 服务端点
//! - 创建/读取/更新业务伙伴
//! - 角色管理
//! - 地址管理
//! - 银行账户管理

mod master_data_service;

pub use master_data_service::MasterDataServiceImpl;

use std::sync::Arc;

use tonic::transport::Server;
use tracing::info;

use api_contracts::generated::killer_mdg_v1::master_data_service_server::MasterDataServiceServer;

use crate::domain::repositories::{BpNumberGenerator, BusinessPartnerRepository};

/// gRPC 服务器配置
pub struct GrpcServerConfig {
    /// 监听地址
    pub addr: std::net::SocketAddr,
}

impl Default for GrpcServerConfig {
    fn default() -> Self {
        Self {
            addr: "0.0.0.0:50051".parse().unwrap(),
        }
    }
}

/// 启动 gRPC 服务器
///
/// # 参数
/// * `config` - 服务器配置
/// * `repository` - 业务伙伴仓储
/// * `bp_number_generator` - BP 编号生成器
pub async fn serve(
    config: GrpcServerConfig,
    repository: Arc<dyn BusinessPartnerRepository>,
    bp_number_generator: Arc<dyn BpNumberGenerator>,
) -> Result<(), tonic::transport::Error> {
    let service = MasterDataServiceImpl::new(repository, bp_number_generator);

    info!("正在启动 gRPC 服务器: {}", config.addr);

    Server::builder()
        .add_service(MasterDataServiceServer::new(service))
        .serve(config.addr)
        .await
}
