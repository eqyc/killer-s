use anyhow::Result;
use axum::{Router, routing::get};
use prometheus::{Encoder, TextEncoder};
use std::sync::{Arc, Mutex};
use tracing_subscriber::{EnvFilter, Registry, layer::SubscriberExt, util::SubscriberInitExt};

// 简单的单例注册表管理
lazy_static::lazy_static! {
    static ref REGISTRY: Arc<Mutex<prometheus::Registry>> = Arc::new(Mutex::new(prometheus::Registry::new()));
}

pub fn init(service_name: &str) -> Result<Router> {
    // 1. Logs & Tracing
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let formatting_layer = tracing_subscriber::fmt::layer().json().flatten_event(true);

    // OTLP Tracing (Placeholder for future enablement)
    let _has_otlp = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").is_ok();

    Registry::default()
        .with(env_filter)
        .with(formatting_layer)
        .try_init()?;

    tracing::info!("Observability initialized for: {}", service_name);

    // 2. Metrics
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/metrics", get(metrics_handler));

    Ok(app)
}

async fn health_check() -> &'static str {
    "OK"
}

async fn metrics_handler() -> String {
    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = vec![];
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    // 注意：init 全局只能调用一次，单元测试可能会冲突。
    // 我们在这里主要测试 handler 逻辑

    #[tokio::test]
    async fn test_health_check() {
        let app = Router::new().route("/health", get(health_check));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&body[..], b"OK");
    }

    #[tokio::test]
    async fn test_metrics_handler() {
        // 注册一个测试 Counter
        let counter = prometheus::IntCounter::new("test_counter", "desc").unwrap();
        prometheus::register(Box::new(counter.clone())).unwrap();
        counter.inc();

        let app = Router::new().route("/metrics", get(metrics_handler));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = String::from_utf8(
            axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();

        assert!(body.contains("test_counter 1"));
    }
}
