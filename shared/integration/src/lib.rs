use anyhow::{Context, Result};
use reqwest::{Client, Method, RequestBuilder};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::time::Duration;
use tracing::warn;

pub mod payment;

#[derive(Clone)]
pub struct IntegrationConfig {
    pub base_url: String,
    pub api_key: String,
    pub timeout_seconds: u64,
    pub max_retries: usize,
}

pub struct IntegrationClient {
    client: Client,
    config: IntegrationConfig,
}

impl IntegrationClient {
    pub fn new(config: IntegrationConfig) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .no_proxy() // 关键：禁用代理以支持本地集成测试
            .build()?;
        Ok(Self { client, config })
    }

    pub async fn call<T: Serialize, R: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&T>,
        idempotency_key: Option<&str>,
    ) -> Result<R> {
        let url = format!(
            "{}/{}",
            self.config.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        );
        let mut req = self.client.request(method, &url);

        if let Some(key) = idempotency_key {
            req = req.header("X-Idempotency-Key", key);
        }

        // 添加签名 (Mock)
        req = self.sign_request(req);

        if let Some(b) = body {
            req = req.json(b);
        }

        // 执行请求并重试
        // 这里的重试逻辑比较简单，实际可以使用 tower::retry
        let mut attempts = 0;
        loop {
            // 需要 clone request，因为 send 会消耗它。reqwest request 可以 try_clone
            let req_clone = req.try_clone().context("Failed to clone request")?;

            match req_clone.send().await {
                Ok(resp) => {
                    if resp.status().is_success() {
                        let data = resp.json().await?;
                        return Ok(data);
                    } else if resp.status().is_server_error() && attempts < self.config.max_retries
                    {
                        warn!("Server error {}, retrying...", resp.status());
                    } else {
                        // Client error or max retries reached
                        anyhow::bail!("Request failed: {}", resp.status());
                    }
                }
                Err(e) => {
                    if attempts >= self.config.max_retries {
                        return Err(e.into());
                    }
                    warn!("Network error: {}, retrying...", e);
                }
            }

            attempts += 1;
            tokio::time::sleep(Duration::from_millis(100 * (1 << attempts))).await; // Exponential backoff
        }
    }

    fn sign_request(&self, req: RequestBuilder) -> RequestBuilder {
        // 简单模拟：添加 Authorization header
        req.header("Authorization", format!("Bearer {}", self.config.api_key))
    }
}

// --- Mock External Service ---

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, routing::post};
    use std::sync::{Arc, Mutex};
    use testing_utils::TestServer;

    #[tokio::test]
    async fn test_integration_retry() {
        let counter = Arc::new(Mutex::new(0));
        let counter_clone = counter.clone();

        let app = Router::new().route(
            "/test",
            post(move || async move {
                let mut c = counter_clone.lock().unwrap();
                *c += 1;
                if *c < 3 {
                    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json("Fail"))
                } else {
                    (axum::http::StatusCode::OK, Json("Success"))
                }
            }),
        );

        let server = TestServer::new(app).await.unwrap();

        let config = IntegrationConfig {
            base_url: server.url(""),
            api_key: "secret".to_string(),
            timeout_seconds: 5, // 增加超时时间以容纳重试
            max_retries: 3,
        };

        let client = IntegrationClient::new(config).unwrap();

        // 即使前两次失败，最终应该成功
        let resp: String = client
            .call(Method::POST, "test", None::<&()>, Some("key-1"))
            .await
            .unwrap();

        assert_eq!(resp, "Success");
        assert_eq!(*counter.lock().unwrap(), 3);
    }
}
