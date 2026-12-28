use axum::http::StatusCode;

use crate::api::social_auth::session;

#[test]
fn rejects_a_token_the_server_does_not_know() {
    let outcome = session(true, None);
    assert_eq!(
        outcome.err().map(|error| error.code()),
        Some(StatusCode::UNAUTHORIZED)
    );
}

#[test]
fn lets_a_visitor_without_a_token_through() {
    assert!(matches!(session(false, None), Ok(None)));
}
