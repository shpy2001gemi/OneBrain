//! UPG-H4/H5: loopback Host allowlist (DNS-rebinding defence), Origin check
//! on state-changing requests, and the unauthenticated `/health` probe.

use axum::body::{to_bytes, Body};
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use onebrain_api::ApiServer;
use onebrain_node::{NodeConfig, OneBrainNode};
use tower::ServiceExt;

const TOKEN: &str = "local-guard-test-token";

async fn router_with(extra_origins: &[&str]) -> (Router, tempfile::TempDir) {
    let temp = tempfile::tempdir().unwrap();
    let config = NodeConfig {
        port: 0,
        data_dir: temp.path().canonicalize().unwrap(),
        concept_registry_mode: onebrain_node::ConceptRegistryMode::Disabled,
        ..NodeConfig::default()
    };
    let node = OneBrainNode::new(config).await.unwrap();
    let router = ApiServer::new(node, TOKEN.into(), 4280)
        .with_additional_allowed_origins(extra_origins.iter().copied())
        .build_router();
    (router, temp)
}

async fn send(router: &Router, request: Request<Body>) -> (StatusCode, serde_json::Value) {
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

fn get(path: &str, host: &str) -> Request<Body> {
    Request::builder()
        .uri(path)
        .header(header::HOST, host)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .body(Body::empty())
        .unwrap()
}

fn post(path: &str, host: &str, origin: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(path)
        .header(header::HOST, host)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(origin) = origin {
        builder = builder.header(header::ORIGIN, origin);
    }
    builder.body(Body::from("{}")).unwrap()
}

#[tokio::test]
async fn non_loopback_host_is_rejected_before_auth_and_routing() {
    let (router, _temp) = router_with(&[]).await;
    for host in [
        "evil.example",
        "evil.example:4280",
        "192.168.1.20:4280",
        "localhost.evil.example",
    ] {
        let (status, body) = send(&router, get("/api/status", host)).await;
        assert_eq!(status, StatusCode::MISDIRECTED_REQUEST, "{host}");
        assert_eq!(body["error"]["code"], "HOST_NOT_ALLOWED");
        // Even the unauthenticated probe and static fallback are guarded.
        let (status, _) = send(&router, get("/health", host)).await;
        assert_eq!(status, StatusCode::MISDIRECTED_REQUEST, "{host}");
    }
}

#[tokio::test]
async fn loopback_hosts_are_accepted() {
    let (router, _temp) = router_with(&[]).await;
    for host in [
        "127.0.0.1:4280",
        "localhost:4280",
        "[::1]:4280",
        "localhost",
    ] {
        let (status, body) = send(&router, get("/api/status", host)).await;
        assert_eq!(status, StatusCode::OK, "{host}: {body}");
    }
}

#[tokio::test]
async fn state_changing_request_with_foreign_origin_is_rejected() {
    let (router, _temp) = router_with(&["tauri://localhost"]).await;
    let path = "/api/ws/events/tickets";

    let (status, body) = send(
        &router,
        post(path, "127.0.0.1:4280", Some("https://evil.example")),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "ORIGIN_NOT_ALLOWED");

    let (status, _) = send(&router, post(path, "127.0.0.1:4280", Some("null"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Absent Origin (CLI/non-browser), the CORS allowlist, a configured
    // extra origin and the exact same loopback origin are admitted.
    for origin in [
        None,
        Some("http://localhost:5173"),
        Some("tauri://localhost"),
        Some("http://127.0.0.1:4280"),
    ] {
        let (status, body) = send(&router, post(path, "127.0.0.1:4280", origin)).await;
        assert_eq!(status, StatusCode::OK, "{origin:?}: {body}");
        assert!(body["data"]["ticket"]
            .as_str()
            .unwrap()
            .starts_with("obl1."));
    }

    // Read-only GETs are not Origin-gated (CORS still governs readability).
    let mut request = get("/api/status", "127.0.0.1:4280");
    request
        .headers_mut()
        .insert(header::ORIGIN, "https://evil.example".parse().unwrap());
    let (status, _) = send(&router, request).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn health_is_unauthenticated_and_leaks_no_node_state() {
    let (router, _temp) = router_with(&[]).await;
    let request = Request::builder()
        .uri("/health")
        .header(header::HOST, "127.0.0.1:4280")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(&router, request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        serde_json::json!({"status": "ok", "version": env!("CARGO_PKG_VERSION")})
    );
}
