use std::fs;

use axum::extract::State;
use axum::http::header;
use axum::response::IntoResponse;

use crate::api::error::ApiError;
use crate::error::ServerError;
use crate::state::AppState;

pub async fn handle(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let path = format!("{}.export", state.config.db_path);
    let _ = fs::remove_file(&path);
    state
        .db
        .with(|connection| connection.execute("VACUUM INTO ?1", [&path]))?;
    let bytes = fs::read(&path).map_err(ServerError::from)?;
    let _ = fs::remove_file(&path);
    Ok((
        [
            (header::CONTENT_TYPE, "application/vnd.sqlite3"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"bfnw.db\"",
            ),
        ],
        bytes,
    ))
}
