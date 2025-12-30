//! 联系方式值对象
//!
//! 表示业务伙伴的联系信息，包括电话、手机、传真、邮箱、网站等。
//! 提供基本的格式验证。

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;
use validator::Validate;

/// 联系方式类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContactType {
    /// 固定电话
    Phone,
    /// 移动电话
    Mobile,
    /// 传真
    Fax,
    /// 电子邮件
    Email,
    /// 网站
    Website,
}

/// 联系方式值对象
///
/// 不可变值对象，包含联系方式的完整信息。
/// 支持标记主要联系方式和添加描述。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct ContactInfo {
    /// 联系方式唯一标识符
    id: Uuid,
    /// 联系方式类型
    contact_type: ContactType,
    /// 联系方式值（电话号码、邮箱地址等）
    #[validate(length(min = 1, message = "联系方式值不能为空"))]
    value: String,
    /// 是否为主要联系方式
    is_primary: bool,
    /// 描述/备注
    description: Option<String>,
}

/// 联系方式验证错误
#[derive(Error, Debug)]
pub enum ContactInfoError {
    #[error("联系方式值不能为空")]
    EmptyValue,
    #[error("无效的邮箱格式: {0}")]
    InvalidEmail(String),
    #[error("无效的电话格式: {0}")]
    InvalidPhone(String),
}

impl ContactInfo {
    /// 创建新的联系方式
    ///
    /// # 参数
    /// * `contact_type` - 联系方式类型
    /// * `value` - 联系方式值（电话号码、邮箱等）
    ///
    /// # 验证规则
    /// - 邮箱必须包含 `@` 和 `.`
    /// - 电话号码只能包含数字、`+`、`-`、空格和括号
    pub fn new(
        contact_type: ContactType,
        value: impl Into<String>,
    ) -> Result<Self, ContactInfoError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ContactInfoError::EmptyValue);
        }

        // 根据类型进行基本验证
        match contact_type {
            ContactType::Email => {
                if !value.contains('@') || !value.contains('.') {
                    return Err(ContactInfoError::InvalidEmail(value));
                }
            }
            ContactType::Phone | ContactType::Mobile | ContactType::Fax => {
                // 移除常见分隔符后检查是否为有效电话号码
                let cleaned: String = value
                    .chars()
                    .filter(|c| !c.is_whitespace() && *c != '-' && *c != '(' && *c != ')')
                    .collect();
                if cleaned.is_empty()
                    || !cleaned.chars().all(|c| c.is_numeric() || c == '+')
                {
                    return Err(ContactInfoError::InvalidPhone(value));
                }
            }
            ContactType::Website => {
                // 网站URL的基本验证（允许不带协议前缀）
            }
        }

        Ok(Self {
            id: Uuid::new_v4(),
            contact_type,
            value,
            is_primary: false,
            description: None,
        })
    }

    /// 创建固定电话联系方式
    pub fn phone(value: impl Into<String>) -> Result<Self, ContactInfoError> {
        Self::new(ContactType::Phone, value)
    }

    /// 创建移动电话联系方式
    pub fn mobile(value: impl Into<String>) -> Result<Self, ContactInfoError> {
        Self::new(ContactType::Mobile, value)
    }

    /// 创建电子邮件联系方式
    pub fn email(value: impl Into<String>) -> Result<Self, ContactInfoError> {
        Self::new(ContactType::Email, value)
    }

    /// 创建网站联系方式
    pub fn website(value: impl Into<String>) -> Result<Self, ContactInfoError> {
        Self::new(ContactType::Website, value)
    }

    // ========== 访问器方法 ==========

    /// 获取联系方式ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// 获取联系方式类型
    pub fn contact_type(&self) -> ContactType {
        self.contact_type
    }

    /// 获取联系方式值
    pub fn value(&self) -> &str {
        &self.value
    }

    /// 是否为主要联系方式
    pub fn is_primary(&self) -> bool {
        self.is_primary
    }

    /// 获取描述
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    // ========== 构建器方法 ==========

    /// 设置是否为主要联系方式
    pub fn with_primary(mut self, is_primary: bool) -> Self {
        self.is_primary = is_primary;
        self
    }

    /// 设置描述
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_email() {
        let contact = ContactInfo::email("test@example.com").unwrap();
        assert_eq!(contact.contact_type(), ContactType::Email);
        assert_eq!(contact.value(), "test@example.com");
    }

    #[test]
    fn test_invalid_email() {
        let result = ContactInfo::email("invalid-email");
        assert!(matches!(result, Err(ContactInfoError::InvalidEmail(_))));
    }

    #[test]
    fn test_create_phone() {
        let contact = ContactInfo::phone("+1-555-123-4567").unwrap();
        assert_eq!(contact.contact_type(), ContactType::Phone);
    }

    #[test]
    fn test_primary_contact() {
        let contact = ContactInfo::email("primary@example.com")
            .unwrap()
            .with_primary(true);
        assert!(contact.is_primary());
    }
}
