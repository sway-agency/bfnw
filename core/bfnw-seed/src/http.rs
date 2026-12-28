use std::io::{Read, Write};
use std::net::TcpStream;

use crate::SeedError;

#[derive(Debug)]
pub struct Client {
    pub address: String,
    pub network_key: String,
}

impl Client {
    pub fn post(
        &self,
        path: &str,
        content_type: &str,
        token: Option<&str>,
        body: &[u8],
    ) -> Result<serde_json::Value, SeedError> {
        let mut stream = TcpStream::connect(&self.address)?;
        let token_line =
            token.map_or_else(String::new, |token| format!("x-social-token: {token}\r\n"));
        let head = format!(
            "POST {path} HTTP/1.1\r\nhost: {}\r\ncontent-type: {content_type}\r\n\
             content-length: {}\r\nx-network-key: {}\r\n{token_line}connection: close\r\n\r\n",
            self.address,
            body.len(),
            self.network_key
        );
        stream.write_all(head.as_bytes())?;
        stream.write_all(body)?;
        let mut response = Vec::new();
        stream.read_to_end(&mut response)?;
        let text = String::from_utf8_lossy(&response);
        let (status_line, rest) = text.split_once("\r\n").unwrap_or_default();
        let payload = rest
            .split_once("\r\n\r\n")
            .map(|(_, body)| body)
            .unwrap_or_default();
        if !status_line.contains(" 200 ") {
            return Err(SeedError::Server(format!(
                "{path}: {status_line} {payload}"
            )));
        }
        Ok(serde_json::from_str(payload)?)
    }

    pub fn json(
        &self,
        path: &str,
        token: Option<&str>,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, SeedError> {
        self.post(path, "application/json", token, body.to_string().as_bytes())
    }
}
