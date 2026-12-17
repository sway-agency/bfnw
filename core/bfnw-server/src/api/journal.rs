use std::net::SocketAddr;
use std::time::Instant;

use axum::body::HttpBody;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::Response;

use crate::clock::{micros_since, now_ms};
use crate::state::AppState;

pub async fn record(
    State(state): State<AppState>,
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let start = Instant::now();
    let method = request.method().to_string();
    let path = request.uri().path().to_owned();
    let query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    let request_bytes =
        header(&headers, "content-length").and_then(|text| text.parse::<u64>().ok());
    let response = next.run(request).await;
    let row = (
        now_ms(),
        method,
        path,
        query,
        response.status().as_u16(),
        micros_since(start),
        request_bytes,
        response.body().size_hint().exact(),
        header(&headers, "x-device-id"),
        header(&headers, "user-agent"),
        remote.to_string(),
    );
    let device = row.8.clone();
    let stored = state.db.with(|connection| {
        connection.execute(
            "INSERT INTO requests (ts_ms, method, path, query, status, latency_us, request_bytes,
                response_bytes, device_id, user_agent, remote)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            row,
        )?;
        connection.execute(
            "UPDATE devices SET last_seen_ms = ?1 WHERE device_id = ?2",
            (now_ms(), device),
        )
    });
    if let Err(error) = stored {
        eprintln!("request journal failed: {error}");
    }
    response
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}
