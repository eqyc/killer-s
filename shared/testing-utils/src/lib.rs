use anyhow::Result;
use axum::Router;
use reqwest::{Client, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::net::SocketAddr;
use tokio::net::TcpListener;

pub struct TestServer {
    addr: SocketAddr,
    client: Client,
}

impl TestServer {
    /// 启动一个新的测试服务器
    pub async fn new(app: Router) -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;

        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        Ok(Self {
            addr,
            client: Client::builder().no_proxy().build()?,
        })
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let resp = self.client.get(self.url(path)).send().await?;
        resp.error_for_status_ref()?;
        let json = resp.json().await?;
        Ok(json)
    }

    pub async fn post<T: Serialize, R: DeserializeOwned>(&self, path: &str, body: &T) -> Result<R> {
        let resp = self.client.post(self.url(path)).json(body).send().await?;
        resp.error_for_status_ref()?;
        let json = resp.json().await?;
        Ok(json)
    }

    pub async fn assert_status(&self, path: &str, expected: StatusCode) -> Result<()> {
        let resp = self.client.get(self.url(path)).send().await?;
        if resp.status() != expected {
            anyhow::bail!("Expected status {}, got {}", expected, resp.status());
        }
        Ok(())
    }
}

pub fn assert_json_eq<T: Serialize>(actual: &T, expected: serde_json::Value) {
    let actual_json = serde_json::to_value(actual).unwrap();
    assert_eq!(actual_json, expected);
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json,
        routing::{get, post},
    };

    #[tokio::test]
    async fn test_server_interaction() {
        let app = Router::new()
            .route("/hello", get(|| async { Json("world") }))
            .route(
                "/echo",
                post(|Json(body): Json<String>| async move { Json(body) }),
            );

        let server = TestServer::new(app).await.unwrap();

        // Test GET
        let resp: String = server.get("/hello").await.unwrap();
        assert_eq!(resp, "world");

        // Test POST
        let echo: String = server.post("/echo", &"ping".to_string()).await.unwrap();
        assert_eq!(echo, "ping");
    }
}
