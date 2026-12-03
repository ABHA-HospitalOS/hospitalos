//! HospitalOS HTTP API.
//!
//! Day 02: a single `GET /health` endpoint. Deployment tools and load balancers
//! call it to check whether the service is alive before routing traffic to it.

use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;

#[derive(Debug, Serialize, PartialEq)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

/// Handler for `GET /health`. `Json(...)` tells axum to serialise with serde
/// and set `Content-Type: application/json`.
async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "hospitalos-api",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// Builds the router separately from `main` so tests can use it without a network port.
fn app() -> Router {
    Router::new().route("/health", get(health))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Port comes from the environment so each hospital can configure it.
    let port: u16 = std::env::var("HOSPITALOS_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("hospitalos-api listening on http://{addr}");

    axum::serve(listener, app())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            println!("shutting down");
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    async fn get(path: &str) -> (StatusCode, Vec<u8>) {
        let res = app()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, body.to_vec())
    }

    #[tokio::test]
    async fn health_returns_ok_json() {
        let (status, body) = get("/health").await;
        assert_eq!(status, StatusCode::OK);
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["service"], "hospitalos-api");
        assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
    }

    #[tokio::test]
    async fn unknown_route_is_404() {
        let (status, _) = get("/patients/42").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
