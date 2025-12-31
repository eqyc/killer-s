//! CQRS 命令模块
//!
//! 本模块包含所有修改销售订单状态的命令。
//! 遵循 CQRS 模式，命令负责写操作，与查询分离。
//!
//! # 命令列表
//! - `CreateSalesOrderCommand` - 创建销售订单
//! - `SubmitSalesOrderCommand` - 提交订单审批
//! - `ApproveSalesOrderCommand` - 审批通过订单
//! - `RejectSalesOrderCommand` - 拒绝订单
//! - `CancelSalesOrderCommand` - 取消订单
//! - `AddItemCommand` - 添加行项目
//! - `UpdateItemQuantityCommand` - 更新行项目数量
//! - `RemoveItemCommand` - 移除行项目
//! - `RejectItemCommand` - 拒绝行项目
//! - `SetPartnerCommand` - 设置合作伙伴
//! - `ReleaseCreditBlockCommand` - 放行信用冻结
//! - `UpdateSalesOrderCommand` - 更新销售订单
//! - `CheckCreditCommand` - 执行信用检查
//! - `RecalculatePricingCommand` - 重新计算定价
//! - `CreateQuotationCommand` - 创建报价单
//! - `ConvertQuotationToOrderCommand` - 转换报价单为订单
//! - `UpdateQuotationCommand` - 更新报价单

mod create_sales_order;
mod submit_sales_order;
mod approve_sales_order;
mod reject_sales_order;
mod cancel_sales_order;
mod add_item;
mod update_item;
mod remove_item;
mod reject_item;
mod set_partner;
mod release_credit_block;
mod update_sales_order;
mod check_credit;
mod recalculate_pricing;
mod create_quotation;
mod convert_quotation;
mod update_quotation;

pub use create_sales_order::*;
pub use submit_sales_order::*;
pub use approve_sales_order::*;
pub use reject_sales_order::*;
pub use cancel_sales_order::*;
pub use add_item::*;
pub use update_item::*;
pub use remove_item::*;
pub use reject_item::*;
pub use set_partner::*;
pub use release_credit_block::*;
pub use update_sales_order::*;
pub use check_credit::*;
pub use recalculate_pricing::*;
pub use create_quotation::*;
pub use convert_quotation::*;
pub use update_quotation::*;
