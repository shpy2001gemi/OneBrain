//! Local-API request guard (UPG-H4, D-076): DNS-rebinding and cross-site
//! request defence for the loopback-only REST/WebSocket host, plus the
//! unauthenticated `/health` liveness probe (UPG-H5).
//!
//! The API is always bound to loopback (`127.0.0.1`); the D-063 private-LAN
//! opt-in only applies to the separate OBP-RP listener and never exposes this
//! API. Therefore only loopback `Host` values are admitted:
//! `127.0.0.0/8`, `localhost` and `[::1]`, each with an optional port.
//!
//! State-changing requests (anything other than `GET`/`HEAD`/`OPTIONS`) and
//! WebSocket upgrades that carry an `Origin` header must come from the CORS
//! allowlist, from an additional host-configured origin (e.g. the packaged
//! Tauri origins), or from the exact same loopback origin that served the
//! request (`http(s)://<Host>`). A missing `Origin` is accepted because
//! browsers always send it on cross-site state-changing requests; non-browser
//! local clients (CLI, tests) still need the Bearer token.

use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::types::ApiErrorResponse;

/// Browser origins admitted by the default CORS layer and the Origin guard.
pub const DEFAULT_ALLOWED_ORIGINS: [&str; 6] = [
    "http://localhost:3000",
    "http://localhost:5173",
    "http://127.0.0.1:3000",
    "http://127.0.0.1:5173",
    "http://localhost:8080",
    "http://127.0.0.1:8080",
];

/// Immutable per-router guard configuration.
#[derive(Clone, Debug, Default)]
pub struct LocalGuardConfig {
    /// Additional exact origins (ASCII-lowercased) admitted for state-changing
    /// requests, e.g. `tauri://localhost` for the Desktop host.
    pub extra_origins: Vec<String>,
}

/// Return true when `host` (an HTTP `Host` header / URI authority value) names
/// a loopback interface: `127.0.0.0/8`, `localhost` or `[::1]`, with an
/// optional numeric port.
pub fn is_loopback_host(host: &str) -> bool {
    let host = host.trim();
    if host.is_empty() {
        return false;
    }
    if let Some(rest) = host.strip_prefix('[') {
        let Some((inside, after)) = rest.split_once(']') else {
            return false;
        };
        let port = match after {
            "" => None,
            _ => match after.strip_prefix(':') {
                Some(port) => Some(port),
                None => return false,
            },
        };
        return valid_port(port)
            && inside
                .parse::<Ipv6Addr>()
                .map(|ip| ip.is_loopback())
                .unwrap_or(false);
    }
    let (name, port) = match host.split_once(':') {
        Some((name, port)) => (name, Some(port)),
        None => (host, None),
    };
    if !valid_port(port) {
        return false;
    }
    if name.eq_ignore_ascii_case("localhost") {
        return true;
    }
    match name.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ip.is_loopback(),
        _ => false,
    }
}

fn valid_port(port: Option<&str>) -> bool {
    match port {
        None => true,
        Some(port) => {
            !port.is_empty()
                && port.len() <= 5
                && port.bytes().all(|b| b.is_ascii_digit())
                && port.parse::<u16>().is_ok()
        }
    }
}

fn requires_origin_check(req: &Request) -> bool {
    let safe_method = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if !safe_method {
        return true;
    }
    req.headers()
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
}

fn origin_allowed(origin: &str, host: Option<&str>, config: &LocalGuardConfig) -> bool {
    let origin = origin.trim().to_ascii_lowercase();
    if DEFAULT_ALLOWED_ORIGINS.contains(&origin.as_str())
        || config.extra_origins.iter().any(|o| o == &origin)
    {
        return true;
    }
    // Same-origin requests from the dashboard served by this loopback host.
    match host {
        Some(host) => {
            let host = host.trim().to_ascii_lowercase();
            origin == format!("http://{host}") || origin == format!("https://{host}")
        }
        None => false,
    }
}

fn reject(status: StatusCode, code: &'static str, message: &'static str) -> Response {
    (status, Json(ApiErrorResponse::new(code, message))).into_response()
}

/// Outermost middleware: loopback `Host` allowlist and Origin check.
pub async fn host_origin_guard(
    State(config): State<Arc<LocalGuardConfig>>,
    req: Request,
    next: Next,
) -> Response {
    let host = match req.headers().get(header::HOST) {
        Some(value) => match value.to_str() {
            Ok(value) => Some(value.to_owned()),
            Err(_) => {
                return reject(
                    StatusCode::MISDIRECTED_REQUEST,
                    "HOST_NOT_ALLOWED",
                    "Host header is not a loopback address",
                )
            }
        },
        None => req.uri().authority().map(|a| a.as_str().to_owned()),
    };
    if let Some(ref host) = host {
        if !is_loopback_host(host) {
            return reject(
                StatusCode::MISDIRECTED_REQUEST,
                "HOST_NOT_ALLOWED",
                "Host header is not a loopback address",
            );
        }
    }
    if requires_origin_check(&req) {
        if let Some(origin) = req.headers().get(header::ORIGIN) {
            let allowed = origin
                .to_str()
                .map(|origin| origin_allowed(origin, host.as_deref(), &config))
                .unwrap_or(false);
            if !allowed {
                return reject(
                    StatusCode::FORBIDDEN,
                    "ORIGIN_NOT_ALLOWED",
                    "Request Origin is not allowed for this local API",
                );
            }
        }
    }
    next.run(req).await
}

/// Parse the default allowlist for the CORS layer.
pub fn default_cors_origins() -> Vec<HeaderValue> {
    DEFAULT_ALLOWED_ORIGINS
        .iter()
        .map(|origin| HeaderValue::from_static(origin))
        .collect()
}

/// Unauthenticated liveness probe; reveals no node state.
pub async fn health() -> Response {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_host_parser_admits_only_loopback_forms() {
        for host in [
            "127.0.0.1",
            "127.0.0.1:4280",
            "127.1.2.3:80",
            "localhost",
            "LOCALHOST:5173",
            "[::1]",
            "[::1]:4280",
        ] {
            assert!(is_loopback_host(host), "{host} should be loopback");
        }
        for host in [
            "",
            "evil.example",
            "evil.example:4280",
            "localhost.evil.example",
            "127.0.0.1.nip.io",
            "192.168.1.20:4280",
            "0.0.0.0:4280",
            "[::]:4280",
            "[::1]x",
            "[::1]:",
            "127.0.0.1:",
            "127.0.0.1:99999",
            "127.0.0.1:42a",
            "::1",
            "localhost:80:80",
        ] {
            assert!(!is_loopback_host(host), "{host} should be rejected");
        }
    }

    #[test]
    fn origin_allowlist_accepts_cors_extra_and_same_origin_only() {
        let config = LocalGuardConfig {
            extra_origins: vec!["tauri://localhost".into()],
        };
        assert!(origin_allowed("http://localhost:5173", None, &config));
        assert!(origin_allowed("tauri://localhost", None, &config));
        assert!(origin_allowed(
            "http://127.0.0.1:4280",
            Some("127.0.0.1:4280"),
            &config
        ));
        assert!(!origin_allowed(
            "http://127.0.0.1:4281",
            Some("127.0.0.1:4280"),
            &config
        ));
        assert!(!origin_allowed("https://evil.example", None, &config));
        assert!(!origin_allowed("null", Some("127.0.0.1:4280"), &config));
    }
}
