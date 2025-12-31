//! 列表会计凭证查询
//!
//! 本模块实现会计凭证列表查询功能，支持过滤、分页和排序。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDateTime;
use cqrs::{Query, QueryHandler};
use uuid::Uuid;

use crate::domain::aggregates::{AccountingDocument, DocumentStatus};
use crate::domain::repositories::{
    DocumentFilter, DocumentRepository, Page, Pagination, Sort, SortDirection,
};
use crate::domain::value_objects::CompanyCode;

/// 列表会计凭证查询
///
/// 查询公司代码下的会计凭证，支持多种过滤条件、分页和排序。
#[derive(Debug, Clone)]
pub struct ListDocumentsQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码
    pub company_code: String,
    /// 会计年度过滤（可选）
    pub fiscal_year: Option<i32>,
    /// 凭证状态过滤（可选）
    pub statuses: Option<Vec<DocumentStatus>>,
    /// 凭证类型过滤（可选）
    pub document_type: Option<String>,
    /// 过账日期起始（可选）
    pub posting_date_from: Option<NaiveDateTime>,
    /// 过账日期结束（可选）
    pub posting_date_to: Option<NaiveDateTime>,
    /// 总账科目过滤（可选）
    pub gl_account: Option<String>,
    /// 业务伙伴过滤（可选）
    pub business_partner_id: Option<Uuid>,
    /// 分页参数
    pub page: u32,
    /// 每页记录数
    pub page_size: u32,
    /// 排序字段（可选，默认按过账日期降序）
    pub sort_by: Option<String>,
    /// 排序方向（可选，默认降序）
    pub sort_direction: Option<String>,
}

impl Query for ListDocumentsQuery {}

/// 列表会计凭证查询处理器
pub struct ListDocumentsHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl ListDocumentsHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<ListDocumentsQuery, Page<AccountingDocument>> for ListDocumentsHandler {
    /// 执行列表查询
    ///
    /// # 返回
    /// 包含分页信息的会计凭证列表
    async fn handle(&self, query: ListDocumentsQuery) -> Result<Page<AccountingDocument>> {
        // 解析公司代码
        let company_code = CompanyCode::new(&query.company_code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        // 构建过滤器
        let mut filter = DocumentFilter::new();

        if let Some(year) = query.fiscal_year {
            filter = filter.with_fiscal_year(year);
        }

        if let Some(statuses) = query.statuses {
            filter = filter.with_statuses(statuses);
        }

        if let Some(doc_type) = query.document_type {
            filter = filter.with_document_type(doc_type);
        }

        filter = filter.with_posting_date_range(query.posting_date_from, query.posting_date_to);

        filter.gl_account = query.gl_account;
        filter.business_partner_id = query.business_partner_id;

        // 构建分页参数
        let pagination = Pagination::new(query.page, query.page_size);

        // 构建排序规则
        let sort = if let Some(sort_field) = query.sort_by {
            let direction = match query.sort_direction.as_deref() {
                Some("asc") | Some("ASC") => SortDirection::Ascending,
                _ => SortDirection::Descending,
            };
            vec![Sort {
                field: sort_field,
                direction,
            }]
        } else {
            // 默认按过账日期降序
            vec![Sort::desc("posting_date")]
        };

        self.repository
            .list(
                &query.tenant_id,
                &company_code,
                &filter,
                &pagination,
                Some(&sort),
            )
            .await
            .map_err(|e| anyhow::anyhow!("仓储错误: {}", e))
    }
}
