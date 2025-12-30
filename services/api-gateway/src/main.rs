//! API 网关服务 - API Gateway
//!
//! 企业级 API 网关，作为所有外部请求的统一入口点。
//! 提供认证、授权、限流、路由和协议转换能力。
//!
//! # 主要功能
//! - JWT 令牌认证与验证
//! - 多租户隔离（X-Tenant-ID）
//! - 请求限流（Rate Limiting）
//! - CORS 跨域支持
//! - 请求代理与路由
//! - 安全头部注入（HSTS）
//!
//! # 技术架构
//! - 基于 Axum 的高性能 HTTP 服务
//! - Tower 中间件栈
//! - JWT 令牌管理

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

/// 应用状态
///
/// 在请求处理过程中共享的全局状态。
#[derive(Clone)]
struct AppState {
    /// JWT 令牌管理器
    token_manager: Arc<TokenManager>,
    /// HTTP 客户端（用于代理请求）
    #[allow(dead_code)]
    http_client: reqwest::Client,
}

/// 服务入口点
///
/// 初始化 API 网关并启动 HTTP 服务器。
/// 配置完整的中间件栈，包括认证、限流、CORS 等。
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化可观测性（日志、指标、追踪）
    let obs_router = observability::init("api-gateway")?;

    // 创建应用状态
    let state = AppState {
        token_manager: Arc::new(TokenManager::new("secret-key-123")),
        http_client: reqwest::Client::new(),
    };

    // 配置限流器：每秒5个请求，突发10个
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(5)
            .burst_size(10)
            .key_extractor(SmartIpKeyExtractor)
            .finish()
            .unwrap(),
    );

    // 构建 API 路由和中间件栈
    let api_routes = Router::new()
        .route("/api/*path", any(proxy_handler))
        .layer(
            ServiceBuilder::new()
                // 请求追踪
                .layer(TraceLayer::new_for_http())
                // CORS 跨域配置
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
                        .allow_headers(Any),
                )
                // 安全头部：HSTS
                .layer(SetResponseHeaderLayer::overriding(
                    header::STRICT_TRANSPORT_SECURITY,
                    HeaderValue::from_static("max-age=31536000; includeSubDomains"),
                ))
                // 请求限流
                .layer(GovernorLayer {
                    config: governor_conf,
                })
                // 租户识别中间件
                .layer(middleware::from_fn(tenant_middleware))
                // JWT 认证中间件
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .with_state(state);

    // 合并可观测性路由和 API 路由
    let app = Router::new().merge(obs_router).merge(api_routes);

    // 启动服务器
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!("API 网关监听: {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// JWT 认证中间件
///
/// 验证请求中的 Bearer 令牌，提取用户声明信息。
/// 健康检查和指标端点跳过认证。
///
/// # 错误
/// - `401 Unauthorized` - 令牌缺失或无效
async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // 跳过监控端点的认证
    if req.uri().path() == "/health" || req.uri().path() == "/metrics" {
        return Ok(next.run(req).await);
    }

    // 提取 Bearer 令牌
    let token = req
        .headers()
        .typed_get::<Authorization<Bearer>>()
        .ok_or(StatusCode::UNAUTHORIZED)?
        .token()
        .to_string();

    // 验证令牌并提取声明
    match state.token_manager.verify_token(&token) {
        Ok(claims) => {
            req.extensions_mut().insert(claims);
            Ok(next.run(req).await)
        }
        Err(_) => {
            warn!("无效的令牌");
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

/// 租户识别中间件
///
/// 从请求头中提取租户标识，实现多租户隔离。
/// 健康检查和指标端点不需要租户头。
///
/// # 错误
/// - `400 Bad Request` - 缺少 X-Tenant-ID 头
async fn tenant_middleware(mut req: Request, next: Next) -> Result<Response, StatusCode> {
    // 跳过监控端点的租户检查
    if req.uri().path() == "/health" || req.uri().path() == "/metrics" {
        return Ok(next.run(req).await);
    }

    // 提取租户 ID
    let tenant_id = req
        .headers()
        .get("X-Tenant-ID")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    if let Some(tid) = tenant_id {
        req.extensions_mut().insert(TenantId(tid));
        Ok(next.run(req).await)
    } else {
        warn!("缺少 X-Tenant-ID 请求头");
        Err(StatusCode::BAD_REQUEST)
    }
}

/// 租户标识
///
/// 从请求头提取的租户 ID，用于多租户数据隔离。
#[derive(Clone, Debug)]
struct TenantId(#[allow(dead_code)] String);

/// 代理请求处理器
///
/// 将经过认证和租户识别的请求转发到后端服务。
/// 当前为占位实现，后续将添加实际的服务路由逻辑。
async fn proxy_handler(State(_state): State<AppState>, req: Request) -> impl IntoResponse {
    let claims = req.extensions().get::<Claims>();
    let tenant = req.extensions().get::<TenantId>();
    info!(
        "代理请求 - 用户: {:?}, 租户: {:?}",
        claims.map(|c| &c.sub),
        tenant
    );
    (StatusCode::OK, "Request Proxied")
}

/// 单元测试模块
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

    /// 创建测试应用实例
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

    /// 创建模拟请求
    fn mock_req(uri: &str) -> Request<Body> {
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8080);
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut().insert(ConnectInfo(addr));
        req
    }

    /// 测试：认证成功场景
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

    /// 测试：缺少令牌时认证失败
    #[tokio::test]
    async fn test_auth_fail_missing_token() {
        let app = test_app();
        let mut req = mock_req("/api/test");
        req.headers_mut()
            .insert("X-Tenant-ID", "tenant-1".parse().unwrap());

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    /// 测试：无效令牌时认证失败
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

    /// 测试：缺少租户 ID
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

    /// 测试：健康检查跳过认证
    #[tokio::test]
    async fn test_health_check_bypass_auth() {
        let app = test_app();
        let req = mock_req("/health");
        // 健康检查不需要令牌或租户 ID
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
