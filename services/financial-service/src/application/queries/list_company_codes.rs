//! 列表公司代码查询
//!
//! 本模块实现公司代码列表查询功能，支持分页。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};

use crate::domain::aggregates::CompanyCode;
use crate::domain::repositories::{CompanyCodeRepository, Page, Pagination};

/// 列表公司代码查询
///
/// 查询租户下的所有公司代码，支持分页。
#[derive(Debug, Clone)]
pub struct ListCompanyCodesQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 分页参数
    pub page: u32,
    /// 每页记录数
    pub page_size: u32,
}

impl Query for ListCompanyCodesQuery {}

/// 列表公司代码查询处理器
pub struct ListCompanyCodesHandler {
    /// 公司代码仓储
    repository: Arc<dyn CompanyCodeRepository>,
}

impl ListCompanyCodesHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn CompanyCodeRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListCompanyCodesQuery, Page<CompanyCode>> for ListCompanyCodesHandler {
    /// 执行列表查询
    ///
    /// # 返回
    /// 包含分页信息的公司代码列表
    async fn handle(&self, query: ListCompanyCodesQuery) -> Result<Page<CompanyCode>> {
        let pagination = Pagination::new(query.page, query.page_size);

        self.repository
            .list(&query.tenant_id, &pagination)
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
