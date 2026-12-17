mod blocks;
mod bytes;
mod devices;
mod error;
mod export;
mod guard;
mod journal;
mod register;
mod status;
mod telemetry;
mod transactions;
mod votes;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post};

use crate::state::AppState;

const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v0/register", post(register::handle))
        .route("/v0/devices", get(devices::handle))
        .route("/v0/transactions", post(transactions::handle))
        .route("/v0/blocks", get(blocks::handle))
        .route("/v0/votes", post(votes::handle))
        .route("/v0/telemetry", post(telemetry::handle))
        .route("/v0/status", get(status::handle))
        .route("/v0/export", get(export::handle))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            guard::authorize,
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            journal::record,
        ))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}
