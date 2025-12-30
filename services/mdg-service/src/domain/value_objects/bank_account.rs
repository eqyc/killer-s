//! 银行账户值对象
//!
//! 表示业务伙伴的银行账户信息，支持国际银行账户标准（IBAN、SWIFT/BIC）。
//! 提供账户有效期管理和默认账户标记。

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// 银行账户值对象
///
/// 不可变值对象，包含完整的银行账户信息。
/// 使用构建器模式进行创建和配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankAccount {
    /// 银行账户唯一标识符
    id: Uuid,
    /// 银行代码（SWIFT/BIC）
    bank_code: String,
    /// 银行名称
    bank_name: String,
    /// 银行账号
    account_number: String,
    /// 国际银行账号（IBAN）
    iban: Option<String>,
    /// 货币代码（ISO 4217）
    currency_code: String,
    /// 账户持有人姓名
    account_holder: String,
    /// 是否为默认账户
    is_default: bool,
    /// 生效开始日期
    valid_from: Option<NaiveDateTime>,
    /// 生效结束日期
    valid_to: Option<NaiveDateTime>,
}

/// 银行账户验证错误
#[derive(Error, Debug)]
pub enum BankAccountError {
    #[error("银行代码不能为空")]
    EmptyBankCode,
    #[error("银行账号不能为空")]
    EmptyAccountNumber,
    #[error("账户持有人不能为空")]
    EmptyAccountHolder,
    #[error("无效的货币代码：必须是3个字符（ISO 4217）")]
    InvalidCurrencyCode,
    #[error("无效的IBAN格式")]
    InvalidIban,
    #[error("无效的有效期：开始日期晚于结束日期")]
    InvalidValidityPeriod,
}

impl BankAccount {
    /// 创建新的银行账户
    ///
    /// # 参数
    /// * `bank_code` - 银行代码（SWIFT/BIC）
    /// * `bank_name` - 银行名称
    /// * `account_number` - 银行账号
    /// * `currency_code` - ISO 4217 货币代码（如 CNY、USD、EUR）
    /// * `account_holder` - 账户持有人姓名
    ///
    /// # 返回
    /// 成功返回 `BankAccount`，失败返回 `BankAccountError`
    pub fn new(
        bank_code: impl Into<String>,
        bank_name: impl Into<String>,
        account_number: impl Into<String>,
        currency_code: impl Into<String>,
        account_holder: impl Into<String>,
    ) -> Result<Self, BankAccountError> {
        let bank_code = bank_code.into();
        let account_number = account_number.into();
        let currency_code = currency_code.into();
        let account_holder = account_holder.into();

        // 验证必填字段
        if bank_code.trim().is_empty() {
            return Err(BankAccountError::EmptyBankCode);
        }
        if account_number.trim().is_empty() {
            return Err(BankAccountError::EmptyAccountNumber);
        }
        if account_holder.trim().is_empty() {
            return Err(BankAccountError::EmptyAccountHolder);
        }
        // ISO 4217 货币代码必须是3个字符
        if currency_code.len() != 3 {
            return Err(BankAccountError::InvalidCurrencyCode);
        }

        Ok(Self {
            id: Uuid::new_v4(),
            bank_code,
            bank_name: bank_name.into(),
            account_number,
            iban: None,
            currency_code: currency_code.to_uppercase(),
            account_holder,
            is_default: false,
            valid_from: None,
            valid_to: None,
        })
    }

    // ========== 访问器方法 ==========

    /// 获取银行账户ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// 获取银行代码（SWIFT/BIC）
    pub fn bank_code(&self) -> &str {
        &self.bank_code
    }

    /// 获取银行名称
    pub fn bank_name(&self) -> &str {
        &self.bank_name
    }

    /// 获取银行账号
    pub fn account_number(&self) -> &str {
        &self.account_number
    }

    /// 获取IBAN（如果有）
    pub fn iban(&self) -> Option<&str> {
        self.iban.as_deref()
    }

    /// 获取货币代码
    pub fn currency_code(&self) -> &str {
        &self.currency_code
    }

    /// 获取账户持有人
    pub fn account_holder(&self) -> &str {
        &self.account_holder
    }

    /// 是否为默认账户
    pub fn is_default(&self) -> bool {
        self.is_default
    }

    /// 获取生效开始日期
    pub fn valid_from(&self) -> Option<NaiveDateTime> {
        self.valid_from
    }

    /// 获取生效结束日期
    pub fn valid_to(&self) -> Option<NaiveDateTime> {
        self.valid_to
    }

    // ========== 构建器方法 ==========

    /// 设置IBAN
    ///
    /// # 验证规则
    /// IBAN 必须是15-34个字母数字字符
    pub fn with_iban(mut self, iban: impl Into<String>) -> Result<Self, BankAccountError> {
        let iban = iban.into();
        // IBAN 基本验证：应为字母数字，长度在15-34之间
        let cleaned: String = iban.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.len() < 15 || cleaned.len() > 34 {
            return Err(BankAccountError::InvalidIban);
        }
        if !cleaned.chars().all(|c| c.is_alphanumeric()) {
            return Err(BankAccountError::InvalidIban);
        }
        self.iban = Some(cleaned.to_uppercase());
        Ok(self)
    }

    /// 设置是否为默认账户
    pub fn with_default(mut self, is_default: bool) -> Self {
        self.is_default = is_default;
        self
    }

    /// 设置有效期
    ///
    /// # 参数
    /// * `valid_from` - 生效开始日期
    /// * `valid_to` - 生效结束日期
    ///
    /// # 错误
    /// 如果开始日期晚于结束日期，返回 `InvalidValidityPeriod` 错误
    pub fn with_validity(
        mut self,
        valid_from: Option<NaiveDateTime>,
        valid_to: Option<NaiveDateTime>,
    ) -> Result<Self, BankAccountError> {
        if let (Some(from), Some(to)) = (valid_from, valid_to) {
            if from > to {
                return Err(BankAccountError::InvalidValidityPeriod);
            }
        }
        self.valid_from = valid_from;
        self.valid_to = valid_to;
        Ok(self)
    }

    /// 检查银行账户在指定日期是否有效
    ///
    /// # 参数
    /// * `date` - 要检查的日期
    ///
    /// # 返回
    /// 如果账户在该日期有效返回 `true`
    pub fn is_valid_at(&self, date: NaiveDateTime) -> bool {
        let after_start = self.valid_from.map_or(true, |from| date >= from);
        let before_end = self.valid_to.map_or(true, |to| date <= to);
        after_start && before_end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_bank_account() {
        let account = BankAccount::new(
            "DEUTDEFF",
            "Deutsche Bank",
            "1234567890",
            "EUR",
            "John Doe",
        )
        .unwrap();

        assert_eq!(account.bank_code(), "DEUTDEFF");
        assert_eq!(account.currency_code(), "EUR");
    }

    #[test]
    fn test_with_iban() {
        let account = BankAccount::new(
            "DEUTDEFF",
            "Deutsche Bank",
            "1234567890",
            "EUR",
            "John Doe",
        )
        .unwrap()
        .with_iban("DE89370400440532013000")
        .unwrap();

        assert_eq!(account.iban(), Some("DE89370400440532013000"));
    }

    #[test]
    fn test_invalid_currency_code() {
        let result = BankAccount::new("SWIFT", "Bank", "123", "EURO", "Holder");
        assert!(matches!(result, Err(BankAccountError::InvalidCurrencyCode)));
    }
}
