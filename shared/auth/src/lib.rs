use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod jwks;
pub mod opa;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Token creation failed")]
    TokenCreationError(#[source] jsonwebtoken::errors::Error),
    #[error("Invalid token")]
    InvalidToken(#[source] jsonwebtoken::errors::Error),
    #[error("Expired token")]
    ExpiredToken,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, // Subject (User ID)
    pub exp: usize,  // Expiration time
    pub iat: usize,  // Issued at
    // 可以根据需要扩展 Role, Scope 等
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
}

pub struct TokenManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl TokenManager {
    pub fn new(secret: &str) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
        }
    }

    pub fn sign_token(&self, user_id: &str, duration: Duration) -> Result<String, AuthError> {
        let now = Utc::now();
        let expiration = now + duration;

        let claims = Claims {
            sub: user_id.to_owned(),
            exp: expiration.timestamp() as usize,
            iat: now.timestamp() as usize,
            roles: None,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(AuthError::TokenCreationError)
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, AuthError> {
        let validation = Validation::default();
        let token_data = decode::<Claims>(token, &self.decoding_key, &validation).map_err(|e| {
            match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::ExpiredToken,
                _ => AuthError::InvalidToken(e),
            }
        })?;

        Ok(token_data.claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_and_verify() {
        let manager = TokenManager::new("my-secret-key");
        let user_id = "user-123";

        let token = manager.sign_token(user_id, Duration::minutes(10)).unwrap();
        let claims = manager.verify_token(&token).unwrap();

        assert_eq!(claims.sub, user_id);
    }

    #[test]
    fn test_expired_token() {
        let manager = TokenManager::new("my-secret-key");
        // 创建一个已经过期的 token (负 Duration 可能会有问题，我们用极短的时间)
        // 默认 validation 可能有 60s leeway，所以我们设置 exp 为 1 小时前
        let now = Utc::now().timestamp() as usize;
        let claims = Claims {
            sub: "user-expired".to_string(),
            exp: now - 3600, // 1小时前
            iat: now - 7200,
            roles: None,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret("my-secret-key".as_bytes()),
        )
        .unwrap();

        let result = manager.verify_token(&token);
        assert!(matches!(result, Err(AuthError::ExpiredToken)));
    }

    #[test]
    fn test_forged_token() {
        let manager = TokenManager::new("my-secret-key");
        let other_manager = TokenManager::new("other-secret-key");

        let token = other_manager
            .sign_token("hacker", Duration::minutes(1))
            .unwrap();
        let result = manager.verify_token(&token);

        assert!(matches!(result, Err(AuthError::InvalidToken(_))));
    }
}
