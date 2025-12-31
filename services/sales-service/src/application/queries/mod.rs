//! CQRS 查询模块
//!
//! 本模块包含所有销售订单的查询操作。
//! 遵循 CQRS 模式，查询负责读操作，与命令分离。
//!
//! # 查询列表
//! - `GetSalesOrderByIdQuery` - 按ID查询订单
//! - `GetSalesOrderByNumberQuery` - 按订单编号查询
//! - `ListSalesOrdersQuery` - 列表查询（支持过滤、分页、排序）
//! - `SearchSalesOrdersQuery` - 全文搜索查询
//! - `GetQuotationByIdQuery` - 按ID查询报价单
//! - `GetQuotationByNumberQuery` - 按编号查询报价单
//! - `ListQuotationsQuery` - 报价单列表查询

mod get_sales_order;
mod list_sales_orders;
mod search_sales_orders;
mod quotation_queries;

pub use get_sales_order::*;
pub use list_sales_orders::*;
pub use search_sales_orders::*;
pub use quotation_queries::*;
