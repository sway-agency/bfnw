use std::fmt::Write;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::api::error::ApiError;
use crate::api::media::unhex;

pub fn decode(field: &str, value: &str) -> Result<Vec<u8>, ApiError> {
    STANDARD
        .decode(value)
        .map_err(|_| ApiError::bad_request(format!("{field} is not base64")))
}

pub fn encode(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

pub fn hash32(field: &str, text: &str) -> Result<[u8; 32], ApiError> {
    unhex(text)?
        .as_slice()
        .try_into()
        .map_err(|_| ApiError::bad_request(format!("{field} is a 32 byte hash")))
}
