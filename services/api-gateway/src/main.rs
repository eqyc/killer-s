use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::any,
};
use axum_extra::headers::{Authorization, HeaderMapExt, authorization::Bearer};
use std::{net::SocketAddr, sync::Arc};
use tower::ServiceBuilder;
use tower_governor::{
    GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};
use tower_http::{
    cors::{Any, CorsLayer},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};
use tracing::{info, warn};

use auth::{Claims, TokenManager};

#[derive(Clone)]
struct AppState {
    token_manager: Arc<TokenManager>,
    #[allow(dead_code)]
    http_client: reqwest::Client,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 初始化 Observability (包含 Logs, Metrics, /health)
    let obs_router = observability::init("api-gateway")?;

    let state = AppState {
        token_manager: Arc::new(TokenManager::new("secret-key-123")),
        http_client: reqwest::Client::new(),
    };

    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(5)
            .burst_size(10)
            .key_extractor(SmartIpKeyExtractor)
            .finish()
            .unwrap(),
    );

    let api_routes = Router::new()
        .route("/api/*path", any(proxy_handler))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
                        .allow_headers(Any),
                )
                .layer(SetResponseHeaderLayer::overriding(
                    header::STRICT_TRANSPORT_SECURITY,
                    HeaderValue::from_static("max-age=31536000; includeSubDomains"),
                ))
                .layer(GovernorLayer {
                    config: governor_conf,
                })
                .layer(middleware::from_fn(tenant_middleware))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .with_state(state);

    let app = Router::new().merge(obs_router).merge(api_routes);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!("API Gateway listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

// ... (后续的 middleware 和 handler 保持不变，只需移除手写的 health_check)

async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if req.uri().path() == "/health" || req.uri().path() == "/metrics" {
        return Ok(next.run(req).await);
    }

    let token = req
        .headers()
        .typed_get::<Authorization<Bearer>>()
        .ok_or(StatusCode::UNAUTHORIZED)?
        .token()
        .to_string();

    match state.token_manager.verify_token(&token) {
        Ok(claims) => {
            req.extensions_mut().insert(claims);
            Ok(next.run(req).await)
        }
        Err(_) => {
            warn!("Invalid token");
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

async fn tenant_middleware(mut req: Request, next: Next) -> Result<Response, StatusCode> {
    // 允许监控端点无租户头
    if req.uri().path() == "/health" || req.uri().path() == "/metrics" {
        return Ok(next.run(req).await);
    }

    let tenant_id = req
        .headers()
        .get("X-Tenant-ID")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    if let Some(tid) = tenant_id {
        req.extensions_mut().insert(TenantId(tid));
        Ok(next.run(req).await)
    } else {
        warn!("Missing X-Tenant-ID header");
        Err(StatusCode::BAD_REQUEST)
    }
}

#[derive(Clone, Debug)]
struct TenantId(#[allow(dead_code)] String);

async fn proxy_handler(State(_state): State<AppState>, req: Request) -> impl IntoResponse {
    let claims = req.extensions().get::<Claims>();
    let tenant = req.extensions().get::<TenantId>();
    info!(
        "Proxying request for User: {:?}, Tenant: {:?}",
        claims.map(|c| &c.sub),
        tenant
    );
    (StatusCode::OK, "Request Proxied")
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth::TokenManager;
    use axum::body::Body;
    use axum::extract::ConnectInfo;
    use axum::http::{Request, StatusCode};
    use axum::routing::get;
    use chrono::Duration;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use tower::ServiceExt;

    // 辅助函数：创建测试 App
    fn test_app() -> Router {
        let state = AppState {
            token_manager: Arc::new(TokenManager::new("secret-key-123")),
            http_client: reqwest::Client::new(),
        };

        let governor_conf = Arc::new(
            GovernorConfigBuilder::default()
                .per_second(2)
                .burst_size(2)
                .key_extractor(SmartIpKeyExtractor)
                .finish()
                .unwrap(),
        );

        // 手动添加 /health 路由以模拟生产环境的 merge(obs_router)
        Router::new()
            .route("/health", get(|| async { "OK" }))
            .route("/api/test", get(proxy_handler))
            .layer(
                ServiceBuilder::new()
                    .layer(TraceLayer::new_for_http())
                    .layer(GovernorLayer {
                        config: governor_conf,
                    })
                    .layer(middleware::from_fn(tenant_middleware))
                    .layer(middleware::from_fn_with_state(
                        state.clone(),
                        auth_middleware,
                    )),
            )
            .with_state(state)
    }

    fn mock_req(uri: &str) -> Request<Body> {
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8080);
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut().insert(ConnectInfo(addr));
        req
    }

    #[tokio::test]
    async fn test_auth_success() {
        let app = test_app();
        let tm = TokenManager::new("secret-key-123");
        let token = tm.sign_token("user-1", Duration::minutes(10)).unwrap();

        let mut req = mock_req("/api/test");
        req.headers_mut().insert(
            "Authorization",
            format!("Bearer {}", token).parse().unwrap(),
        );
        req.headers_mut()
            .insert("X-Tenant-ID", "tenant-1".parse().unwrap());

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_auth_fail_missing_token() {
        let app = test_app();
        let mut req = mock_req("/api/test");
        req.headers_mut()
            .insert("X-Tenant-ID", "tenant-1".parse().unwrap());

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_auth_fail_invalid_token() {
        let app = test_app();
        let mut req = mock_req("/api/test");
        req.headers_mut()
            .insert("Authorization", "Bearer invalid-token".parse().unwrap());
        req.headers_mut()
            .insert("X-Tenant-ID", "tenant-1".parse().unwrap());

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_missing_tenant_id() {
        let app = test_app();
        let tm = TokenManager::new("secret-key-123");
        let token = tm.sign_token("user-1", Duration::minutes(10)).unwrap();

        let mut req = mock_req("/api/test");
        req.headers_mut().insert(
            "Authorization",
            format!("Bearer {}", token).parse().unwrap(),
        );

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_health_check_bypass_auth() {
        let app = test_app();
        let req = mock_req("/health");
        // health check 不应该需要 token 或 tenant id
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
