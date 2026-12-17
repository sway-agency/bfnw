mod api;
mod chain;
mod clock;
mod committee;
mod config;
mod db;
mod error;
mod metrics;
mod producer;
mod restore;
mod round;
mod server_key;
mod state;

use std::net::SocketAddr;
use std::process::ExitCode;

use tokio::net::TcpListener;

use crate::config::Config;
use crate::db::Db;
use crate::error::ServerError;
use crate::state::AppState;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bfnw-server: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), ServerError> {
    let config = Config::from_env()?;
    let db = Db::open(&config.db_path)?;
    let chain = restore::chain(&db)?;
    let state = AppState::new(config, db, chain);
    db::event(&state.db, "server_started", &state.config.describe())?;
    tokio::spawn(producer::run(state.clone()));
    tokio::spawn(metrics::run(state.clone()));
    let listener = TcpListener::bind(&state.config.bind).await?;
    eprintln!("bfnw-server listening on {}", state.config.bind);
    let app = api::router(state).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}
