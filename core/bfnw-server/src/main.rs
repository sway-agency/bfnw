mod api;
mod chain;
mod clock;
mod committee;
mod config;
mod db;
mod error;
mod fingerprint;
mod freshness;
mod metrics;
mod producer;
mod restore;
mod round;
mod server_key;
mod state;
mod stories;
mod tls;

use std::net::SocketAddr;
use std::process::ExitCode;

use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use bfnw_core::Amount;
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
    let chain = restore::chain(&db, Amount::new(config.faucet_units))?;
    let state = AppState::new(config, db, chain);
    db::event(&state.db, "server_started", &state.config.describe())?;
    tokio::spawn(producer::run(state.clone()));
    tokio::spawn(metrics::run(state.clone()));
    let files = tls::ensure(&state.config.tls_dir, &state.config.tls_hosts)?;
    let tls = RustlsConfig::from_pem_file(&files.cert, &files.key).await?;
    let address: SocketAddr = state
        .config
        .bind
        .parse()
        .map_err(|_| ServerError::Config(format!("BFNW_BIND={}", state.config.bind)))?;
    let app = api::router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
    if let Some(local) = state.config.local_bind.clone() {
        let listener = TcpListener::bind(&local).await?;
        eprintln!("bfnw-server local http on {local}");
        tokio::spawn(axum::serve(listener, app.clone()).into_future());
    }
    let handle = Handle::new();
    tokio::spawn(shutdown(handle.clone()));
    eprintln!("bfnw-server listening with tls on {address}");
    axum_server::bind_rustls(address, tls)
        .handle(handle)
        .serve(app)
        .await?;
    Ok(())
}

async fn shutdown(handle: Handle<SocketAddr>) {
    let _ = tokio::signal::ctrl_c().await;
    handle.shutdown();
}
