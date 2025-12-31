//! gRPC API 模块
//!
//! 本模块提供财务服务的 gRPC 接口实现。
//! 基于 Tonic 框架,使用 Protobuf 进行消息序列化。

mod converters;
mod financial_service;

pub use financial_service::FinancialServiceImpl;

use std::sync::Arc;

use tonic::transport::Server;
use tracing::info;

use api_contracts::generated::killer_financial_v1_tonic::financial_service_server::FinancialServiceServer;

use crate::domain::repositories::{
    ChartOfAccountsRepository, GLAccountRepository, CompanyCodeRepository, DocumentRepository,
};

/// gRPC 服务器配置
pub struct GrpcServerConfig {
    /// 监听地址
    pub addr: std::net::SocketAddr,
}

impl Default for GrpcServerConfig {
    fn default() -> Self {
        Self {
            addr: "0.0.0.0:50053".parse().unwrap(),
        }
    }
}

/// 启动 gRPC 服务器
///
/// # 参数
/// * `config` - 服务器配置
/// * `chart_of_accounts_repo` - 科目表仓储
/// * `gl_account_repo` - 总账科目仓储
/// * `company_code_repo` - 公司代码仓储
/// * `document_repo` - 会计凭证仓储
pub async fn serve(
    config: GrpcServerConfig,
    chart_of_accounts_repo: Arc<dyn ChartOfAccountsRepository>,
    gl_account_repo: Arc<dyn GLAccountRepository>,
    company_code_repo: Arc<dyn CompanyCodeRepository>,
    document_repo: Arc<dyn DocumentRepository>,
) -> Result<(), tonic::transport::Error> {
    let service = FinancialServiceImpl::new(
        chart_of_accounts_repo,
        gl_account_repo,
        company_code_repo,
        document_repo,
    );

    info!("Financial gRPC 服务器启动于: {}", config.addr);

    Server::builder()
        .add_service(FinancialServiceServer::new(service))
        .serve(config.addr)
        .await
}
