//! 查询总账科目余额
//!
//! 本模块实现查询总账科目余额的功能。
//! 注意：这是一个简化版本，实际实现可能需要专门的余额表或汇总视图。

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use cqrs::{Query, QueryHandler};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::domain::repositories::DocumentRepository;
use crate::domain::value_objects::{AccountNumber, CompanyCode};

/// 科目余额数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GLAccountBalance {
    /// 科目编号
    pub account_number: String,
    /// 期初借方余额
    pub opening_debit: Decimal,
    /// 期初贷方余额
    pub opening_credit: Decimal,
    /// 本期借方发生额
    pub period_debit: Decimal,
    /// 本期贷方发生额
    pub period_credit: Decimal,
    /// 期末借方余额
    pub closing_debit: Decimal,
    /// 期末贷方余额
    pub closing_credit: Decimal,
    /// 货币代码
    pub currency: String,
}

impl GLAccountBalance {
    /// 计算期末余额
    pub fn calculate_closing_balance(&mut self) {
        let opening_balance = self.opening_debit - self.opening_credit;
        let period_movement = self.period_debit - self.period_credit;
        let closing_balance = opening_balance + period_movement;

        if closing_balance >= Decimal::ZERO {
            self.closing_debit = closing_balance;
            self.closing_credit = Decimal::ZERO;
        } else {
            self.closing_debit = Decimal::ZERO;
            self.closing_credit = -closing_balance;
        }
    }
}

/// 查询总账科目余额
///
/// 查询指定科目在指定期间的余额和发生额。
#[derive(Debug, Clone)]
pub struct GetGLAccountBalanceQuery {
    /// 租户标识符
    pub tenant_id: String,
    /// 公司代码
    pub company_code: String,
    /// 科目编号
    pub account_number: String,
    /// 会计年度
    pub fiscal_year: i32,
    /// 会计期间（1-12），None 表示查询年度汇总
    pub fiscal_period: Option<u8>,
}

impl Query for GetGLAccountBalanceQuery {}

/// 查询总账科目余额处理器
///
/// 注意：这是一个简化的实现示例。
/// 在实际系统中，应该：
/// 1. 使用专门的余额表/汇总表提高查询性能
/// 2. 考虑实现余额缓存机制
/// 3. 支持多货币余额
/// 4. 支持按成本中心、利润中心等维度查询余额
pub struct GetGLAccountBalanceHandler {
    /// 会计凭证仓储
    repository: Arc<dyn DocumentRepository>,
}

impl GetGLAccountBalanceHandler {
    /// 创建查询处理器实例
    pub fn new(repository: Arc<dyn DocumentRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl QueryHandler<GetGLAccountBalanceQuery, Option<GLAccountBalance>>
    for GetGLAccountBalanceHandler
{
    /// 执行查询科目余额
    ///
    /// # 返回
    /// - `Some(GLAccountBalance)` - 找到余额数据
    /// - `None` - 未找到或科目无余额
    ///
    /// # 说明
    /// 本实现为简化版本，仅返回示例数据结构。
    /// 实际实现需要：
    /// 1. 查询期初余额（从上期期末余额或年初余额）
    /// 2. 汇总本期所有凭证的借贷发生额
    /// 3. 计算期末余额
    async fn handle(
        &self,
        query: GetGLAccountBalanceQuery,
    ) -> Result<Option<GLAccountBalance>> {
        // 验证公司代码格式
        let _company_code = CompanyCode::new(&query.company_code)
            .map_err(|e| anyhow::anyhow!("公司代码格式无效: {}", e))?;

        // 验证科目编号格式
        let _account_number = AccountNumber::new(&query.account_number)
            .map_err(|e| anyhow::anyhow!("科目编号格式无效: {}", e))?;

        // TODO: 实际实现应该：
        // 1. 查询期初余额表获取期初余额
        // 2. 从凭证行项目表汇总本期借贷发生额
        // 3. 计算期末余额
        //
        // 示例 SQL 逻辑（伪代码）：
        // SELECT
        //   account_number,
        //   SUM(CASE WHEN debit_credit = 'DEBIT' THEN amount ELSE 0 END) as period_debit,
        //   SUM(CASE WHEN debit_credit = 'CREDIT' THEN amount ELSE 0 END) as period_credit
        // FROM document_line_items dli
        // JOIN accounting_documents ad ON dli.document_id = ad.id
        // WHERE ad.company_code = ? AND ad.fiscal_year = ? AND ad.fiscal_period = ?
        //   AND dli.gl_account = ? AND ad.status = 'POSTED'
        // GROUP BY account_number

        // 由于这是简化实现，返回 None 表示功能待实现
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_calculate_closing_balance_debit() {
        let mut balance = GLAccountBalance {
            account_number: "1000000001".to_string(),
            opening_debit: dec!(1000.00),
            opening_credit: dec!(0.00),
            period_debit: dec!(500.00),
            period_credit: dec!(200.00),
            closing_debit: dec!(0.00),
            closing_credit: dec!(0.00),
            currency: "CNY".to_string(),
        };

        balance.calculate_closing_balance();

        assert_eq!(balance.closing_debit, dec!(1300.00));
        assert_eq!(balance.closing_credit, dec!(0.00));
    }

    #[test]
    fn test_calculate_closing_balance_credit() {
        let mut balance = GLAccountBalance {
            account_number: "2000000001".to_string(),
            opening_debit: dec!(0.00),
            opening_credit: dec!(1000.00),
            period_debit: dec!(200.00),
            period_credit: dec!(500.00),
            closing_debit: dec!(0.00),
            closing_credit: dec!(0.00),
            currency: "CNY".to_string(),
        };

        balance.calculate_closing_balance();

        assert_eq!(balance.closing_debit, dec!(0.00));
        assert_eq!(balance.closing_credit, dec!(1300.00));
    }
}
