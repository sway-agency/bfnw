mod attestations;
mod blocks;
mod bytes;
mod circle;
mod comments;
mod envelopes;
mod error;
mod export;
mod follows;
mod guard;
mod journal;
mod likes;
mod media;
mod mine;
mod post_view;
mod posts;
mod profile_card;
mod profiles;
mod publish;
mod register;
mod sealed_media;
mod social_auth;
mod social_profile;
mod status;
mod telemetry;
mod transactions;
mod verify;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post, put};

use crate::state::AppState;

const MAX_BODY_BYTES: usize = 64 * 1024 * 1024;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v0/register", post(register::handle))
        .route("/v0/transactions", post(transactions::handle))
        .route("/v0/blocks", get(blocks::handle))
        .route("/v0/attestations", post(attestations::handle))
        .route("/v0/telemetry", post(telemetry::handle))
        .route("/v0/status", get(status::handle))
        .route("/v0/export", get(export::handle))
        .route("/v0/media", post(media::upload))
        .route("/v0/media/{hash}", get(media::download))
        .route("/v0/posts", post(publish::handle).get(posts::feed))
        .route("/v0/posts/{id}", get(posts::provenance))
        .route("/v0/posts/{id}/comments", get(comments::list))
        .route("/v0/posts/{id}/likes", get(likes::likers_of))
        .route("/v0/likes", post(likes::like))
        .route("/v0/social/profile", post(social_profile::handle))
        .route("/v0/follows", post(follows::follow))
        .route("/v0/follows/decision", post(follows::decide))
        .route("/v0/follows/requests", get(profiles::requests))
        .route("/v0/profiles/search", get(profiles::search))
        .route("/v0/profiles/{account}", get(profiles::one))
        .route("/v0/profiles/{account}/followers", get(profiles::followers))
        .route("/v0/profiles/{account}/following", get(profiles::following))
        .route("/v0/profiles/{account}/card", get(profile_card::one))
        .route("/v0/sealed/media", post(sealed_media::upload))
        .route(
            "/v0/sealed/media/{owner}/{hash}",
            get(sealed_media::download),
        )
        .route("/v0/sealed/envelopes/{post}", put(envelopes::post))
        .route("/v0/sealed/profile", put(envelopes::profile))
        .route("/v0/sealed/mine", get(mine::handle))
        .route("/v0/circle", post(circle::publish))
        .route("/v0/circle/pending", get(circle::pending))
        .route("/v0/circle/{owner}", get(circle::key))
        .route("/media/{hash}", get(media::download))
        .route("/verify", get(verify::page))
        .route("/verify/satoshi.ttf", get(verify::font))
        .route("/verify/file", post(verify::file))
        .route("/verify/post/{id}", get(verify::post))
        .route("/p/{id}", get(verify::page))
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
