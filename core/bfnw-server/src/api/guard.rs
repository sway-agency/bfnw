use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::state::AppState;

const KEY_HEADER: &str = "x-network-key";

pub async fn authorize(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(expected) = &state.config.network_key else {
        return next.run(request).await;
    };
    let provided = request
        .headers()
        .get(KEY_HEADER)
        .and_then(|value| value.to_str().ok());
    if request.uri().path() == "/health" || provided == Some(expected.as_str()) {
        return next.run(request).await;
    }
    StatusCode::UNAUTHORIZED.into_response()
}
