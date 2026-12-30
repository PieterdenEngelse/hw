//! The HTTP surface: /api/* routes, and the bundle on every other path.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::config::Config;
use crate::run::{self, Arch};

pub type AppState = Arc<Config>;

pub fn router(cfg: AppState) -> Router {
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/run/{arch}/tools", get(run_tools))
        .route("/api/run/{arch}", post(run_exercise))
        .with_state(cfg.clone());

    match &cfg.static_dir {
        // fallback_service, not nest("/"): a single-page app needs every
        // unknown path to get index.html so the client router can take it.
        Some(dir) => api.fallback_service(
            tower_http::services::ServeDir::new(dir)
                .fallback(tower_http::services::ServeFile::new(dir.join("index.html"))),
        ),
        None => api,
    }
}

/// The backend is up, which version, and whether systemd started it.
async fn health(State(_cfg): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        // systemd sets INVOCATION_ID for every unit it starts, so this tells
        // the installed service apart from a `just run` in a shell.
        "systemd": std::env::var_os("INVOCATION_ID").is_some(),
    }))
}

/// GET /api/run/{arch}/tools: which programs the exercises need, where
/// each was found, and why they cannot run when one is missing.
async fn run_tools(Path(arch): Path<String>) -> (StatusCode, Json<Value>) {
    match Arch::parse(&arch) {
        Some(a) => (StatusCode::OK, Json(json!(run::tools(a)))),
        None => unknown_arch(&arch),
    }
}

#[derive(Deserialize)]
struct RunRequest {
    source: String,
}

/// POST /api/run/{arch} with {"source": "..."}: assemble, link and run.
/// 200 with every step's output, whether or not the exercise worked; 503
/// when this machine cannot run exercises (a tool missing); 403 for a
/// request that is not from a page on this machine.
async fn run_exercise(
    Path(arch): Path<String>,
    headers: HeaderMap,
    Json(req): Json<RunRequest>,
) -> (StatusCode, Json<Value>) {
    let Some(a) = Arch::parse(&arch) else {
        return unknown_arch(&arch);
    };
    if let Err(why) = loopback_only(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": why })));
    }
    if req.source.len() > run::MAX_SOURCE {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({ "error": format!("source over {} bytes", run::MAX_SOURCE) })),
        );
    }
    match run::run(a, &req.source).await {
        Ok(out) => (StatusCode::OK, Json(json!(out))),
        Err(run::Unavailable(why)) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": why })),
        ),
    }
}

fn unknown_arch(arch: &str) -> (StatusCode, Json<Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": format!("no course {arch:?}: arm or intel") })),
    )
}

/// Running code is only for pages on this machine. Any website the browser
/// has open can send a request to 127.0.0.1, and a DNS-rebinding site can
/// even make it look same-origin, so both the Host header and (when the
/// browser sends one) the Origin must name a loopback address. The JSON
/// body already forces a cross-site request through a CORS preflight,
/// which this app never answers.
fn loopback_only(headers: &HeaderMap) -> Result<(), String> {
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !is_loopback_host(host) {
        return Err(format!(
            "exercises run only from this machine (Host: {host})"
        ));
    }
    if let Some(origin) = headers.get("origin") {
        let origin = origin.to_str().unwrap_or("");
        let rest = origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"))
            .unwrap_or("");
        if !is_loopback_host(rest) {
            return Err(format!(
                "exercises run only from a page on this machine (Origin: {origin})"
            ));
        }
    }
    Ok(())
}

/// "127.0.0.1:3400", "localhost", "[::1]:8299" - the host part, port aside.
fn is_loopback_host(hostport: &str) -> bool {
    let host = if let Some(rest) = hostport.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        hostport.split(':').next().unwrap_or("")
    };
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn cfg() -> AppState {
        Arc::new(Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            static_dir: None,
        })
    }

    #[tokio::test]
    async fn health_answers_ok() {
        let res = router(cfg())
            .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["status"], "ok");
        assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    }

    fn post_run(host: &str, origin: Option<&str>) -> Request<Body> {
        let mut r = Request::post("/api/run/intel")
            .header("host", host)
            .header("content-type", "application/json");
        if let Some(o) = origin {
            r = r.header("origin", o);
        }
        r.body(Body::from(r#"{"source":""}"#)).unwrap()
    }

    #[tokio::test]
    async fn run_refuses_other_sites() {
        for (host, origin) in [
            ("127.0.0.1:3400", Some("https://evil.example")),
            ("evil.example:3400", Some("http://evil.example:3400")),
            ("evil.example:3400", None),
        ] {
            let res = router(cfg()).oneshot(post_run(host, origin)).await.unwrap();
            assert_eq!(res.status(), StatusCode::FORBIDDEN, "{host} {origin:?}");
        }
    }

    #[test]
    fn loopback_hosts() {
        for h in [
            "127.0.0.1:3400",
            "localhost:8299",
            "[::1]:3400",
            "localhost",
            "127.0.0.2",
        ] {
            assert!(is_loopback_host(h), "{h}");
        }
        for h in ["evil.example", "192.168.1.5:3400", "[2001:db8::1]:80", ""] {
            assert!(!is_loopback_host(h), "{h}");
        }
    }
}
