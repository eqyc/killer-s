//! 定价条件值对象
//!
//! 封装销售订单的定价条件、折扣、税费等信息。

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;

use super::Money;

/// 条件类别
///
/// 区分不同类型的定价条件
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConditionCategory {
    /// 价格（基本价格）
    Price,
    /// 折扣（减少金额）
    Discount,
    /// 附加费（增加金额）
    Surcharge,
    /// 税费
    Tax,
    /// 运费
    Freight,
}

impl Default for ConditionCategory {
    fn default() -> Self {
        Self::Price
    }
}

impl fmt::Display for ConditionCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Price => write!(f, "价格"),
            Self::Discount => write!(f, "折扣"),
            Self::Surcharge => write!(f, "附加费"),
            Self::Tax => write!(f, "税费"),
            Self::Freight => write!(f, "运费"),
        }
    }
}

/// 计算类型
///
/// 定价条件的计算方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CalculationType {
    /// 固定金额
    Amount,
    /// 百分比
    Percentage,
    /// 按数量
    PerUnit,
}

impl Default for CalculationType {
    fn default() -> Self {
        Self::Amount
    }
}

/// 定价条件
///
/// 表示销售订单中的一个定价条件，如基本价格、折扣、税费等。
/// 遵循 SAP 定价过程的设计思想。
///
/// # 示例
/// ```
/// use sales_service::domain::value_objects::{PricingCondition, ConditionCategory, Money};
/// use rust_decimal_macros::dec;
///
/// // 基本价格
/// let price = PricingCondition::new_amount(
///     10,
///     "PR00",
///     "基本价格",
///     ConditionCategory::Price,
///     Money::new(dec!(100.00), "CNY"),
/// );
///
/// // 10% 折扣
/// let discount = PricingCondition::new_percentage(
///     20,
///     "K004",
///     "客户折扣",
///     ConditionCategory::Discount,
///     dec!(10.0),
///     Money::new(dec!(10.00), "CNY"),
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PricingCondition {
    /// 步骤号（决定计算顺序）
    step_number: i32,
    /// 条件类型代码（如 PR00, K004, MWST）
    condition_type: String,
    /// 条件类型描述
    condition_type_description: String,
    /// 条件类别
    category: ConditionCategory,
    /// 计算类型
    calculation_type: CalculationType,
    /// 比率（用于百分比计算）
    rate: Option<Decimal>,
    /// 条件金额
    amount: Money,
    /// 是否为统计性条件（不参与合计）
    is_statistical: bool,
    /// 是否为手工输入
    is_manual: bool,
    /// 定价单位
    pricing_unit: Option<String>,
    /// 条件基数（计算基础）
    condition_basis: Option<String>,
}

impl PricingCondition {
    /// 创建固定金额条件
    ///
    /// # 参数
    /// * `step_number` - 步骤号
    /// * `condition_type` - 条件类型代码
    /// * `description` - 条件描述
    /// * `category` - 条件类别
    /// * `amount` - 金额
    pub fn new_amount(
        step_number: i32,
        condition_type: impl Into<String>,
        description: impl Into<String>,
        category: ConditionCategory,
        amount: Money,
    ) -> Self {
        Self {
            step_number,
            condition_type: condition_type.into(),
            condition_type_description: description.into(),
            category,
            calculation_type: CalculationType::Amount,
            rate: None,
            amount,
            is_statistical: false,
            is_manual: false,
            pricing_unit: None,
            condition_basis: None,
        }
    }

    /// 创建百分比条件
    ///
    /// # 参数
    /// * `step_number` - 步骤号
    /// * `condition_type` - 条件类型代码
    /// * `description` - 条件描述
    /// * `category` - 条件类别
    /// * `rate` - 百分比率
    /// * `calculated_amount` - 计算后的金额
    pub fn new_percentage(
        step_number: i32,
        condition_type: impl Into<String>,
        description: impl Into<String>,
        category: ConditionCategory,
        rate: Decimal,
        calculated_amount: Money,
    ) -> Self {
        Self {
            step_number,
            condition_type: condition_type.into(),
            condition_type_description: description.into(),
            category,
            calculation_type: CalculationType::Percentage,
            rate: Some(rate),
            amount: calculated_amount,
            is_statistical: false,
            is_manual: false,
            pricing_unit: None,
            condition_basis: None,
        }
    }

    /// 创建按单位条件
    ///
    /// # 参数
    /// * `step_number` - 步骤号
    /// * `condition_type` - 条件类型代码
    /// * `description` - 条件描述
    /// * `category` - 条件类别
    /// * `rate` - 单位价格
    /// * `pricing_unit` - 定价单位
    /// * `calculated_amount` - 计算后的金额
    pub fn new_per_unit(
        step_number: i32,
        condition_type: impl Into<String>,
        description: impl Into<String>,
        category: ConditionCategory,
        rate: Decimal,
        pricing_unit: impl Into<String>,
        calculated_amount: Money,
    ) -> Self {
        Self {
            step_number,
            condition_type: condition_type.into(),
            condition_type_description: description.into(),
            category,
            calculation_type: CalculationType::PerUnit,
            rate: Some(rate),
            amount: calculated_amount,
            is_statistical: false,
            is_manual: false,
            pricing_unit: Some(pricing_unit.into()),
            condition_basis: None,
        }
    }

    // ========== 访问器 ==========

    /// 获取步骤号
    pub fn step_number(&self) -> i32 {
        self.step_number
    }

    /// 获取条件类型代码
    pub fn condition_type(&self) -> &str {
        &self.condition_type
    }

    /// 获取条件类型描述
    pub fn condition_type_description(&self) -> &str {
        &self.condition_type_description
    }

    /// 获取条件类别
    pub fn category(&self) -> ConditionCategory {
        self.category
    }

    /// 获取计算类型
    pub fn calculation_type(&self) -> CalculationType {
        self.calculation_type
    }

    /// 获取比率
    pub fn rate(&self) -> Option<Decimal> {
        self.rate
    }

    /// 获取金额
    pub fn amount(&self) -> &Money {
        &self.amount
    }

    /// 是否为统计性条件
    pub fn is_statistical(&self) -> bool {
        self.is_statistical
    }

    /// 是否为手工输入
    pub fn is_manual(&self) -> bool {
        self.is_manual
    }

    /// 获取定价单位
    pub fn pricing_unit(&self) -> Option<&str> {
        self.pricing_unit.as_deref()
    }

    /// 获取条件基数
    pub fn condition_basis(&self) -> Option<&str> {
        self.condition_basis.as_deref()
    }

    // ========== 构建器方法 ==========

    /// 设置为统计性条件
    pub fn as_statistical(mut self) -> Self {
        self.is_statistical = true;
        self
    }

    /// 设置为手工输入
    pub fn as_manual(mut self) -> Self {
        self.is_manual = true;
        self
    }

    /// 设置条件基数
    pub fn with_basis(mut self, basis: impl Into<String>) -> Self {
        self.condition_basis = Some(basis.into());
        self
    }

    /// 判断是否影响净值（非统计性）
    pub fn affects_net_value(&self) -> bool {
        !self.is_statistical
    }

    /// 获取带符号的金额（折扣为负）
    pub fn signed_amount(&self) -> Money {
        match self.category {
            ConditionCategory::Discount => self.amount.negate(),
            _ => self.amount.clone(),
        }
    }
}

/// 定价汇总
///
/// 汇总订单或行项目的所有定价信息
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PricingSummary {
    /// 净值（扣除折扣后）
    pub net_value: Money,
    /// 毛值（原价）
    pub gross_value: Money,
    /// 税额
    pub tax_amount: Money,
    /// 运费
    pub freight_amount: Money,
    /// 折扣总额
    pub discount_amount: Money,
    /// 附加费总额
    pub surcharge_amount: Money,
    /// 所有定价条件
    pub conditions: Vec<PricingCondition>,
}

impl PricingSummary {
    /// 创建空的定价汇总
    pub fn new(currency_code: &str) -> Self {
        Self {
            net_value: Money::zero(currency_code),
            gross_value: Money::zero(currency_code),
            tax_amount: Money::zero(currency_code),
            freight_amount: Money::zero(currency_code),
            discount_amount: Money::zero(currency_code),
            surcharge_amount: Money::zero(currency_code),
            conditions: vec![],
        }
    }

    /// 添加定价条件
    pub fn add_condition(&mut self, condition: PricingCondition) {
        self.conditions.push(condition);
    }

    /// 获取总金额（净值 + 税额）
    pub fn total_amount(&self) -> Money {
        self.net_value.add(&self.tax_amount).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new_amount_condition() {
        let condition = PricingCondition::new_amount(
            10,
            "PR00",
            "基本价格",
            ConditionCategory::Price,
            Money::new(dec!(100.00), "CNY"),
        );
        assert_eq!(condition.step_number(), 10);
        assert_eq!(condition.condition_type(), "PR00");
        assert_eq!(condition.category(), ConditionCategory::Price);
        assert_eq!(condition.calculation_type(), CalculationType::Amount);
    }

    #[test]
    fn test_new_percentage_condition() {
        let condition = PricingCondition::new_percentage(
            20,
            "K004",
            "客户折扣",
            ConditionCategory::Discount,
            dec!(10.0),
            Money::new(dec!(10.00), "CNY"),
        );
        assert_eq!(condition.rate(), Some(dec!(10.0)));
        assert_eq!(condition.calculation_type(), CalculationType::Percentage);
    }

    #[test]
    fn test_signed_amount_discount() {
        let condition = PricingCondition::new_amount(
            20,
            "K007",
            "折扣",
            ConditionCategory::Discount,
            Money::new(dec!(10.00), "CNY"),
        );
        let signed = condition.signed_amount();
        assert!(signed.is_negative());
    }

    #[test]
    fn test_statistical_condition() {
        let condition = PricingCondition::new_amount(
            30,
            "VPRS",
            "成本",
            ConditionCategory::Price,
            Money::new(dec!(50.00), "CNY"),
        )
        .as_statistical();

        assert!(condition.is_statistical());
        assert!(!condition.affects_net_value());
    }

    #[test]
    fn test_pricing_summary() {
        let mut summary = PricingSummary::new("CNY");
        summary.add_condition(PricingCondition::new_amount(
            10,
            "PR00",
            "基本价格",
            ConditionCategory::Price,
            Money::new(dec!(100.00), "CNY"),
        ));
        assert_eq!(summary.conditions.len(), 1);
    }
}
